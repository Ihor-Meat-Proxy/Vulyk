//! Call-to-test expansion (#236): flatten `called_case_id` placeholders at
//! execute time with a maximum nesting depth of 5 and DFS cycle detection.

use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::TestStep;

/// Maximum nesting depth for call-to-test expansion (root case is depth 0).
pub const MAX_CALL_DEPTH: u32 = 5;

/// Load stored steps for a case (placeholders intact — no expansion).
async fn load_raw_steps(conn: &mut sqlx::PgConnection, case_id: Uuid) -> AppResult<Vec<TestStep>> {
    Ok(sqlx::query_as::<_, TestStep>(
        r#"SELECT id, case_id, position, action, expected_result, data,
                  shared_step_id, called_case_id
           FROM test_steps WHERE case_id = $1 ORDER BY position"#,
    )
    .bind(case_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// Expand call-to-test placeholders for execution (run item / empty result steps /
/// run report fallback). Regular and shared-step rows pass through; nested calls
/// recurse. Positions are renumbered 0..n-1 in the flat result.
pub async fn expand_steps_for_execution(
    pool: &sqlx::PgPool,
    case_id: Uuid,
) -> AppResult<Vec<TestStep>> {
    let mut conn = pool.acquire().await?;
    expand_steps(&mut conn, case_id).await
}

/// Same as [`expand_steps_for_execution`] but within an open transaction.
pub async fn expand_steps_for_execution_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    case_id: Uuid,
) -> AppResult<Vec<TestStep>> {
    expand_steps(tx, case_id).await
}

async fn expand_steps(
    conn: &mut sqlx::PgConnection,
    root_case_id: Uuid,
) -> AppResult<Vec<TestStep>> {
    let mut stack = vec![root_case_id];
    let mut out = Vec::new();
    expand_into(conn, root_case_id, 0, &mut stack, &mut out).await?;
    for (i, step) in out.iter_mut().enumerate() {
        step.position = i as i32;
    }
    Ok(out)
}

async fn expand_into(
    conn: &mut sqlx::PgConnection,
    case_id: Uuid,
    depth: u32,
    stack: &mut Vec<Uuid>,
    out: &mut Vec<TestStep>,
) -> AppResult<()> {
    let steps = load_raw_steps(conn, case_id).await?;
    for step in steps {
        let Some(called) = step.called_case_id else {
            // Plain or shared-step row (shared steps are already flattened at save).
            out.push(step);
            continue;
        };
        let next_depth = depth + 1;
        if next_depth > MAX_CALL_DEPTH {
            return Err(AppError::BadRequest(format!(
                "call-to-test nesting exceeds maximum depth of {MAX_CALL_DEPTH}"
            )));
        }
        if stack.contains(&called) {
            return Err(AppError::BadRequest("call-to-test cycle detected".into()));
        }
        stack.push(called);
        Box::pin(expand_into(conn, called, next_depth, stack, out)).await?;
        stack.pop();
    }
    Ok(())
}

/// How many distinct cases reference `case_id` via `called_case_id`.
pub async fn caller_count<'e, E>(executor: E, case_id: Uuid) -> AppResult<i64>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    Ok(sqlx::query_scalar(
        "SELECT COUNT(DISTINCT case_id) FROM test_steps WHERE called_case_id = $1",
    )
    .bind(case_id)
    .fetch_one(executor)
    .await?)
}

/// Reject delete when any step still calls this case.
pub async fn ensure_not_called<'e, E>(executor: E, case_id: Uuid) -> AppResult<()>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    let n = caller_count(executor, case_id).await?;
    if n > 0 {
        return Err(AppError::Conflict(format!(
            "case is referenced by call-to-test in {n} case(s)"
        )));
    }
    Ok(())
}

/// Reject bulk delete when a case outside `case_ids` still calls one of them.
/// Callers that are themselves in the delete set are allowed (both go away).
pub async fn ensure_not_called_outside_set<'e, E>(executor: E, case_ids: &[Uuid]) -> AppResult<()>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    if case_ids.is_empty() {
        return Ok(());
    }
    let n: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(DISTINCT case_id) FROM test_steps
           WHERE called_case_id = ANY($1) AND NOT (case_id = ANY($1))"#,
    )
    .bind(case_ids)
    .fetch_one(executor)
    .await?;
    if n > 0 {
        return Err(AppError::Conflict(format!(
            "case is referenced by call-to-test in {n} case(s)"
        )));
    }
    Ok(())
}
