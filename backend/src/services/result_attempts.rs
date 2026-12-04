//! Persist and load in-run result attempts (#316).

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::{
    normalize_attempt_status, CreateResultAttempt, CreateResultAttemptStep, ResultAttempt,
    ResultAttemptDetail, ResultAttemptStep, ResultParameter, BROKEN, UNKNOWN,
};

pub const ATTEMPT_COLS: &str = "id, result_id, attempt_index, status, started_at, finished_at, duration_ms, message, trace, host, thread, created_at";

pub const ATTEMPT_STEP_COLS: &str = "id, attempt_id, parent_id, position, name, status, started_at, finished_at, duration_ms, message, trace, parameters, kind, created_at";

/// Insert a single attempt for a result (transactional).
pub async fn insert_attempt_tx(
    tx: &mut Transaction<'_, Postgres>,
    result_id: Uuid,
    attempt: &CreateResultAttempt,
) -> AppResult<ResultAttempt> {
    let status = normalize_attempt_status(&attempt.status);
    let row = sqlx::query_as::<_, ResultAttempt>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO result_attempts
             (result_id, attempt_index, status, started_at, finished_at, duration_ms,
              message, trace, host, thread)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
           RETURNING {ATTEMPT_COLS}"#
    )))
    .bind(result_id)
    .bind(attempt.attempt_index)
    .bind(&status)
    .bind(attempt.started_at)
    .bind(attempt.finished_at)
    .bind(attempt.duration_ms)
    .bind(&attempt.message)
    .bind(&attempt.trace)
    .bind(attempt.host.as_deref())
    .bind(attempt.thread.as_deref())
    .fetch_one(&mut **tx)
    .await?;
    insert_steps_tx(tx, row.id, None, &attempt.steps).await?;
    Ok(row)
}

fn normalize_step_kind(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "setup" => "setup".into(),
        "teardown" => "teardown".into(),
        _ => "step".into(),
    }
}

/// Recursively insert attempt steps (depth-first; position = sibling order).
async fn insert_steps_tx(
    tx: &mut Transaction<'_, Postgres>,
    attempt_id: Uuid,
    parent_id: Option<Uuid>,
    steps: &[CreateResultAttemptStep],
) -> AppResult<()> {
    for (position, step) in steps.iter().enumerate() {
        let status = if step.status.trim().is_empty() {
            UNKNOWN.to_string()
        } else {
            normalize_attempt_status(&step.status)
        };
        let kind = normalize_step_kind(&step.kind);
        let params = if step.parameters.is_null() {
            Value::Object(Default::default())
        } else {
            step.parameters.clone()
        };
        let row = sqlx::query_as::<_, ResultAttemptStep>(sqlx::AssertSqlSafe(format!(
            r#"INSERT INTO result_attempt_steps
                 (attempt_id, parent_id, position, name, status, duration_ms, message, trace,
                  parameters, kind)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
               RETURNING {ATTEMPT_STEP_COLS}"#
        )))
        .bind(attempt_id)
        .bind(parent_id)
        .bind(position as i32)
        .bind(step.name.trim())
        .bind(&status)
        .bind(step.duration_ms)
        .bind(&step.message)
        .bind(&step.trace)
        .bind(&params)
        .bind(&kind)
        .fetch_one(&mut **tx)
        .await?;
        if !step.steps.is_empty() {
            Box::pin(insert_steps_tx(tx, attempt_id, Some(row.id), &step.steps)).await?;
        }
    }
    Ok(())
}

/// Insert attempts for a result; empty list creates a single final attempt from
/// the result's own status/message/duration (backfill-compatible dual-write).
pub async fn insert_attempts_for_result_tx(
    tx: &mut Transaction<'_, Postgres>,
    result_id: Uuid,
    status: &str,
    message: &str,
    duration_ms: Option<i32>,
    executed_at: Option<DateTime<Utc>>,
    attempts: &[CreateResultAttempt],
) -> AppResult<Vec<ResultAttempt>> {
    if attempts.is_empty() {
        let one = CreateResultAttempt {
            attempt_index: 0,
            status: status.to_string(),
            started_at: executed_at,
            finished_at: executed_at,
            duration_ms,
            message: message.to_string(),
            trace: String::new(),
            host: None,
            thread: None,
            steps: vec![],
        };
        return Ok(vec![insert_attempt_tx(tx, result_id, &one).await?]);
    }
    let mut out = Vec::with_capacity(attempts.len());
    for a in attempts {
        out.push(insert_attempt_tx(tx, result_id, a).await?);
    }
    Ok(out)
}

/// Pool variant used after non-transactional inserts.
pub async fn ensure_default_attempt(
    pool: &PgPool,
    result_id: Uuid,
    status: &str,
    message: &str,
    duration_ms: Option<i32>,
    executed_at: Option<DateTime<Utc>>,
) -> AppResult<ResultAttempt> {
    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM result_attempts WHERE result_id = $1 LIMIT 1")
            .bind(result_id)
            .fetch_optional(pool)
            .await?;
    if let Some(id) = existing {
        let row = sqlx::query_as::<_, ResultAttempt>(sqlx::AssertSqlSafe(format!(
            "SELECT {ATTEMPT_COLS} FROM result_attempts WHERE id = $1"
        )))
        .bind(id)
        .fetch_one(pool)
        .await?;
        return Ok(row);
    }
    let mut tx = pool.begin().await?;
    let rows = insert_attempts_for_result_tx(
        &mut tx,
        result_id,
        status,
        message,
        duration_ms,
        executed_at,
        &[],
    )
    .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .next()
        .expect("default attempt always inserted"))
}

/// Replace attempts for a result (used by multi-attempt ingest before dual-write
/// lands on every path). Deletes existing attempts then inserts.
pub async fn replace_attempts(
    pool: &PgPool,
    result_id: Uuid,
    attempts: &[CreateResultAttempt],
) -> AppResult<Vec<ResultAttempt>> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM result_attempts WHERE result_id = $1")
        .bind(result_id)
        .execute(&mut *tx)
        .await?;
    let mut out = Vec::with_capacity(attempts.len().max(1));
    if attempts.is_empty() {
        // Keep invariant: every result has ≥1 attempt.
        let status: String = sqlx::query_scalar("SELECT status FROM test_results WHERE id = $1")
            .bind(result_id)
            .fetch_one(&mut *tx)
            .await?;
        out =
            insert_attempts_for_result_tx(&mut tx, result_id, &status, "", None, None, &[]).await?;
    } else {
        for a in attempts {
            out.push(insert_attempt_tx(&mut tx, result_id, a).await?);
        }
    }
    tx.commit().await?;
    Ok(out)
}

pub async fn list_attempts_for_result(
    pool: &PgPool,
    result_id: Uuid,
) -> AppResult<Vec<ResultAttempt>> {
    let rows = sqlx::query_as::<_, ResultAttempt>(sqlx::AssertSqlSafe(format!(
        "SELECT {ATTEMPT_COLS} FROM result_attempts WHERE result_id = $1 ORDER BY attempt_index ASC"
    )))
    .bind(result_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_attempt_details_for_result(
    pool: &PgPool,
    result_id: Uuid,
) -> AppResult<Vec<ResultAttemptDetail>> {
    let attempts = list_attempts_for_result(pool, result_id).await?;
    let mut out = Vec::with_capacity(attempts.len());
    for attempt in attempts {
        let steps = sqlx::query_as::<_, ResultAttemptStep>(sqlx::AssertSqlSafe(format!(
            "SELECT {ATTEMPT_STEP_COLS} FROM result_attempt_steps WHERE attempt_id = $1 ORDER BY position ASC, created_at ASC"
        )))
        .bind(attempt.id)
        .fetch_all(pool)
        .await?;
        out.push(ResultAttemptDetail { attempt, steps });
    }
    Ok(out)
}

/// Final attempt = highest attempt_index (started last by convention).
pub fn final_attempt(attempts: &[ResultAttempt]) -> Option<&ResultAttempt> {
    attempts.iter().max_by_key(|a| a.attempt_index)
}

/// Map attempt status onto run_item / legacy result vocabulary when needed.
/// Broken stays Broken on test_results; run_items without Broken use Failed.
pub fn attempt_status_for_run_item(status: &str) -> String {
    let n = normalize_attempt_status(status);
    match n.as_str() {
        BROKEN => crate::models::status::FAILED.to_string(),
        UNKNOWN => crate::models::status::UNTESTED.to_string(),
        other => other.to_string(),
    }
}

pub fn parameters_json(params: &[ResultParameter]) -> Value {
    serde_json::to_value(params).unwrap_or_else(|_| Value::Array(vec![]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_attempt_picks_highest_index() {
        let a = ResultAttempt {
            id: Uuid::nil(),
            result_id: Uuid::nil(),
            attempt_index: 0,
            status: "Failed".into(),
            started_at: None,
            finished_at: None,
            duration_ms: Some(10),
            message: String::new(),
            trace: String::new(),
            host: None,
            thread: None,
            created_at: Utc::now(),
        };
        let mut b = a.clone();
        b.attempt_index = 1;
        b.status = "Passed".into();
        assert_eq!(final_attempt(&[a, b.clone()]).unwrap().status, "Passed");
        assert_eq!(attempt_status_for_run_item("broken"), "Failed");
    }
}
