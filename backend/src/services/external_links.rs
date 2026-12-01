//! Polymorphic external tracker links (#247).
//!
//! Defect create/link dual-writes here; other entity types (case, requirement,
//! result) can attach later. Existing `defects.external_*` columns remain.

use serde_json::Value;
use uuid::Uuid;

use crate::error::AppResult;

#[derive(Debug, Clone)]
pub struct ExternalLinkWrite {
    pub project_id: Uuid,
    pub integration_id: Option<Uuid>,
    pub entity_type: &'static str,
    pub entity_id: Uuid,
    pub provider: String,
    pub external_id: Option<String>,
    pub external_key: Option<String>,
    pub external_url: String,
    pub title: String,
    pub status: String,
    pub metadata: Value,
}

/// Insert or refresh the primary link for an entity (defect dual-write).
pub async fn upsert_entity_link(pool: &sqlx::PgPool, link: &ExternalLinkWrite) -> AppResult<()> {
    // Prefer updating an existing row for this entity+integration (or null integration).
    let updated = sqlx::query(
        r#"UPDATE external_links
           SET provider = $5,
               external_id = $6,
               external_key = $7,
               external_url = $8,
               title = $9,
               status = $10,
               metadata = $11,
               updated_at = NOW()
           WHERE project_id = $1
             AND entity_type = $2
             AND entity_id = $3
             AND integration_id IS NOT DISTINCT FROM $4
           RETURNING id"#,
    )
    .bind(link.project_id)
    .bind(link.entity_type)
    .bind(link.entity_id)
    .bind(link.integration_id)
    .bind(&link.provider)
    .bind(&link.external_id)
    .bind(&link.external_key)
    .bind(&link.external_url)
    .bind(&link.title)
    .bind(&link.status)
    .bind(&link.metadata)
    .fetch_optional(pool)
    .await?;

    if updated.is_some() {
        return Ok(());
    }

    sqlx::query(
        r#"INSERT INTO external_links
           (project_id, integration_id, entity_type, entity_id, provider,
            external_id, external_key, external_url, title, status, metadata)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)"#,
    )
    .bind(link.project_id)
    .bind(link.integration_id)
    .bind(link.entity_type)
    .bind(link.entity_id)
    .bind(&link.provider)
    .bind(&link.external_id)
    .bind(&link.external_key)
    .bind(&link.external_url)
    .bind(&link.title)
    .bind(&link.status)
    .bind(&link.metadata)
    .execute(pool)
    .await?;

    Ok(())
}

/// Sync title/status/metadata onto defect-linked external_links rows.
pub async fn sync_defect_link_fields(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    defect_id: Uuid,
    title: &str,
    status: &str,
    metadata: &Value,
) -> AppResult<()> {
    sqlx::query(
        r#"UPDATE external_links
           SET title = $3, status = $4, metadata = $5, updated_at = NOW()
           WHERE project_id = $1 AND entity_type = 'defect' AND entity_id = $2"#,
    )
    .bind(project_id)
    .bind(defect_id)
    .bind(title)
    .bind(status)
    .bind(metadata)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn count_for_entity(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    entity_type: &str,
    entity_id: Uuid,
) -> AppResult<i64> {
    let n: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM external_links
           WHERE project_id = $1 AND entity_type = $2 AND entity_id = $3"#,
    )
    .bind(project_id)
    .bind(entity_type)
    .bind(entity_id)
    .fetch_one(pool)
    .await?;
    Ok(n)
}
