//! Shared writer for the `audit_events` operator trail.

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

/// Insert one audit event. Failures propagate so callers can decide whether to
/// abort the surrounding mutation (existing rollback path uses `?`).
pub async fn record_audit(
    pool: &PgPool,
    actor_user_id: Option<Uuid>,
    action: &str,
    resource_type: Option<&str>,
    resource_id: Option<&str>,
    details: Value,
) -> AppResult<()> {
    sqlx::query(
        r#"INSERT INTO audit_events (actor_user_id, action, resource_type, resource_id, details)
           VALUES ($1, $2, $3, $4, $5)"#,
    )
    .bind(actor_user_id)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(details)
    .execute(pool)
    .await?;
    Ok(())
}

/// Convenience when both resource fields are known non-empty strings.
pub async fn record_audit_resource(
    pool: &PgPool,
    actor_user_id: Option<Uuid>,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    details: Value,
) -> AppResult<()> {
    record_audit(
        pool,
        actor_user_id,
        action,
        Some(resource_type),
        Some(resource_id),
        details,
    )
    .await
}
