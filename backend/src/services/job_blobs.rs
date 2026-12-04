//! Off-row storage for large async ingest payloads (#427).

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::limits::MAX_UPLOAD_BYTES;

/// Bodies larger than this are stored in `job_payload_blobs` instead of `jobs.payload`.
pub const INLINE_JOB_CONTENT_MAX: usize = 64 * 1024;

pub async fn store_blob(pool: &PgPool, content: &str) -> AppResult<Uuid> {
    let byte_len = i32::try_from(content.len()).unwrap_or(i32::MAX);
    let id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO job_payload_blobs (content, byte_len)
           VALUES ($1, $2)
           RETURNING id"#,
    )
    .bind(content)
    .bind(byte_len)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

pub async fn load_blob(pool: &PgPool, id: Uuid) -> AppResult<String> {
    let content: Option<String> =
        sqlx::query_scalar("SELECT content FROM job_payload_blobs WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    content.ok_or_else(|| crate::error::AppError::NotFound(format!("job payload blob {id}")))
}

pub async fn delete_blob(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM job_payload_blobs WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Build an ingest job JSON payload, offloading large `content` to a blob row.
pub async fn ingest_job_payload(
    pool: &PgPool,
    run_id: Uuid,
    project_id: Uuid,
    format: &str,
    content: String,
    source: &str,
    upsert: bool,
    dry_run: bool,
) -> AppResult<serde_json::Value> {
    if content.len() > MAX_UPLOAD_BYTES {
        return Err(crate::error::AppError::PayloadTooLarge(format!(
            "ingest content exceeds {MAX_UPLOAD_BYTES} bytes"
        )));
    }
    let mut payload = serde_json::json!({
        "run_id": run_id,
        "project_id": project_id,
        "format": format,
        "source": source,
        "upsert": upsert,
        "dry_run": dry_run,
    });
    if content.len() > INLINE_JOB_CONTENT_MAX {
        let blob_id = store_blob(pool, &content).await?;
        payload["content_blob_id"] = serde_json::json!(blob_id);
    } else {
        payload["content"] = serde_json::json!(content);
    }
    Ok(payload)
}

const _: () = {
    assert!(INLINE_JOB_CONTENT_MAX < MAX_UPLOAD_BYTES);
    assert!(INLINE_JOB_CONTENT_MAX >= 16 * 1024);
};
