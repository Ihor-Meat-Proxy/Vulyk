//! Postgres-backed job queue helpers (`SKIP LOCKED`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::Job;

/// Running jobs whose lock is older than this are treated as abandoned
/// (worker crash / deploy) and returned to `pending` for another claim.
pub const STALE_RUNNING_SECS: i64 = 15 * 60;

/// Default minimum seconds between idle `reclaim_stale` DB hits (#426).
pub const RECLAIM_MIN_INTERVAL_SECS: u64 = 30;

/// How many times `reclaim_stale` executed a DB UPDATE (test instrumentation).
pub static RECLAIM_DB_HITS: AtomicU64 = AtomicU64::new(0);

static LAST_RECLAIM_UNIX: AtomicU64 = AtomicU64::new(0);

/// Override with `VULYK_JOB_STALE_SECS` (positive seconds) for tests / ops.
pub fn stale_running_secs() -> i64 {
    std::env::var("VULYK_JOB_STALE_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v: &i64| *v > 0)
        .unwrap_or(STALE_RUNNING_SECS)
}

/// Override with `VULYK_JOB_RECLAIM_INTERVAL_SECS` (0 = reclaim every idle claim).
pub fn reclaim_min_interval_secs() -> u64 {
    std::env::var("VULYK_JOB_RECLAIM_INTERVAL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(RECLAIM_MIN_INTERVAL_SECS)
}

fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn throttle_due(last_unix: &AtomicU64, interval_secs: u64) -> bool {
    if interval_secs == 0 {
        return true;
    }
    let now = unix_now_secs();
    let prev = last_unix.load(Ordering::Relaxed);
    if now.saturating_sub(prev) < interval_secs {
        return false;
    }
    last_unix.store(now, Ordering::Relaxed);
    true
}

/// How often a running worker should refresh `locked_at` (must be ≪ stale TTL).
pub fn heartbeat_interval_secs() -> u64 {
    let stale = stale_running_secs();
    // Refresh at ~1/4 of the lease, floor 1s / ceil 60s for production defaults.
    ((stale / 4).clamp(1, 60)) as u64
}

pub async fn enqueue(
    pool: &PgPool,
    kind: &str,
    payload: Value,
    max_attempts: i32,
) -> AppResult<Job> {
    let job = sqlx::query_as::<_, Job>(
        r#"INSERT INTO jobs (kind, payload, max_attempts)
           VALUES ($1, $2, $3)
           RETURNING id, kind, payload, status, attempts, max_attempts, last_error,
                     run_at, locked_at, locked_by, result, created_at, updated_at, completed_at"#,
    )
    .bind(kind)
    .bind(payload)
    .bind(max_attempts)
    .fetch_one(pool)
    .await?;
    Ok(job)
}

pub async fn get_job(pool: &PgPool, id: Uuid) -> AppResult<Option<Job>> {
    let job = sqlx::query_as::<_, Job>(
        r#"SELECT id, kind, payload, status, attempts, max_attempts, last_error,
                  run_at, locked_at, locked_by, result, created_at, updated_at, completed_at
           FROM jobs WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(job)
}

/// Requeue jobs stuck in `running` after a worker crash / hard kill.
///
/// Jobs that have already exhausted `max_attempts` are marked `failed`
/// instead of looping forever.
pub async fn reclaim_stale(pool: &PgPool, stale_after_secs: i64) -> AppResult<u64> {
    RECLAIM_DB_HITS.fetch_add(1, Ordering::Relaxed);
    let result = sqlx::query(
        r#"
        UPDATE jobs
        SET status = CASE
                WHEN attempts >= max_attempts THEN 'failed'
                ELSE 'pending'
              END,
            last_error = COALESCE(
                last_error,
                'reclaimed: worker lock expired'
            ),
            run_at = CASE
                WHEN attempts >= max_attempts THEN run_at
                ELSE NOW()
              END,
            locked_at = NULL,
            locked_by = NULL,
            completed_at = CASE
                WHEN attempts >= max_attempts THEN COALESCE(completed_at, NOW())
                ELSE NULL
              END,
            updated_at = NOW()
        WHERE status = 'running'
          AND locked_at IS NOT NULL
          AND locked_at < NOW() - make_interval(secs => $1::int)
        "#,
    )
    .bind(stale_after_secs as i32)
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

async fn try_claim_one(pool: &PgPool, worker_id: &str) -> AppResult<Option<Job>> {
    let job = sqlx::query_as::<_, Job>(
        r#"
        UPDATE jobs
        SET status = 'running',
            attempts = attempts + 1,
            locked_at = NOW(),
            locked_by = $1,
            updated_at = NOW()
        WHERE id = (
            SELECT id FROM jobs
            WHERE status = 'pending' AND run_at <= NOW()
            ORDER BY run_at
            FOR UPDATE SKIP LOCKED
            LIMIT 1
        )
        RETURNING id, kind, payload, status, attempts, max_attempts, last_error,
                  run_at, locked_at, locked_by, result, created_at, updated_at, completed_at
        "#,
    )
    .bind(worker_id)
    .fetch_optional(pool)
    .await?;
    Ok(job)
}

pub async fn claim_next(pool: &PgPool, worker_id: &str) -> AppResult<Option<Job>> {
    // Fast path: claim without a reclaim sweep when work is already pending.
    if let Some(job) = try_claim_one(pool, worker_id).await? {
        return Ok(Some(job));
    }
    // Idle path: reclaim abandoned locks on a coarse timer (#426), then retry once.
    if throttle_due(&LAST_RECLAIM_UNIX, reclaim_min_interval_secs()) {
        let _ = reclaim_stale(pool, stale_running_secs()).await?;
        return try_claim_one(pool, worker_id).await;
    }
    Ok(None)
}

/// Refresh the lock lease for a still-running job owned by `worker_id`.
///
/// Returns `true` when the row was updated. A `false` result means the job was
/// reclaimed, completed, or is owned by another worker — the caller should stop.
pub async fn heartbeat(pool: &PgPool, id: Uuid, worker_id: &str) -> AppResult<bool> {
    let result = sqlx::query(
        r#"UPDATE jobs
           SET locked_at = NOW(), updated_at = NOW()
           WHERE id = $1
             AND status = 'running'
             AND locked_by = $2"#,
    )
    .bind(id)
    .bind(worker_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn complete(pool: &PgPool, id: Uuid, result: Value) -> AppResult<()> {
    sqlx::query(
        r#"UPDATE jobs
           SET status = 'completed', result = $2, completed_at = NOW(),
               locked_at = NULL, locked_by = NULL, updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(id)
    .bind(result)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn fail(pool: &PgPool, id: Uuid, error: &str, retry: bool) -> AppResult<()> {
    if retry {
        sqlx::query(
            r#"UPDATE jobs
               SET status = CASE WHEN attempts >= max_attempts THEN 'failed' ELSE 'pending' END,
                   last_error = $2,
                   run_at = CASE WHEN attempts >= max_attempts THEN run_at ELSE NOW() + (attempts || ' seconds')::interval END,
                   locked_at = NULL,
                   locked_by = NULL,
                   completed_at = CASE WHEN attempts >= max_attempts THEN NOW() ELSE NULL END,
                   updated_at = NOW()
               WHERE id = $1"#,
        )
        .bind(id)
        .bind(error)
        .execute(pool)
        .await?;
    } else {
        sqlx::query(
            r#"UPDATE jobs
               SET status = 'failed', last_error = $2, completed_at = NOW(),
                   locked_at = NULL, locked_by = NULL, updated_at = NOW()
               WHERE id = $1"#,
        )
        .bind(id)
        .bind(error)
        .execute(pool)
        .await?;
    }
    Ok(())
}
