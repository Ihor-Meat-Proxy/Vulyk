use axum::{
    extract::{DefaultBodyLimit, Path, State},
    routing::post,
    Json, Router,
};
use serde_json::json;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::ingest::parse_payload_with_project;
use crate::limits::{enforce_upload_size, MAX_UPLOAD_BYTES};
use crate::models::{BulkResultsRequest, BulkResultsResponse, IngestRequest, IngestResponse};
use crate::routes::AppState;
use crate::services::display_ids::resolve_run_id;
use crate::services::{ingest as ingest_svc, job_blobs, jobs as jobs_svc};

pub fn router() -> Router<AppState> {
    // Align HTTP body limit with MAX_UPLOAD_BYTES / Cucumber parser (#427).
    Router::new()
        .route("/api/v1/runs/{id}/results:bulk", post(bulk_results))
        .route("/api/v1/runs/{id}/ingest", post(ingest))
        .layer(DefaultBodyLimit::max(
            MAX_UPLOAD_BYTES.saturating_add(1024 * 1024),
        ))
}

#[utoipa::path(
    post,
    path = "/api/v1/runs/{id}/results:bulk",
    tag = "ingest",
    params(("id" = String, Path, description = "Run UUID, display_id, or slug")),
    request_body = BulkResultsRequest,
    responses(
        (status = 200, description = "Bulk insert summary", body = BulkResultsResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn bulk_results(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(id_param): Path<String>,
    Json(body): Json<BulkResultsRequest>,
) -> AppResult<Json<BulkResultsResponse>> {
    if body.results.is_empty() {
        return Err(AppError::BadRequest("results must not be empty".into()));
    }
    let id = resolve_run_id(&state.pool, None, &id_param).await?;
    let project_id = ingest_svc::ensure_run_exists(&state.pool, id).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::UploadResults,
    )
    .await?;

    if body.results.len() >= ingest_svc::ASYNC_THRESHOLD {
        let content = serde_json::to_string(&json!({
            "format": "vulyk/results@v1",
            "results": body.results,
        }))
        .unwrap_or_default();
        enforce_upload_size(content.len())?;
        let payload = job_blobs::ingest_job_payload(
            &state.pool,
            id,
            project_id,
            "vulyk_json",
            content,
            "bulk",
            body.upsert,
            body.dry_run,
        )
        .await?;
        let job = jobs_svc::enqueue(&state.pool, "ingest", payload, 5).await?;
        return Ok(Json(BulkResultsResponse {
            inserted: 0,
            updated: 0,
            unmatched_case_keys: vec![],
            job_id: Some(job.id),
            idempotent_replays: 0,
            auto_created_cases: vec![],
            dry_run: body.dry_run,
        }));
    }

    let report = ingest_svc::persist_results(
        &state.pool,
        id,
        project_id,
        &body.results,
        "bulk",
        body.upsert,
        body.dry_run,
    )
    .await?;
    Ok(Json(report))
}

#[utoipa::path(
    post,
    path = "/api/v1/runs/{id}/ingest",
    tag = "ingest",
    params(("id" = String, Path, description = "Run UUID, display_id, or slug")),
    request_body = IngestRequest,
    responses(
        (status = 200, description = "Ingest summary", body = IngestResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn ingest(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(id_param): Path<String>,
    Json(body): Json<IngestRequest>,
) -> AppResult<Json<IngestResponse>> {
    let id = resolve_run_id(&state.pool, None, &id_param).await?;
    let project_id = ingest_svc::ensure_run_exists(&state.pool, id).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::UploadResults,
    )
    .await?;
    let format = body.format.trim().to_lowercase();
    if format.is_empty() {
        return Err(AppError::BadRequest("format is required".into()));
    }
    if body.content.trim().is_empty() {
        return Err(AppError::BadRequest("content is required".into()));
    }
    enforce_upload_size(body.content.len())?;

    // Validate parse early even for async path so clients get fast feedback.
    let project_key = ingest_svc::project_key(&state.pool, project_id).await?;
    let parsed = parse_payload_with_project(&format, &body.content, Some(&project_key))
        .map_err(AppError::BadRequest)?;
    let source = if body.source.trim().is_empty() {
        format.clone()
    } else {
        body.source
    };

    let async_mode = body.async_mode || parsed.results.len() >= ingest_svc::ASYNC_THRESHOLD;

    if async_mode {
        let kind = if format.starts_with("junit") {
            "ingest_junit"
        } else {
            "ingest_json"
        };
        let payload = job_blobs::ingest_job_payload(
            &state.pool,
            id,
            project_id,
            &format,
            body.content,
            &source,
            true,
            body.dry_run,
        )
        .await?;
        let job = jobs_svc::enqueue(&state.pool, kind, payload, 5).await?;
        return Ok(Json(IngestResponse {
            inserted: 0,
            updated: 0,
            unmatched_case_keys: vec![],
            job_id: Some(job.id),
            parsed: parsed.results.len() as i64,
            auto_created_cases: vec![],
            dry_run: body.dry_run,
        }));
    }

    if body.created_by_name.is_some() || body.environment.is_some() || body.artifacts.is_some() {
        sqlx::query(
            r#"UPDATE test_runs SET
                 created_by_name = COALESCE($2, created_by_name),
                 environment = COALESCE($3, environment),
                 artifacts = COALESCE($4, artifacts),
                 updated_at = NOW()
               WHERE id = $1"#,
        )
        .bind(id)
        .bind(&body.created_by_name)
        .bind(&body.environment)
        .bind(&body.artifacts)
        .execute(&state.pool)
        .await?;
    }

    let report = ingest_svc::persist_results(
        &state.pool,
        id,
        project_id,
        &parsed.results,
        &source,
        true,
        body.dry_run,
    )
    .await?;

    Ok(Json(IngestResponse {
        inserted: report.inserted,
        updated: report.updated,
        unmatched_case_keys: report.unmatched_case_keys,
        job_id: None,
        parsed: parsed.results.len() as i64,
        auto_created_cases: report.auto_created_cases,
        dry_run: report.dry_run,
    }))
}
