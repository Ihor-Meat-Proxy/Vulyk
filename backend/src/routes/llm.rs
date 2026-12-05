//! LLM config admin + generate cases / automation / Q&A (W9).

use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use serde_json::Value;
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::llm::{build_provider, LlmRequest, ProviderConfig, ProviderKind};
use crate::models::{
    AskTestsRequest, AskTestsResponse, CaseGenerationSource, CreateCase, CreateLlmConfig,
    CreateLlmContextPreset, CreateProjectDocument, CreateStep, DiffPreviewRequest,
    DiffPreviewResponse, GenerateCasesFromDiffRequest, GenerateCasesFromDiffResponse,
    GenerateCasesRequest, GenerateCasesResponse, GenerateCodeRequest, GenerateCodeResponse,
    GeneratedCaseDraft, LlmConfigPublic, LlmConfigRow, LlmContextPreset, LlmContextPreviewResponse,
    LlmContextSelection, Page, ProjectDocument, ReviewQueueBulkRequest, ReviewQueueBulkResponse,
    ReviewQueueItem, ReviewQueueQuery, TestCase, TestCaseDetail, UpdateLlmConfig,
    UpdateLlmContextPreset,
};
use crate::routes::cases::{ensure_project, load_steps, replace_steps};
use crate::routes::AppState;
use crate::services::llm_context::{self, MAX_DOCUMENT_BYTES};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/llm/configs",
            get(list_configs).post(create_config),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/configs/{config_id}",
            get(get_config).put(update_config).delete(delete_config),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/generate-cases",
            axum::routing::post(generate_cases),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/context-preview",
            axum::routing::post(context_preview),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/context-presets",
            get(list_context_presets).post(create_context_preset),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
            get(get_context_preset)
                .put(update_context_preset)
                .delete(delete_context_preset),
        )
        .route(
            "/api/v1/projects/{project_id}/documents",
            get(list_project_documents).post(create_project_document),
        )
        .route(
            "/api/v1/projects/{project_id}/documents/{document_id}",
            get(get_project_document).delete(delete_project_document),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/diff-preview",
            axum::routing::post(diff_preview),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/generate-cases-from-diff",
            axum::routing::post(generate_cases_from_diff),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/generate-code",
            axum::routing::post(generate_code),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/ask",
            axum::routing::post(ask_tests),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/review-queue",
            get(list_review_queue),
        )
        .route(
            "/api/v1/projects/{project_id}/llm/review-queue/bulk",
            axum::routing::post(bulk_review_queue),
        )
        .route("/api/v1/llm/providers", get(list_provider_kinds))
}

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct ProviderKindInfo {
    pub id: String,
    pub name: String,
    pub default_base_url: Option<String>,
    pub requires_api_key: bool,
}

#[utoipa::path(
    get,
    path = "/api/v1/llm/providers",
    tag = "llm",
    responses(
        (status = 200, body = [ProviderKindInfo]),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_provider_kinds(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
) -> AppResult<Json<Vec<ProviderKindInfo>>> {
    if state.auth.required && auth.is_none() {
        return Err(AppError::Unauthorized("authentication required".into()));
    }
    Ok(Json(vec![
        info(ProviderKind::Ollama, "Ollama (local)", false),
        info(
            ProviderKind::OpenaiCompatible,
            "Unsloth / OpenAI-compatible local",
            false,
        ),
        info(ProviderKind::Openrouter, "OpenRouter", true),
        info(ProviderKind::Anthropic, "Anthropic Claude", true),
        info(ProviderKind::Gemini, "Google Gemini", true),
        info(ProviderKind::Openai, "OpenAI", true),
        info(ProviderKind::Xai, "xAI Grok", true),
        info(ProviderKind::Mock, "Mock (tests / offline)", false),
    ]))
}

fn info(kind: ProviderKind, name: &str, requires_api_key: bool) -> ProviderKindInfo {
    ProviderKindInfo {
        id: kind.as_str().into(),
        name: name.into(),
        default_base_url: kind.default_base_url().map(str::to_string),
        requires_api_key,
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/llm/configs",
    tag = "llm",
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = [LlmConfigPublic]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_configs(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<LlmConfigPublic>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let rows = sqlx::query_as::<_, LlmConfigRow>(
        r#"SELECT id, project_id, provider, name, base_url, model,
                  api_key_ciphertext, api_key_nonce, extra, is_default, created_at, updated_at
           FROM llm_configs
           WHERE project_id = $1 OR project_id IS NULL
           ORDER BY is_default DESC, name"#,
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.iter().map(LlmConfigRow::to_public).collect()))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/configs",
    tag = "llm",
    request_body = CreateLlmConfig,
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = LlmConfigPublic),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_config(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateLlmConfig>,
) -> AppResult<Json<LlmConfigPublic>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageLlmConfig,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let kind = ProviderKind::parse(&body.provider)?;
    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }

    let (ct, nonce) = match body
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(key) => {
            let (c, n) = state.secrets.encrypt(key)?;
            (Some(c), Some(n))
        }
        None => (None, None),
    };

    let scoped_project_id: Option<Uuid> = if body.global { None } else { Some(project_id) };

    if body.is_default {
        clear_default(&state.pool, scoped_project_id).await?;
    }

    let row = sqlx::query_as::<_, LlmConfigRow>(
        r#"INSERT INTO llm_configs
            (project_id, provider, name, base_url, model, api_key_ciphertext, api_key_nonce, extra, is_default)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
           RETURNING id, project_id, provider, name, base_url, model,
                     api_key_ciphertext, api_key_nonce, extra, is_default, created_at, updated_at"#,
    )
    .bind(scoped_project_id)
    .bind(kind.as_str())
    .bind(body.name.trim())
    .bind(&body.base_url)
    .bind(&body.model)
    .bind(ct)
    .bind(nonce)
    .bind(&body.extra)
    .bind(body.is_default)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(row.to_public()))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/llm/configs/{config_id}",
    tag = "llm",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("config_id" = Uuid, Path, description = "Config id")
    ),
    responses(
        (status = 200, body = LlmConfigPublic),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_config(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, config_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<LlmConfigPublic>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let row = load_config_row(&state.pool, project_id, config_id).await?;
    Ok(Json(row.to_public()))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/llm/configs/{config_id}",
    tag = "llm",
    request_body = UpdateLlmConfig,
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("config_id" = Uuid, Path, description = "Config id")
    ),
    responses(
        (status = 200, body = LlmConfigPublic),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_config(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, config_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateLlmConfig>,
) -> AppResult<Json<LlmConfigPublic>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageLlmConfig,
    )
    .await?;
    let existing = load_config_row(&state.pool, project_id, config_id).await?;
    let name = body.name.unwrap_or(existing.name);
    let base_url = body.base_url.or(existing.base_url);
    let model = body.model.unwrap_or(existing.model);
    let extra = body.extra.unwrap_or(existing.extra);
    let is_default = body.is_default.unwrap_or(existing.is_default);

    let (ct, nonce) = if let Some(key) = body.api_key {
        if key.is_empty() {
            (None, None)
        } else {
            let (c, n) = state.secrets.encrypt(&key)?;
            (Some(c), Some(n))
        }
    } else {
        (existing.api_key_ciphertext, existing.api_key_nonce)
    };

    if is_default {
        clear_default(&state.pool, existing.project_id).await?;
    }

    let row = sqlx::query_as::<_, LlmConfigRow>(
        r#"UPDATE llm_configs SET
             name = $1, base_url = $2, model = $3,
             api_key_ciphertext = $4, api_key_nonce = $5,
             extra = $6, is_default = $7, updated_at = NOW()
           WHERE id = $8
           RETURNING id, project_id, provider, name, base_url, model,
                     api_key_ciphertext, api_key_nonce, extra, is_default, created_at, updated_at"#,
    )
    .bind(&name)
    .bind(&base_url)
    .bind(&model)
    .bind(ct)
    .bind(nonce)
    .bind(&extra)
    .bind(is_default)
    .bind(config_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(row.to_public()))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/llm/configs/{config_id}",
    tag = "llm",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("config_id" = Uuid, Path, description = "Config id")
    ),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_config(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, config_id)): Path<(Uuid, Uuid)>,
) -> AppResult<crate::routes::tokens::StatusNoContent> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageLlmConfig,
    )
    .await?;
    let _ = load_config_row(&state.pool, project_id, config_id).await?;
    sqlx::query("DELETE FROM llm_configs WHERE id = $1")
        .bind(config_id)
        .execute(&state.pool)
        .await?;
    Ok(crate::routes::tokens::StatusNoContent)
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/generate-cases",
    tag = "llm",
    request_body = GenerateCasesRequest,
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = GenerateCasesResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn generate_cases(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<GenerateCasesRequest>,
) -> AppResult<Json<GenerateCasesResponse>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let resolved = resolve_provider(&state, project_id, body.config_id).await?;

    let selection = body.context_selection();
    let assembled = llm_context::assemble(&state.pool, project_id, &selection).await?;
    if assembled.prompt_text.trim().is_empty() {
        return Err(AppError::BadRequest(
            "provide requirements_text, requirement_ids, case_ids, document_ids, or repo context"
                .into(),
        ));
    }

    let system = format!(
        "You are a senior QA engineer. Generate up to {} test cases as a JSON array. \
         Each object: key_suffix, title, description, precondition, priority, \
         steps:[{{action, expected_result}}]. Use the provided context (requirements, \
         existing cases, repository files, documents) as ground truth. Return ONLY JSON.",
        body.count.clamp(1, 20)
    );
    let resp = resolved
        .provider
        .complete(LlmRequest {
            system,
            user: assembled.prompt_text,
            max_tokens: 4096,
        })
        .await?;

    let drafts = parse_case_drafts(&resp.text, project_id, &state.pool).await?;
    let mut persisted = Vec::new();
    let mut similar_warnings = Vec::new();
    if body.persist {
        let attr = crate::services::case_generation::GenerationAttribution::requirements(
            &resp.provider,
            &resp.model,
            resolved.config_id,
        );
        for draft in &drafts {
            let neighbors = crate::services::case_generation::find_similar_neighbors_for_text(
                &state.pool,
                project_id,
                &draft.title,
                &draft.description,
                None,
                Some(1),
                None,
            )
            .await?;
            if let Some(hit) = neighbors.into_iter().find(|n| n.duplicate_warning) {
                let skipped = body.skip_similar;
                similar_warnings.push(crate::models::GenerateSimilarWarning {
                    draft_title: draft.title.clone(),
                    neighbor_case_id: hit.case.id,
                    neighbor_key: hit.case.key.clone(),
                    neighbor_title: hit.case.title.clone(),
                    score: hit.score,
                    skipped,
                });
                if skipped {
                    continue;
                }
            }
            let create = CreateCase {
                key: None,
                title: draft.title.clone(),
                suite_id: body.suite_id,
                description: draft.description.clone(),
                precondition: draft.precondition.clone(),
                priority: draft.priority.clone(),
                status: "draft".into(),
                steps: draft.steps.clone(),
                tag_ids: vec![],
                tag_names: vec![],
                external_key: Some(draft.key.clone()),
                automation_id: None,
                sort_order: None,
            };
            let mut detail = insert_case(&state.pool, project_id, create).await?;
            let generation = crate::services::case_generation::upsert_generation_source(
                &state.pool,
                detail.case.id,
                &attr,
            )
            .await?;
            detail.generation = Some(generation);
            persisted.push(detail);
        }
    } else {
        // Preview path: still surface near-duplicates so the UI can warn.
        for draft in &drafts {
            let neighbors = crate::services::case_generation::find_similar_neighbors_for_text(
                &state.pool,
                project_id,
                &draft.title,
                &draft.description,
                None,
                Some(1),
                None,
            )
            .await?;
            if let Some(hit) = neighbors.into_iter().find(|n| n.duplicate_warning) {
                similar_warnings.push(crate::models::GenerateSimilarWarning {
                    draft_title: draft.title.clone(),
                    neighbor_case_id: hit.case.id,
                    neighbor_key: hit.case.key.clone(),
                    neighbor_title: hit.case.title.clone(),
                    score: hit.score,
                    skipped: false,
                });
            }
        }
    }

    Ok(Json(GenerateCasesResponse {
        provider: resp.provider,
        model: resp.model,
        drafts,
        persisted,
        similar_warnings,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/context-preview",
    tag = "llm",
    request_body = LlmContextSelection,
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = LlmContextPreviewResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn context_preview(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<LlmContextSelection>,
) -> AppResult<Json<LlmContextPreviewResponse>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let assembled = llm_context::assemble(&state.pool, project_id, &body).await?;
    Ok(Json(LlmContextPreviewResponse {
        items: llm_context::preview_items(&assembled),
        total_approx_tokens: assembled.total_approx_tokens,
        selected_approx_tokens: assembled.selected_approx_tokens,
        token_budget: assembled.token_budget,
    }))
}

const PRESET_NAME_UNIQUE: &str = "llm_context_presets_project_id_name_key";

fn map_preset_name_conflict(err: sqlx::Error) -> AppError {
    match &err {
        sqlx::Error::Database(db) if db.constraint() == Some(PRESET_NAME_UNIQUE) => {
            AppError::Conflict("a context preset with this name already exists".into())
        }
        _ => err.into(),
    }
}

fn normalize_preset_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }
    if name.len() > 200 {
        return Err(AppError::BadRequest("name too long (max 200)".into()));
    }
    Ok(name.to_string())
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/llm/context-presets",
    tag = "llm",
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, body = [LlmContextPreset]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_context_presets(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<LlmContextPreset>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let rows = sqlx::query_as::<_, LlmContextPreset>(
        r#"SELECT id, project_id, name, payload, created_at, updated_at, created_by
           FROM llm_context_presets WHERE project_id = $1 ORDER BY name"#,
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/context-presets",
    tag = "llm",
    request_body = CreateLlmContextPreset,
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, body = LlmContextPreset),
        (status = 409, description = "Name already used in this project"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_context_preset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateLlmContextPreset>,
) -> AppResult<Json<LlmContextPreset>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let name = normalize_preset_name(&body.name)?;
    if !body.payload.is_object() {
        return Err(AppError::BadRequest("payload must be a JSON object".into()));
    }
    let created_by = auth
        .as_ref()
        .filter(|u| u.id() != Uuid::nil())
        .map(|u| u.id());
    let row = sqlx::query_as::<_, LlmContextPreset>(
        r#"INSERT INTO llm_context_presets (project_id, name, payload, created_by)
           VALUES ($1, $2, $3, $4)
           RETURNING id, project_id, name, payload, created_at, updated_at, created_by"#,
    )
    .bind(project_id)
    .bind(&name)
    .bind(&body.payload)
    .bind(created_by)
    .fetch_one(&state.pool)
    .await
    .map_err(map_preset_name_conflict)?;
    Ok(Json(row))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
    tag = "llm",
    params(("project_id" = Uuid, Path), ("preset_id" = Uuid, Path)),
    responses(
        (status = 200, body = LlmContextPreset),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_context_preset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, preset_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<LlmContextPreset>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    let row = sqlx::query_as::<_, LlmContextPreset>(
        r#"SELECT id, project_id, name, payload, created_at, updated_at, created_by
           FROM llm_context_presets WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(preset_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("context preset".into()))?;
    Ok(Json(row))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
    tag = "llm",
    request_body = UpdateLlmContextPreset,
    params(("project_id" = Uuid, Path), ("preset_id" = Uuid, Path)),
    responses(
        (status = 200, body = LlmContextPreset),
        (status = 409, description = "Name already used in this project"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_context_preset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, preset_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateLlmContextPreset>,
) -> AppResult<Json<LlmContextPreset>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    let existing = sqlx::query_as::<_, LlmContextPreset>(
        r#"SELECT id, project_id, name, payload, created_at, updated_at, created_by
           FROM llm_context_presets WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(preset_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("context preset".into()))?;

    let name = if let Some(n) = body.name.as_deref() {
        normalize_preset_name(n)?
    } else {
        existing.name
    };
    let payload = if let Some(p) = body.payload {
        if !p.is_object() {
            return Err(AppError::BadRequest("payload must be a JSON object".into()));
        }
        p
    } else {
        existing.payload
    };

    let row = sqlx::query_as::<_, LlmContextPreset>(
        r#"UPDATE llm_context_presets
           SET name = $3, payload = $4, updated_at = NOW()
           WHERE project_id = $1 AND id = $2
           RETURNING id, project_id, name, payload, created_at, updated_at, created_by"#,
    )
    .bind(project_id)
    .bind(preset_id)
    .bind(&name)
    .bind(&payload)
    .fetch_one(&state.pool)
    .await
    .map_err(map_preset_name_conflict)?;
    Ok(Json(row))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
    tag = "llm",
    params(("project_id" = Uuid, Path), ("preset_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_context_preset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, preset_id)): Path<(Uuid, Uuid)>,
) -> AppResult<crate::routes::tokens::StatusNoContent> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    let res = sqlx::query("DELETE FROM llm_context_presets WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(preset_id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("context preset".into()));
    }
    Ok(crate::routes::tokens::StatusNoContent)
}

fn normalize_document_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }
    if name.len() > 260 {
        return Err(AppError::BadRequest("name too long (max 260)".into()));
    }
    Ok(name.to_string())
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/documents",
    tag = "documents",
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, body = [ProjectDocument]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_project_documents(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<ProjectDocument>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    // List omits content body (empty string) for bandwidth; use GET by id for text.
    let rows = sqlx::query_as::<_, ProjectDocument>(
        r#"SELECT id, project_id, name, content_type, ''::text AS content, size_bytes,
                  created_at, created_by
           FROM project_documents WHERE project_id = $1 ORDER BY created_at DESC"#,
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/documents",
    tag = "documents",
    request_body = CreateProjectDocument,
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, body = ProjectDocument),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_project_document(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateProjectDocument>,
) -> AppResult<Json<ProjectDocument>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let name = normalize_document_name(&body.name)?;
    let content_type = llm_context::normalize_document_content_type(&body.content_type)?;
    if body.content.is_empty() {
        return Err(AppError::BadRequest("content required".into()));
    }
    if body.content.len() > MAX_DOCUMENT_BYTES {
        return Err(AppError::BadRequest(format!(
            "content too large (max {MAX_DOCUMENT_BYTES} bytes)"
        )));
    }
    let created_by = auth
        .as_ref()
        .filter(|u| u.id() != Uuid::nil())
        .map(|u| u.id());
    let size_bytes = body.content.len() as i32;
    let row = sqlx::query_as::<_, ProjectDocument>(
        r#"INSERT INTO project_documents
            (project_id, name, content_type, content, size_bytes, created_by)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING id, project_id, name, content_type, content, size_bytes, created_at, created_by"#,
    )
    .bind(project_id)
    .bind(&name)
    .bind(&content_type)
    .bind(&body.content)
    .bind(size_bytes)
    .bind(created_by)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(row))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/documents/{document_id}",
    tag = "documents",
    params(("project_id" = Uuid, Path), ("document_id" = Uuid, Path)),
    responses(
        (status = 200, body = ProjectDocument),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Document not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_project_document(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, document_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<ProjectDocument>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    let row = sqlx::query_as::<_, ProjectDocument>(
        r#"SELECT id, project_id, name, content_type, content, size_bytes, created_at, created_by
           FROM project_documents WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(document_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("document".into()))?;
    Ok(Json(row))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/documents/{document_id}",
    tag = "documents",
    params(("project_id" = Uuid, Path), ("document_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Document not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_project_document(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, document_id)): Path<(Uuid, Uuid)>,
) -> AppResult<crate::routes::tokens::StatusNoContent> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    let res = sqlx::query("DELETE FROM project_documents WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(document_id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("document".into()));
    }
    Ok(crate::routes::tokens::StatusNoContent)
}

const DEFAULT_DIFF_TOKEN_BUDGET: i64 = 8_000;

struct DiffSelection {
    base_ref: String,
    head_ref: String,
    head_sha: Option<String>,
    base_sha: Option<String>,
    pull_number: Option<i64>,
    pull_url: Option<String>,
    all_files: Vec<crate::services::automation_repo_diff::DiffFileEntry>,
    selected_files: Vec<crate::services::automation_repo_diff::DiffFileEntry>,
    total_approx_tokens: i64,
    selected_approx_tokens: i64,
    token_budget: i64,
    provider: String,
    repo_id: Uuid,
}

#[allow(clippy::too_many_arguments)]
async fn resolve_diff_selection(
    state: &AppState,
    project_id: Uuid,
    repo_id: Uuid,
    base_ref: Option<&str>,
    head_ref: Option<&str>,
    pull_number: Option<i64>,
    include_paths: &[String],
    exclude_paths: &[String],
    token_budget: Option<i64>,
) -> AppResult<DiffSelection> {
    let repo = crate::services::automation_repo::load_repo_by_id(&state.pool, repo_id)
        .await?
        .ok_or_else(|| AppError::NotFound("automation repo".into()))?;
    if !crate::services::automation_repo::repo_linked_to_project(&state.pool, project_id, repo_id)
        .await?
    {
        return Err(AppError::BadRequest(
            "automation repo is not linked to this project".into(),
        ));
    }
    let token = match (&repo.token_ciphertext, &repo.token_nonce) {
        (Some(ct), Some(nonce)) => Some(state.secrets.decrypt(ct, nonce)?),
        _ => None,
    };
    let ci_policy = crate::settings::load_ci_url_policy(&state.pool).await?;
    let mut pull_url = None;
    let (base, head) = if let Some(num) = pull_number {
        let pulls = crate::services::automation_repo_diff::list_pull_requests(
            &repo.provider,
            &repo.remote_url,
            token.as_deref(),
            &ci_policy,
        )
        .await?;
        let pr = pulls.into_iter().find(|p| p.number == num).ok_or_else(|| {
            AppError::NotFound(format!("open pull/merge request #{num} not found"))
        })?;
        pull_url = pr.html_url.clone();
        let base = if pr.target_branch.is_empty() {
            repo.branch.clone()
        } else {
            pr.target_branch
        };
        let head = if pr.source_branch.is_empty() {
            pr.head_sha.clone().unwrap_or_default()
        } else {
            pr.source_branch
        };
        if head.is_empty() {
            return Err(AppError::BadRequest(
                "pull request is missing a source branch / head SHA".into(),
            ));
        }
        (base, head)
    } else {
        let base = base_ref
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(repo.branch.as_str())
            .to_string();
        let head = head_ref
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::BadRequest("head_ref or pull_number required".into()))?
            .to_string();
        (base, head)
    };

    let compare = crate::services::automation_repo_diff::compare_refs(
        &repo.provider,
        &repo.remote_url,
        &base,
        &head,
        token.as_deref(),
        true,
        &ci_policy,
    )
    .await?;
    let budget = token_budget.unwrap_or(DEFAULT_DIFF_TOKEN_BUDGET).max(500);
    let include = if include_paths.is_empty() {
        None
    } else {
        Some(include_paths)
    };
    let exclude = if exclude_paths.is_empty() {
        None
    } else {
        Some(exclude_paths)
    };
    let (selected, used) = crate::services::automation_repo_diff::select_files_for_budget(
        &compare.files,
        include,
        exclude,
        budget,
    );
    Ok(DiffSelection {
        base_ref: compare.base_ref,
        head_ref: compare.head_ref,
        head_sha: compare.head_sha,
        base_sha: compare.base_sha,
        pull_number,
        pull_url,
        total_approx_tokens: compare.total_approx_tokens,
        all_files: compare
            .files
            .into_iter()
            .map(|mut f| {
                f.patch = None;
                f
            })
            .collect(),
        selected_files: selected,
        selected_approx_tokens: used,
        token_budget: budget,
        provider: repo.provider,
        repo_id: repo.id,
    })
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/diff-preview",
    tag = "llm",
    request_body = DiffPreviewRequest,
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, body = DiffPreviewResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn diff_preview(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<DiffPreviewRequest>,
) -> AppResult<Json<DiffPreviewResponse>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let sel = resolve_diff_selection(
        &state,
        project_id,
        body.repo_id,
        body.base_ref.as_deref(),
        body.head_ref.as_deref(),
        body.pull_number,
        &body.include_paths,
        &body.exclude_paths,
        body.token_budget,
    )
    .await?;
    let selected_meta: Vec<_> = sel
        .selected_files
        .into_iter()
        .map(|mut f| {
            f.patch = None;
            f
        })
        .collect();
    Ok(Json(DiffPreviewResponse {
        base_ref: sel.base_ref,
        head_ref: sel.head_ref,
        base_sha: sel.base_sha,
        head_sha: sel.head_sha,
        pull_number: sel.pull_number,
        pull_url: sel.pull_url,
        files: sel.all_files,
        selected_files: selected_meta,
        total_approx_tokens: sel.total_approx_tokens,
        selected_approx_tokens: sel.selected_approx_tokens,
        token_budget: sel.token_budget,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/generate-cases-from-diff",
    tag = "llm",
    request_body = GenerateCasesFromDiffRequest,
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, body = GenerateCasesFromDiffResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn generate_cases_from_diff(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<GenerateCasesFromDiffRequest>,
) -> AppResult<Json<GenerateCasesFromDiffResponse>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let resolved = resolve_provider(&state, project_id, body.config_id).await?;
    let sel = resolve_diff_selection(
        &state,
        project_id,
        body.repo_id,
        body.base_ref.as_deref(),
        body.head_ref.as_deref(),
        body.pull_number,
        &body.include_paths,
        &body.exclude_paths,
        body.token_budget,
    )
    .await?;
    if sel.selected_files.is_empty() {
        return Err(AppError::BadRequest(
            "no changed files selected for generation (adjust include/exclude or refs)".into(),
        ));
    }

    let mut diff_blob = String::new();
    for f in &sel.selected_files {
        diff_blob.push_str(&format!(
            "### {} ({}) +{} -{}\n",
            f.path, f.status, f.additions, f.deletions
        ));
        if let Some(patch) = &f.patch {
            diff_blob.push_str(patch);
            diff_blob.push('\n');
        }
    }
    let system = format!(
        "You are a senior QA engineer. From the git diff below, generate up to {} focused \
         regression / verification test cases as a JSON array. Each object: key_suffix, title, \
         description, precondition, priority, steps:[{{action, expected_result}}]. \
         Prefer cases that validate the changed behavior. Return ONLY JSON.",
        body.count.clamp(1, 20)
    );
    let mut user = format!(
        "Repository provider: {}\nBase: {} ({})\nHead: {} ({})\n",
        sel.provider,
        sel.base_ref,
        sel.base_sha.as_deref().unwrap_or("?"),
        sel.head_ref,
        sel.head_sha.as_deref().unwrap_or("?"),
    );
    if let Some(n) = sel.pull_number {
        user.push_str(&format!("Pull/MR: #{n}\n"));
    }
    user.push_str("\n## Diff\n");
    user.push_str(&diff_blob);
    if !body.extra_instructions.trim().is_empty() {
        user.push_str("\n## Extra instructions\n");
        user.push_str(body.extra_instructions.trim());
    }

    let resp = resolved
        .provider
        .complete(LlmRequest {
            system,
            user,
            max_tokens: 4096,
        })
        .await?;
    let drafts = parse_case_drafts(&resp.text, project_id, &state.pool).await?;
    let included_paths: Vec<String> = sel.selected_files.iter().map(|f| f.path.clone()).collect();
    let mut persisted = Vec::new();
    let attr = crate::services::case_generation::GenerationAttribution {
        source: "diff".into(),
        repo_id: Some(sel.repo_id),
        provider: sel.provider.clone(),
        pull_number: sel.pull_number.map(|n| n as i32),
        pull_url: sel.pull_url.clone(),
        base_ref: sel.base_ref.clone(),
        head_ref: sel.head_ref.clone(),
        commit_sha: sel.head_sha.clone(),
        included_paths: included_paths.clone(),
        meta: serde_json::json!({
            "token_budget": sel.token_budget,
            "selected_approx_tokens": sel.selected_approx_tokens,
        }),
        llm_provider: resp.provider.clone(),
        llm_model: resp.model.clone(),
        llm_config_id: resolved.config_id,
    };
    let mut generation_template = CaseGenerationSource {
        case_id: Uuid::nil(),
        source: attr.source.clone(),
        repo_id: attr.repo_id,
        provider: attr.provider.clone(),
        pull_number: attr.pull_number,
        pull_url: attr.pull_url.clone(),
        base_ref: attr.base_ref.clone(),
        head_ref: attr.head_ref.clone(),
        commit_sha: attr.commit_sha.clone(),
        included_paths: attr.included_paths.clone(),
        meta: attr.meta.clone(),
        llm_provider: attr.llm_provider.clone(),
        llm_model: attr.llm_model.clone(),
        llm_config_id: attr.llm_config_id,
        created_at: chrono::Utc::now(),
    };
    if body.persist {
        for draft in &drafts {
            let create = CreateCase {
                key: None,
                title: draft.title.clone(),
                suite_id: body.suite_id,
                description: draft.description.clone(),
                precondition: draft.precondition.clone(),
                priority: draft.priority.clone(),
                status: "draft".into(),
                steps: draft.steps.clone(),
                tag_ids: vec![],
                tag_names: vec![],
                external_key: Some(draft.key.clone()),
                automation_id: None,
                sort_order: None,
            };
            let mut detail = insert_case(&state.pool, project_id, create).await?;
            let generation = crate::services::case_generation::upsert_generation_source(
                &state.pool,
                detail.case.id,
                &attr,
            )
            .await?;
            generation_template = generation.clone();
            detail.generation = Some(generation);
            persisted.push(detail);
        }
    }

    let selected_meta: Vec<_> = sel
        .selected_files
        .into_iter()
        .map(|mut f| {
            f.patch = None;
            f
        })
        .collect();

    Ok(Json(GenerateCasesFromDiffResponse {
        provider: resp.provider,
        model: resp.model,
        drafts,
        persisted,
        generation: Some(generation_template),
        selected_files: selected_meta,
        selected_approx_tokens: sel.selected_approx_tokens,
        head_sha: sel.head_sha,
        base_ref: sel.base_ref,
        head_ref: sel.head_ref,
        pull_number: sel.pull_number,
        pull_url: sel.pull_url,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/llm/review-queue",
    tag = "llm",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ReviewQueueQuery
    ),
    responses(
        (status = 200, body = Page<ReviewQueueItem>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_review_queue(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ReviewQueueQuery>,
) -> AppResult<Json<Page<ReviewQueueItem>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let page = crate::services::case_generation::list_review_queue(
        &state.pool,
        project_id,
        query.source.as_deref(),
        query.model.as_deref(),
        query.limit,
        query.offset,
    )
    .await?;
    Ok(Json(page))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/review-queue/bulk",
    tag = "llm",
    request_body = ReviewQueueBulkRequest,
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = ReviewQueueBulkResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn bulk_review_queue(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<ReviewQueueBulkRequest>,
) -> AppResult<Json<ReviewQueueBulkResponse>> {
    let permission = match body.action.as_str() {
        "reject" => Permission::DeleteCases,
        "accept" => Permission::CreateEditCases,
        other => {
            return Err(AppError::BadRequest(format!(
                "invalid action '{other}'; expected accept|reject"
            )));
        }
    };
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        permission,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let resp = crate::services::case_generation::bulk_review_queue(
        &state.pool,
        project_id,
        &body.action,
        &body.items,
    )
    .await?;
    Ok(Json(resp))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/generate-code",
    tag = "llm",
    request_body = GenerateCodeRequest,
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = GenerateCodeResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn generate_code(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<GenerateCodeRequest>,
) -> AppResult<Json<GenerateCodeResponse>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    if body.case_ids.is_empty() {
        return Err(AppError::BadRequest("case_ids required".into()));
    }
    let resolved = resolve_provider(&state, project_id, body.config_id).await?;
    let framework = body.framework.to_lowercase();
    if framework != "playwright" && framework != "pytest" {
        return Err(AppError::BadRequest(
            "framework must be playwright or pytest".into(),
        ));
    }

    let mut bundle = String::new();
    let mut query_parts = Vec::new();
    for case_id in &body.case_ids {
        let case = sqlx::query_as::<_, TestCase>(
            r#"SELECT id, project_id, suite_id, key, title, description, precondition,
                      priority, status, version, external_key, automation_id, sort_order, created_at, updated_at
               FROM test_cases WHERE id = $1 AND project_id = $2"#,
        )
        .bind(case_id)
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("case".into()))?;
        let steps = load_steps(&state.pool, case.id).await?;
        query_parts.push(format!("{} {}", case.key, case.title));
        query_parts.push(case.description.clone());
        bundle.push_str(&format!(
            "Case {} — {}\nDescription: {}\nPrecondition: {}\nSteps:\n",
            case.key, case.title, case.description, case.precondition
        ));
        for s in steps {
            query_parts.push(s.action.clone());
            bundle.push_str(&format!(
                "  {}. {} => {}\n",
                s.position + 1,
                s.action,
                s.expected_result
            ));
        }
        bundle.push('\n');
    }

    let selected_repo = if let Some(rid) = body.repo_id {
        let repo = crate::services::automation_repo::load_repo_by_id(&state.pool, rid)
            .await?
            .ok_or_else(|| AppError::NotFound("automation repo".into()))?;
        let links =
            crate::services::automation_repo::project_ids_for_repo(&state.pool, rid).await?;
        if !links.contains(&project_id) && repo.project_id != Some(project_id) {
            return Err(AppError::BadRequest(
                "automation repo is not linked to this project".into(),
            ));
        }
        Some(repo)
    } else {
        crate::services::automation_repo::load_repo_for_project(&state.pool, project_id).await?
    };
    let (context_files, repo_context) = if let Some(repo) = selected_repo {
        if repo.index_status == "ready" {
            let q = format!("{framework} {}", query_parts.join(" "));
            crate::services::automation_repo::retrieve_context(&state.pool, repo.id, &q, None)
                .await?
        } else {
            (vec![], String::new())
        }
    } else {
        (vec![], String::new())
    };

    let system = format!(
        "You write test automation. Produce {framework} code for the given cases. \
         Prefer reusing existing page objects, fixtures, helpers, and import styles from the \
         repository context when provided. Return only the source code. Mark as automation generation."
    );
    let user = if repo_context.is_empty() {
        format!("FRAMEWORK: {framework}\n\n{bundle}")
    } else {
        format!(
            "FRAMEWORK: {framework}\n\n## Repository context (reuse patterns/imports)\n{repo_context}\n\n## Cases to automate\n{bundle}"
        )
    };
    let resp = resolved
        .provider
        .complete(LlmRequest {
            system,
            user,
            max_tokens: 4096,
        })
        .await?;

    Ok(Json(GenerateCodeResponse {
        provider: resp.provider,
        model: resp.model,
        framework,
        code: resp.text,
        context_files,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/llm/ask",
    tag = "llm",
    request_body = AskTestsRequest,
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, body = AskTestsResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn ask_tests(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<AskTestsRequest>,
) -> AppResult<Json<AskTestsResponse>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::LlmAssist,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    if body.question.trim().is_empty() {
        return Err(AppError::BadRequest("question required".into()));
    }
    let resolved = resolve_provider(&state, project_id, body.config_id).await?;

    let cases: Vec<TestCase> = if body.case_ids.is_empty() {
        sqlx::query_as::<_, TestCase>(
            r#"SELECT id, project_id, suite_id, key, title, description, precondition,
                      priority, status, version, external_key, automation_id, sort_order, created_at, updated_at
               FROM test_cases WHERE project_id = $1
               ORDER BY updated_at DESC LIMIT 40"#,
        )
        .bind(project_id)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as::<_, TestCase>(
            r#"SELECT id, project_id, suite_id, key, title, description, precondition,
                      priority, status, version, external_key, automation_id, sort_order, created_at, updated_at
               FROM test_cases WHERE project_id = $1 AND id = ANY($2)"#,
        )
        .bind(project_id)
        .bind(&body.case_ids)
        .fetch_all(&state.pool)
        .await?
    };

    let mut ctx = String::from("Project test catalogue:\n");
    for c in &cases {
        ctx.push_str(&format!(
            "- {} | {} | {} | {}\n",
            c.key, c.title, c.priority, c.status
        ));
        if !c.description.is_empty() {
            ctx.push_str(&format!("  {}\n", c.description));
        }
    }

    let resp = resolved
        .provider
        .complete(LlmRequest {
            system: "You are a Q&A assistant over a project's test cases. Be concise and cite case keys when relevant.".into(),
            user: format!("Question: {}\n\n{ctx}", body.question.trim()),
            max_tokens: 2048,
        })
        .await?;

    Ok(Json(AskTestsResponse {
        provider: resp.provider,
        model: resp.model,
        answer: resp.text,
    }))
}

async fn clear_default(pool: &sqlx::PgPool, project_id: Option<Uuid>) -> AppResult<()> {
    match project_id {
        Some(pid) => {
            sqlx::query("UPDATE llm_configs SET is_default = FALSE WHERE project_id = $1")
                .bind(pid)
                .execute(pool)
                .await?;
        }
        None => {
            sqlx::query("UPDATE llm_configs SET is_default = FALSE WHERE project_id IS NULL")
                .execute(pool)
                .await?;
        }
    }
    Ok(())
}

async fn load_config_row(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    config_id: Uuid,
) -> AppResult<LlmConfigRow> {
    ensure_project(pool, project_id).await?;
    sqlx::query_as::<_, LlmConfigRow>(
        r#"SELECT id, project_id, provider, name, base_url, model,
                  api_key_ciphertext, api_key_nonce, extra, is_default, created_at, updated_at
           FROM llm_configs
           WHERE id = $1 AND (project_id = $2 OR project_id IS NULL)"#,
    )
    .bind(config_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("llm config".into()))
}

/// Resolved LLM adapter plus optional `llm_configs` row id (for provenance).
pub(crate) struct ResolvedLlm {
    pub provider: Box<dyn crate::llm::LlmProvider>,
    pub config_id: Option<Uuid>,
}

/// Resolve which LLM provider to use for chat / generate-cases / generate-code.
///
/// Order (when `config_id` is omitted):
/// 1. Project-specific default
/// 2. Any other project-specific config
/// 3. Global default (`project_id IS NULL`)
/// 4. Any other global config
/// 5. Built-in mock — **only** when no configs exist
///
/// `VULYK_LLM_MOCK=1` no longer overrides a configured provider (that hid real
/// OpenRouter keys behind a silent mock). It remains documented for CI as a
/// hint that mock is acceptable when nothing is configured.
pub(crate) async fn resolve_provider(
    state: &AppState,
    project_id: Uuid,
    config_id: Option<Uuid>,
) -> AppResult<ResolvedLlm> {
    let row = if let Some(id) = config_id {
        load_config_row(&state.pool, project_id, id).await?
    } else {
        let found = sqlx::query_as::<_, LlmConfigRow>(
            r#"SELECT id, project_id, provider, name, base_url, model,
                      api_key_ciphertext, api_key_nonce, extra, is_default, created_at, updated_at
               FROM llm_configs
               WHERE (project_id = $1 OR project_id IS NULL)
               ORDER BY
                 CASE
                   WHEN project_id = $1 AND is_default THEN 0
                   WHEN project_id = $1 THEN 1
                   WHEN project_id IS NULL AND is_default THEN 2
                   ELSE 3
                 END,
                 created_at ASC
               LIMIT 1"#,
        )
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await?;

        match found {
            Some(r) => r,
            None => {
                return Ok(ResolvedLlm {
                    provider: Box::new(crate::llm::providers::MockProvider),
                    config_id: None,
                });
            }
        }
    };

    let resolved_config_id = Some(row.id);
    let kind = ProviderKind::parse(&row.provider)?;
    let api_key = match (&row.api_key_ciphertext, &row.api_key_nonce) {
        (Some(ct), Some(nonce)) => Some(state.secrets.decrypt(ct, nonce)?),
        _ => None,
    };

    Ok(ResolvedLlm {
        provider: build_provider(&ProviderConfig {
            kind,
            base_url: row.base_url,
            model: row.model,
            api_key,
        })?,
        config_id: resolved_config_id,
    })
}

async fn parse_case_drafts(
    text: &str,
    project_id: Uuid,
    pool: &sqlx::PgPool,
) -> AppResult<Vec<GeneratedCaseDraft>> {
    let json_slice = extract_json_array(text).unwrap_or(text);
    let value: Value = serde_json::from_str(json_slice).unwrap_or_else(|_| {
        serde_json::json!([{
            "key_suffix": "GEN-1",
            "title": "Generated case",
            "description": text,
            "precondition": "",
            "priority": "medium",
            "steps": []
        }])
    });
    let arr = value
        .as_array()
        .cloned()
        .ok_or_else(|| AppError::BadRequest("LLM did not return a JSON array".into()))?;

    let project_key: String = sqlx::query_scalar("SELECT key FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(pool)
        .await?;

    let mut drafts = Vec::new();
    for (idx, item) in arr.into_iter().enumerate() {
        let suffix = item
            .get("key_suffix")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| format!("GEN-{}", idx + 1));
        let key = if suffix.contains('-') {
            suffix
        } else {
            format!("{project_key}-{suffix}")
        };
        let steps = item
            .get("steps")
            .and_then(|v| v.as_array())
            .map(|steps| {
                steps
                    .iter()
                    .map(|s| CreateStep {
                        action: s
                            .get("action")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .into(),
                        expected_result: s
                            .get("expected_result")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .into(),
                        data: s.get("data").and_then(|v| v.as_str()).unwrap_or("").into(),
                        shared_step_id: None,
                        called_case_id: None,
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        drafts.push(GeneratedCaseDraft {
            key,
            title: item
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled")
                .into(),
            description: item
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .into(),
            precondition: item
                .get("precondition")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .into(),
            priority: item
                .get("priority")
                .and_then(|v| v.as_str())
                .unwrap_or("medium")
                .into(),
            steps,
        });
    }
    Ok(drafts)
}

fn extract_json_array(text: &str) -> Option<&str> {
    let start = text.find('[')?;
    let end = text.rfind(']')?;
    if end > start {
        Some(&text[start..=end])
    } else {
        None
    }
}

async fn insert_case(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    body: CreateCase,
) -> AppResult<TestCaseDetail> {
    use crate::services::case_keys::allocate_case_key;

    let mut tx = pool.begin().await?;
    let (key, _) = allocate_case_key(&mut tx, project_id).await?;
    let automation_id = body
        .automation_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let case = sqlx::query_as::<_, TestCase>(
        r#"INSERT INTO test_cases
            (project_id, suite_id, key, title, description, precondition, priority, status,
             external_key, automation_id)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
           RETURNING id, project_id, suite_id, key, title, description, precondition,
                     priority, status, version, external_key, automation_id, sort_order, created_at, updated_at"#,
    )
    .bind(project_id)
    .bind(body.suite_id)
    .bind(&key)
    .bind(&body.title)
    .bind(&body.description)
    .bind(&body.precondition)
    .bind(&body.priority)
    .bind(&body.status)
    .bind(body.external_key.as_deref())
    .bind(automation_id)
    .fetch_one(&mut *tx)
    .await?;
    let steps = replace_steps(&mut tx, case.id, &body.steps).await?;
    tx.commit().await?;
    Ok(TestCaseDetail {
        case,
        steps,
        tags: vec![],
        custom_fields: vec![],
        generation: None,
    })
}
