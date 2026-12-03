//! Postgres-backed job queue helpers (`SKIP LOCKED`).

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::Job;

/// Running jobs whose lock is older than this are treated as abandoned
/// (worker crash / deploy) and returned to `pending` for another claim.
pub const STALE_RUNNING_SECS: i64 = 15 * 60;

/// Override with `VULYK_JOB_STALE_SECS` (positive seconds) for tests / ops.
pub fn stale_running_secs() -> i64 {
    std::env::var("VULYK_JOB_STALE_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v: &i64| *v > 0)
        .unwrap_or(STALE_RUNNING_SECS)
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

pub async fn claim_next(pool: &PgPool, worker_id: &str) -> AppResult<Option<Job>> {
    // Best-effort: free abandoned locks before selecting the next pending job.
    let _ = reclaim_stale(pool, stale_running_secs()).await?;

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
