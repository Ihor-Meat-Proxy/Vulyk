use axum::{
    extract::{DefaultBodyLimit, FromRequest, Multipart, Path, Request, State},
    http::header,
    routing::get,
    Json, Router,
};
use serde_json::Value;
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::importers::{self, ImportContext, ImportInput, Importer};
use crate::limits::{
    detect_format, enforce_case_count, enforce_format_match, enforce_upload_size, MAX_UPLOAD_BYTES,
};
use crate::models::{
    FieldMapping, ImportMultipartRequest, ImportPreview, ImportPreviewRequest, ImportReport,
    ImportRunRequest, ImporterInfo,
};
use crate::routes::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/importers", get(list_importers))
        .route(
            "/api/v1/projects/{project_id}/imports:preview",
            axum::routing::post(preview_import),
        )
        .route(
            "/api/v1/projects/{project_id}/imports",
            axum::routing::post(run_import),
        )
        // Allow small multipart/JSON framing overhead above the file/content cap.
        .layer(DefaultBodyLimit::max(
            MAX_UPLOAD_BYTES.saturating_add(1024 * 1024),
        ))
}

#[utoipa::path(
    get,
    path = "/api/v1/importers",
    tag = "imports",
    responses((status = 200, body = [ImporterInfo]))
)]
pub async fn list_importers() -> AppResult<Json<Vec<ImporterInfo>>> {
    let list = importers::list()
        .into_iter()
        .map(|d| ImporterInfo {
            id: d.id,
            name: d.name,
            supported_formats: d.supported_formats,
            accepted_extensions: d.accepted_extensions,
            max_bytes: d.max_bytes,
            multi_file: d.multi_file,
            sample_url: d.sample_url,
        })
        .collect();
    Ok(Json(list))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/imports:preview",
    tag = "imports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body(
        content(
            (ImportPreviewRequest = "application/json"),
            (ImportMultipartRequest = "multipart/form-data")
        ),
        description = "JSON paste body or multipart file upload (`importer_id`, optional `format`, `file`, optional JSON `field_mapping` / `options`)."
    ),
    responses(
        (status = 200, body = ImportPreview),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found"),
        (status = 413, description = "Payload too large"),
        (status = 415, description = "Unsupported media type or format mismatch"),
        (status = 422, description = "Unprocessable entity")
    ),
    security(("bearer_auth" = []))
)]
pub async fn preview_import(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    req: Request,
) -> AppResult<Json<ImportPreview>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ImportCases,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    let parsed = parse_import_request(req, false).await?;
    let preview = run_preview(parsed).await?;
    Ok(Json(preview))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/imports",
    tag = "imports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body(
        content(
            (ImportRunRequest = "application/json"),
            (ImportMultipartRequest = "multipart/form-data")
        ),
        description = "JSON paste body or multipart file upload. Set `dry_run` to preview without writing."
    ),
    responses(
        (status = 200, description = "Import report or dry-run preview"),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found"),
        (status = 413, description = "Payload too large"),
        (status = 415, description = "Unsupported media type or format mismatch"),
        (status = 422, description = "Unprocessable entity")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_import(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    req: Request,
) -> AppResult<Json<Value>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ImportCases,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    let parsed = parse_import_request(req, true).await?;
    let dry_run = parsed.dry_run;
    let input_bytes = parsed.bytes.clone();
    let filename = parsed.filename.clone();
    let options = parsed.options.clone();
    let preview = run_preview(parsed).await?;
    if dry_run {
        return Ok(Json(serde_json::to_value(preview).unwrap_or_default()));
    }
    let importer = importers::get(&preview.importer_id)?;
    let report: ImportReport = importer
        .run(
            ImportContext {
                pool: state.pool.clone(),
                project_id,
            },
            ImportInput {
                format: preview.format.clone(),
                bytes: input_bytes,
                filename,
                field_mapping: preview.field_mapping.clone(),
                options,
            },
        )
        .await?;
    Ok(Json(serde_json::to_value(report).unwrap_or_default()))
}

#[derive(Clone)]
struct ParsedImport {
    importer_id: String,
    format: Option<String>,
    bytes: Vec<u8>,
    filename: Option<String>,
    field_mapping: FieldMapping,
    options: Value,
    dry_run: bool,
}

async fn run_preview(parsed: ParsedImport) -> AppResult<ImportPreview> {
    let importer = importers::get(&parsed.importer_id)?;
    let format = resolve_format(
        importer,
        parsed.format.as_deref(),
        parsed.filename.as_deref(),
        &parsed.bytes,
    )?;
    if !importer.supported_formats().contains(&format.as_str()) {
        return Err(AppError::BadRequest(format!(
            "importer {} does not support format {}",
            parsed.importer_id, format
        )));
    }
    enforce_format_match(&format, parsed.filename.as_deref(), &parsed.bytes)?;

    let mapping = if is_default_mapping(&parsed.field_mapping) {
        importers::default_mapping_for(&parsed.importer_id)
    } else {
        parsed.field_mapping.clone()
    };
    let preview = importer
        .preview(ImportInput {
            format: format.clone(),
            bytes: parsed.bytes,
            filename: parsed.filename,
            field_mapping: mapping,
            options: parsed.options,
        })
        .await?;
    enforce_case_count(preview.total)?;
    Ok(preview)
}

fn resolve_format(
    importer: &dyn Importer,
    format: Option<&str>,
    filename: Option<&str>,
    bytes: &[u8],
) -> AppResult<String> {
    if let Some(fmt) = format.map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(fmt.to_ascii_lowercase());
    }
    if let Some(detected) = detect_format(filename, bytes) {
        if importer.supported_formats().contains(&detected) {
            return Ok(detected.to_string());
        }
        if detected == "xlsx" {
            for cand in ["xlsx", "xls", "csv"] {
                if importer.supported_formats().contains(&cand) {
                    return Ok(cand.to_string());
                }
            }
        }
    }
    if importer.supported_formats().len() == 1 {
        return Ok(importer.supported_formats()[0].to_string());
    }
    Err(AppError::BadRequest(
        "format is required when it cannot be detected from the file".into(),
    ))
}

async fn parse_import_request(req: Request, allow_dry_run: bool) -> AppResult<ParsedImport> {
    let content_type = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();

    if content_type.starts_with("multipart/form-data") {
        return parse_multipart(req, allow_dry_run).await;
    }
    if content_type.starts_with("application/json") || content_type.is_empty() {
        return parse_json_body(req, allow_dry_run).await;
    }
    Err(AppError::UnsupportedMediaType(
        "expected application/json or multipart/form-data".into(),
    ))
}

async fn parse_json_body(req: Request, allow_dry_run: bool) -> AppResult<ParsedImport> {
    let bytes = axum::body::to_bytes(
        req.into_body(),
        MAX_UPLOAD_BYTES.saturating_add(1024 * 1024),
    )
    .await
    .map_err(|_| {
        AppError::PayloadTooLarge(format!("request body exceeds {MAX_UPLOAD_BYTES} bytes"))
    })?;
    if bytes.len() > MAX_UPLOAD_BYTES.saturating_add(1024 * 1024) {
        return Err(AppError::PayloadTooLarge(format!(
            "request body exceeds {MAX_UPLOAD_BYTES} bytes"
        )));
    }
    if bytes.is_empty() {
        return Err(AppError::BadRequest("empty request body".into()));
    }

    if allow_dry_run {
        let body: ImportRunRequest = serde_json::from_slice(&bytes).map_err(json_error)?;
        return json_to_parsed(
            body.importer_id,
            body.format,
            body.content,
            body.filename,
            body.field_mapping,
            body.options,
            body.dry_run,
        );
    }
    let body: ImportPreviewRequest = serde_json::from_slice(&bytes).map_err(json_error)?;
    json_to_parsed(
        body.importer_id,
        body.format,
        body.content,
        body.filename,
        body.field_mapping,
        body.options,
        false,
    )
}

fn json_to_parsed(
    importer_id: String,
    format: Option<String>,
    content: String,
    filename: Option<String>,
    field_mapping: FieldMapping,
    options: Value,
    dry_run: bool,
) -> AppResult<ParsedImport> {
    let bytes = content.into_bytes();
    enforce_upload_size(bytes.len())?;
    if bytes.is_empty() {
        return Err(AppError::BadRequest("import content is empty".into()));
    }
    Ok(ParsedImport {
        importer_id,
        format,
        bytes,
        filename,
        field_mapping,
        options,
        dry_run,
    })
}

fn json_error(err: serde_json::Error) -> AppError {
    if err.is_data() {
        AppError::UnprocessableEntity(format!("invalid import JSON: {err}"))
    } else {
        AppError::BadRequest(format!("invalid import JSON: {err}"))
    }
}

async fn parse_multipart(req: Request, allow_dry_run: bool) -> AppResult<ParsedImport> {
    let mut multipart = Multipart::from_request(req, &())
        .await
        .map_err(|e| AppError::BadRequest(format!("multipart: {e}")))?;

    let mut importer_id = None;
    let mut format = None;
    let mut filename = None;
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut field_mapping = FieldMapping::default();
    let mut options = Value::Object(serde_json::Map::new());
    let mut dry_run = false;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("multipart field: {e}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "importer_id" => {
                importer_id = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| AppError::BadRequest(format!("importer_id: {e}")))?,
                );
            }
            "format" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("format: {e}")))?;
                if !text.trim().is_empty() {
                    format = Some(text);
                }
            }
            "file" | "content" => {
                filename = field.file_name().map(|s| s.to_string()).or(filename);
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("file: {e}")))?;
                enforce_upload_size(data.len())?;
                file_bytes = Some(data.to_vec());
            }
            "filename" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("filename: {e}")))?;
                if !text.trim().is_empty() {
                    filename = Some(text);
                }
            }
            "field_mapping" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("field_mapping: {e}")))?;
                if !text.trim().is_empty() {
                    field_mapping = serde_json::from_str(&text).map_err(|e| {
                        AppError::UnprocessableEntity(format!("field_mapping: {e}"))
                    })?;
                }
            }
            "options" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("options: {e}")))?;
                if !text.trim().is_empty() {
                    options = serde_json::from_str(&text)
                        .map_err(|e| AppError::UnprocessableEntity(format!("options: {e}")))?;
                }
            }
            "dry_run" if allow_dry_run => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("dry_run: {e}")))?;
                dry_run = matches!(text.trim(), "1" | "true" | "TRUE" | "yes" | "on");
            }
            _ => {
                let _ = field.bytes().await;
            }
        }
    }

    let importer_id = importer_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("importer_id is required".into()))?;
    let bytes = file_bytes.ok_or_else(|| AppError::BadRequest("file is required".into()))?;
    if bytes.is_empty() {
        return Err(AppError::BadRequest("import file is empty".into()));
    }
    enforce_upload_size(bytes.len())?;

    Ok(ParsedImport {
        importer_id,
        format,
        bytes,
        filename,
        field_mapping,
        options,
        dry_run,
    })
}

fn is_default_mapping(mapping: &FieldMapping) -> bool {
    mapping.title == "title"
        && mapping.key == "key"
        && mapping.description == "description"
        && mapping.precondition == "precondition"
}

async fn ensure_project(state: &AppState, project_id: Uuid) -> AppResult<()> {
    let ok: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await?;
    if ok.is_none() {
        return Err(AppError::NotFound("project".into()));
    }
    Ok(())
}
