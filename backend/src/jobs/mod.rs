//! Background worker loop for ingest and CI-related jobs.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::crypto::SecretsKey;
use crate::ingest::parse_payload_with_project;
use crate::services::{
    ci_dispatch_follow, ingest as ingest_svc, job_blobs, jobs as jobs_svc, outbound_webhooks,
};

/// Default minimum seconds between stale-run expire DB sweeps (#426).
pub const STALE_RUN_SWEEP_INTERVAL_SECS: u64 = 30;

/// How many times expire sweeps executed a DB UPDATE (test instrumentation).
pub static STALE_RUN_SWEEP_DB_HITS: AtomicU64 = AtomicU64::new(0);

static LAST_STALE_RUN_SWEEP_UNIX: AtomicU64 = AtomicU64::new(0);

/// Override with `VULYK_STALE_RUN_SWEEP_SECS` (0 = sweep every call).
pub fn stale_run_sweep_interval_secs() -> u64 {
    std::env::var("VULYK_STALE_RUN_SWEEP_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(STALE_RUN_SWEEP_INTERVAL_SECS)
}

fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn stale_run_sweep_due() -> bool {
    let interval = stale_run_sweep_interval_secs();
    if interval == 0 {
        return true;
    }
    let now = unix_now_secs();
    let prev = LAST_STALE_RUN_SWEEP_UNIX.load(Ordering::Relaxed);
    if now.saturating_sub(prev) < interval {
        return false;
    }
    LAST_STALE_RUN_SWEEP_UNIX.store(now, Ordering::Relaxed);
    true
}

/// Throttled stale-run expire (queued CI + in_progress). No-op when called too often.
pub async fn maybe_expire_stale_runs(pool: &PgPool) -> Result<(u64, u64), String> {
    if !stale_run_sweep_due() {
        return Ok((0, 0));
    }
    let queued = expire_stale_queued_ci_runs(pool).await?;
    let in_progress = expire_stale_in_progress_runs(pool).await?;
    Ok((queued, in_progress))
}

#[derive(Debug, Deserialize)]
struct IngestJobPayload {
    run_id: Uuid,
    project_id: Uuid,
    format: String,
    /// Inline body for small payloads; absent when `content_blob_id` is set (#427).
    #[serde(default)]
    content: Option<String>,
    /// Off-row body in `job_payload_blobs` for large ingest jobs (#427).
    #[serde(default)]
    content_blob_id: Option<Uuid>,
    source: String,
    #[serde(default)]
    upsert: bool,
    #[serde(default)]
    dry_run: bool,
}

pub fn spawn_worker(pool: PgPool, secrets: SecretsKey) {
    let worker_id = format!("api-{}", Uuid::new_v4());
    tokio::spawn(async move {
        tracing::info!(%worker_id, "job worker started");
        // Startup sweep: hard-killed reporters leave in_progress forever.
        let _ = expire_stale_in_progress_runs(&pool).await;
        let _ = expire_stale_queued_ci_runs(&pool).await;
        loop {
            match tick(&pool, &secrets, &worker_id).await {
                Ok(true) => { /* keep draining */ }
                Ok(false) => {
                    tokio::time::sleep(Duration::from_millis(750)).await;
                }
                Err(err) => {
                    tracing::error!(error = %err, "job worker tick failed");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            }
        }
    });
}

/// Claim and run at most one pending job (used by integration tests that share
/// a Postgres with other test binaries whose workers may die mid-job).
pub async fn process_one(
    pool: &PgPool,
    secrets: &SecretsKey,
    worker_id: &str,
) -> Result<bool, String> {
    tick(pool, secrets, worker_id).await
}

async fn tick(pool: &PgPool, secrets: &SecretsKey, worker_id: &str) -> Result<bool, String> {
    // Coarse timer: avoid hitting the DB on every ~750ms idle tick (#426).
    let _ = maybe_expire_stale_runs(pool).await;

    let Some(job) = jobs_svc::claim_next(pool, worker_id)
        .await
        .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };

    tracing::info!(job_id = %job.id, kind = %job.kind, "claimed job");

    // Keep the lease alive for long ingest / deliver work so reclaim_stale
    // cannot hand the same job to a second worker (#419).
    let hb_pool = pool.clone();
    let hb_job_id = job.id;
    let hb_worker = worker_id.to_string();
    let hb_secs = jobs_svc::heartbeat_interval_secs();
    let heartbeat = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(hb_secs));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // Skip the immediate first tick — claim_next already set locked_at.
        ticker.tick().await;
        loop {
            ticker.tick().await;
            match jobs_svc::heartbeat(&hb_pool, hb_job_id, &hb_worker).await {
                Ok(true) => {}
                Ok(false) => {
                    tracing::warn!(
                        job_id = %hb_job_id,
                        "job heartbeat lost ownership; stopping refreshes"
                    );
                    break;
                }
                Err(err) => {
                    tracing::warn!(job_id = %hb_job_id, error = %err, "job heartbeat failed");
                }
            }
        }
    });

    let result = match job.kind.as_str() {
        "ingest_junit" | "ingest_json" | "ingest" => handle_ingest(pool, &job.payload).await,
        "ci_dispatch_follow" => ci_dispatch_follow::handle(pool, &job.payload).await,
        "outbound_webhook_deliver" => {
            let delivery_id = job
                .payload
                .get("delivery_id")
                .and_then(|v| v.as_str())
                .and_then(|s| Uuid::parse_str(s).ok())
                .ok_or_else(|| "missing delivery_id".to_string())?;
            outbound_webhooks::deliver_one(pool, secrets, job.id, delivery_id)
                .await
                .map(|()| json!({ "delivery_id": delivery_id }))
        }
        other => Err(format!("unknown job kind '{other}'")),
    };

    heartbeat.abort();

    let drop_blob = match result {
        Ok(value) => {
            jobs_svc::complete(pool, job.id, value)
                .await
                .map_err(|e| e.to_string())?;
            true
        }
        Err(err) => {
            tracing::warn!(job_id = %job.id, error = %err, "job failed");
            jobs_svc::fail(pool, job.id, &err, true)
                .await
                .map_err(|e| e.to_string())?;
            // Keep blob while the job stays pending for retry.
            let status: Option<String> =
                sqlx::query_scalar("SELECT status FROM jobs WHERE id = $1")
                    .bind(job.id)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| e.to_string())?;
            status.as_deref() == Some("failed")
        }
    };
    if drop_blob {
        if let Some(blob_id) = job
            .payload
            .get("content_blob_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
        {
            let _ = job_blobs::delete_blob(pool, blob_id).await;
        }
    }
    Ok(true)
}

/// Default: 2 hours. Override with `VULYK_CI_QUEUED_TIMEOUT_SECS`.
fn queued_ci_timeout_secs() -> i64 {
    std::env::var("VULYK_CI_QUEUED_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v| *v > 0)
        .unwrap_or(7200)
}

/// Hours of inactivity before an `in_progress`/`running` run is auto-cancelled.
/// Default 24. Set `VULYK_STALE_RUN_TTL_HOURS=0` to disable.
pub fn stale_run_ttl_hours() -> i64 {
    std::env::var("VULYK_STALE_RUN_TTL_HOURS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(24)
}

async fn expire_stale_queued_ci_runs(pool: &PgPool) -> Result<u64, String> {
    let secs = queued_ci_timeout_secs();
    STALE_RUN_SWEEP_DB_HITS.fetch_add(1, Ordering::Relaxed);
    let result = sqlx::query(
        r#"
        WITH stale AS (
            UPDATE test_runs
            SET status = 'failed',
                finished_at = COALESCE(finished_at, NOW()),
                updated_at = NOW(),
                meta = COALESCE(meta, '{}'::jsonb) || jsonb_build_object(
                    'error', 'queued CI run timed out waiting for workflow'
                )
            WHERE lifecycle = 'ci'
              AND status = 'queued'
              AND created_at < NOW() - make_interval(secs => $1::int)
            RETURNING id
        )
        UPDATE ci_dispatches d
        SET status = 'failed',
            last_error = COALESCE(last_error, 'queued CI run timed out waiting for workflow'),
            updated_at = NOW()
        FROM stale
        WHERE d.run_id = stale.id
          AND d.status IN ('queued', 'dispatched')
        "#,
    )
    .bind(secs as i32)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.rows_affected())
}

/// Cancel `in_progress` / `running` runs whose `updated_at` is older than the TTL.
/// Used by the job worker, startup sweep, and lazy cancel on list/get.
/// Returns the number of runs cancelled. No-op when TTL ≤ 0.
pub async fn expire_stale_in_progress_runs(pool: &PgPool) -> Result<u64, String> {
    let hours = stale_run_ttl_hours();
    if hours <= 0 {
        return Ok(0);
    }
    STALE_RUN_SWEEP_DB_HITS.fetch_add(1, Ordering::Relaxed);
    let result = sqlx::query(
        r#"
        UPDATE test_runs
        SET status = 'cancelled',
            finished_at = COALESCE(finished_at, NOW()),
            updated_at = NOW(),
            meta = COALESCE(meta, '{}'::jsonb) || jsonb_build_object(
                'cancelled', true,
                'cancel_reason', 'stale_ttl',
                'cancel_message', 'auto-cancelled: no activity within stale-run TTL'
            )
        WHERE status IN ('in_progress', 'running')
          AND updated_at < NOW() - make_interval(hours => $1::int)
        "#,
    )
    .bind(hours as i32)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    let n = result.rows_affected();
    if n > 0 {
        tracing::info!(
            count = n,
            ttl_hours = hours,
            "auto-cancelled stale in_progress runs"
        );
    }
    Ok(n)
}

async fn handle_ingest(
    pool: &PgPool,
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let payload: IngestJobPayload =
        serde_json::from_value(payload.clone()).map_err(|e| e.to_string())?;
    let content = match (payload.content.as_ref(), payload.content_blob_id) {
        (Some(c), _) if !c.is_empty() => c.clone(),
        (_, Some(blob_id)) => job_blobs::load_blob(pool, blob_id)
            .await
            .map_err(|e| e.to_string())?,
        _ => return Err("ingest job missing content / content_blob_id".into()),
    };
    let project_key = ingest_svc::project_key(pool, payload.project_id)
        .await
        .map_err(|e| e.to_string())?;
    let parsed = parse_payload_with_project(&payload.format, &content, Some(&project_key))?;
    let report = ingest_svc::persist_results(
        pool,
        payload.run_id,
        payload.project_id,
        &parsed.results,
        &payload.source,
        payload.upsert,
        payload.dry_run,
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "inserted": report.inserted,
        "updated": report.updated,
        "unmatched_case_keys": report.unmatched_case_keys,
        "parsed": parsed.results.len(),
        "auto_created_cases": report.auto_created_cases,
        "dry_run": report.dry_run,
    }))
}
