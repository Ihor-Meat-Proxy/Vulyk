use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::models::{
    CaseRequirementLink, CreateRequirement, CreateRequirementFolder, DeleteRequirementFolderQuery,
    LinkCaseRequirement, Requirement, RequirementFolder, SetCustomFieldValue, UpdateRequirement,
    UpdateRequirementFolder,
};
use crate::routes::AppState;

const REQ_COLS: &str = "id, project_id, folder_id, external_key, external_id, title, description, \
     acceptance_criteria, source, url, metadata, created_at, updated_at";

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/requirements",
            get(list_requirements).post(create_requirement),
        )
        .route(
            "/api/v1/projects/{project_id}/requirements/{id}",
            get(get_requirement)
                .put(update_requirement)
                .delete(delete_requirement),
        )
        .route(
            "/api/v1/projects/{project_id}/requirements/{id}/custom-fields",
            axum::routing::post(set_requirement_custom_fields),
        )
        .route(
            "/api/v1/projects/{project_id}/requirements:link",
            axum::routing::post(link_case),
        )
        .route(
            "/api/v1/projects/{project_id}/requirements:unlink",
            axum::routing::post(unlink_case),
        )
        .route(
            "/api/v1/projects/{project_id}/cases/{case_id}/requirements",
            get(list_case_requirements),
        )
        .route(
            "/api/v1/projects/{project_id}/requirement-folders",
            get(list_requirement_folders).post(create_requirement_folder),
        )
        .route(
            "/api/v1/projects/{project_id}/requirement-folders/{folder_id}",
            get(get_requirement_folder)
                .put(update_requirement_folder)
                .delete(delete_requirement_folder),
        )
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/requirements",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("q" = Option<String>, Query, description = "Title search")
    ),
    responses(
        (status = 200, description = "List requirements", body = [Requirement]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_requirements(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ListQuery>,
) -> AppResult<Json<Vec<Requirement>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    let rows = if let Some(q) = query.q.filter(|s| !s.trim().is_empty()) {
        let pattern = format!("%{}%", q.trim());
        sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
            r#"SELECT {REQ_COLS}
               FROM requirements
               WHERE project_id = $1 AND title ILIKE $2
               ORDER BY title"#
        )))
        .bind(project_id)
        .bind(pattern)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
            r#"SELECT {REQ_COLS} FROM requirements WHERE project_id = $1 ORDER BY title"#
        )))
        .bind(project_id)
        .fetch_all(&state.pool)
        .await?
    };
    Ok(Json(rows))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/requirements",
    tag = "requirements",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body = CreateRequirement,
    responses(
        (status = 200, description = "Created", body = Requirement),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_requirement(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateRequirement>,
) -> AppResult<Json<Requirement>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    if body.title.trim().is_empty() {
        return Err(AppError::BadRequest("title is required".into()));
    }
    if let Some(folder_id) = body.folder_id {
        ensure_requirement_folder_in_project(&state.pool, project_id, folder_id).await?;
    }
    let metadata = if body.metadata.is_null() {
        serde_json::json!({})
    } else {
        body.metadata
    };
    let row = sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO requirements
           (project_id, folder_id, external_key, external_id, title, description,
            acceptance_criteria, source, url, metadata)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
           RETURNING {REQ_COLS}"#
    )))
    .bind(project_id)
    .bind(body.folder_id)
    .bind(&body.external_key)
    .bind(&body.external_id)
    .bind(body.title.trim())
    .bind(&body.description)
    .bind(&body.acceptance_criteria)
    .bind(&body.source)
    .bind(&body.url)
    .bind(metadata)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(row))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/requirements/{id}",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("id" = Uuid, Path, description = "Requirement id")
    ),
    responses(
        (status = 200, body = Requirement),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_requirement(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Requirement>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let mut row = sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {REQ_COLS} FROM requirements WHERE project_id = $1 AND id = $2"#
    )))
    .bind(project_id)
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("requirement".into()))?;
    row.custom_fields =
        crate::services::custom_fields::load_requirement_values(&state.pool, id).await?;
    Ok(Json(row))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/requirements/{id}/custom-fields",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path),
        ("id" = Uuid, Path)
    ),
    request_body = Vec<SetCustomFieldValue>,
    responses(
        (status = 200, body = Requirement),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Requirement not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn set_requirement_custom_fields(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Vec<SetCustomFieldValue>>,
) -> AppResult<Json<Requirement>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM requirements WHERE project_id = $1 AND id = $2)",
    )
    .bind(project_id)
    .bind(id)
    .fetch_one(&state.pool)
    .await?;
    if !exists {
        return Err(AppError::NotFound("requirement".into()));
    }
    let pairs: Vec<(Uuid, serde_json::Value)> =
        body.iter().map(|i| (i.field_id, i.value.clone())).collect();
    crate::services::custom_fields::set_requirement_values(&state.pool, project_id, id, &pairs)
        .await?;
    let mut row = sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {REQ_COLS} FROM requirements WHERE project_id = $1 AND id = $2"#
    )))
    .bind(project_id)
    .bind(id)
    .fetch_one(&state.pool)
    .await?;
    row.custom_fields =
        crate::services::custom_fields::load_requirement_values(&state.pool, id).await?;
    Ok(Json(row))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/requirements/{id}",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("id" = Uuid, Path, description = "Requirement id")
    ),
    request_body = UpdateRequirement,
    responses(
        (status = 200, body = Requirement),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_requirement(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateRequirement>,
) -> AppResult<Json<Requirement>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    let existing = sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {REQ_COLS} FROM requirements WHERE project_id = $1 AND id = $2"#
    )))
    .bind(project_id)
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("requirement".into()))?;

    let folder_id = if body.clear_folder {
        None
    } else {
        body.folder_id.or(existing.folder_id)
    };
    if let Some(fid) = folder_id {
        ensure_requirement_folder_in_project(&state.pool, project_id, fid).await?;
    }

    let row = sqlx::query_as::<_, Requirement>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE requirements SET
             title = $3,
             description = $4,
             acceptance_criteria = $5,
             folder_id = $6,
             external_key = $7,
             external_id = $8,
             url = $9,
             metadata = $10,
             updated_at = NOW()
           WHERE project_id = $1 AND id = $2
           RETURNING {REQ_COLS}"#
    )))
    .bind(project_id)
    .bind(id)
    .bind(body.title.unwrap_or(existing.title))
    .bind(body.description.unwrap_or(existing.description))
    .bind(
        body.acceptance_criteria
            .unwrap_or(existing.acceptance_criteria),
    )
    .bind(folder_id)
    .bind(body.external_key.or(existing.external_key))
    .bind(body.external_id.or(existing.external_id))
    .bind(body.url.unwrap_or(existing.url))
    .bind(body.metadata.unwrap_or(existing.metadata))
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(row))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/requirements/{id}",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("id" = Uuid, Path, description = "Requirement id")
    ),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_requirement(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    let result = sqlx::query("DELETE FROM requirements WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("requirement".into()));
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/requirements:link",
    tag = "requirements",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body = LinkCaseRequirement,
    responses(
        (status = 200, body = CaseRequirementLink),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn link_case(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<LinkCaseRequirement>,
) -> AppResult<Json<CaseRequirementLink>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    let case_ok: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM test_cases WHERE id = $1 AND project_id = $2")
            .bind(body.case_id)
            .bind(project_id)
            .fetch_optional(&state.pool)
            .await?;
    if case_ok.is_none() {
        return Err(AppError::NotFound("case".into()));
    }
    let req_ok: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM requirements WHERE id = $1 AND project_id = $2")
            .bind(body.requirement_id)
            .bind(project_id)
            .fetch_optional(&state.pool)
            .await?;
    if req_ok.is_none() {
        return Err(AppError::NotFound("requirement".into()));
    }

    let link = sqlx::query_as::<_, CaseRequirementLink>(
        r#"INSERT INTO case_requirements (case_id, requirement_id)
           VALUES ($1, $2)
           ON CONFLICT (case_id, requirement_id) DO UPDATE SET case_id = EXCLUDED.case_id
           RETURNING case_id, requirement_id, created_at"#,
    )
    .bind(body.case_id)
    .bind(body.requirement_id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(link))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/requirements:unlink",
    tag = "requirements",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body = LinkCaseRequirement,
    responses(
        (status = 204, description = "Unlinked"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn unlink_case(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<LinkCaseRequirement>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    sqlx::query(
        r#"DELETE FROM case_requirements cr
           USING test_cases c
           WHERE cr.case_id = c.id AND c.project_id = $1
             AND cr.case_id = $2 AND cr.requirement_id = $3"#,
    )
    .bind(project_id)
    .bind(body.case_id)
    .bind(body.requirement_id)
    .execute(&state.pool)
    .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/cases/{case_id}/requirements",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("case_id" = Uuid, Path, description = "Case id")
    ),
    responses(
        (status = 200, body = [Requirement]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_case_requirements(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, case_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Vec<Requirement>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let rows = sqlx::query_as::<_, Requirement>(
        r#"SELECT r.id, r.project_id, r.folder_id, r.external_key, r.external_id, r.title,
                  r.description, r.acceptance_criteria, r.source, r.url, r.metadata,
                  r.created_at, r.updated_at
           FROM requirements r
           JOIN case_requirements cr ON cr.requirement_id = r.id
           JOIN test_cases c ON c.id = cr.case_id
           WHERE r.project_id = $1 AND c.id = $2
           ORDER BY r.title"#,
    )
    .bind(project_id)
    .bind(case_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/requirement-folders",
    tag = "requirements",
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, description = "List requirement folders with recursive requirement_count", body = [RequirementFolder]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_requirement_folders(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<RequirementFolder>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    Ok(Json(
        list_requirement_folders_with_counts(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/requirement-folders",
    tag = "requirements",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body = CreateRequirementFolder,
    responses(
        (status = 200, body = RequirementFolder),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or parent folder not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_requirement_folder(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateRequirementFolder>,
) -> AppResult<Json<RequirementFolder>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    ensure_project(&state, project_id).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("name is required".into()));
    }
    if let Some(parent_id) = body.parent_id {
        ensure_requirement_folder_in_project(&state.pool, project_id, parent_id).await?;
    }
    let row = sqlx::query_as::<_, RequirementFolderRow>(
        r#"INSERT INTO requirement_folders (project_id, parent_id, name, sort_order)
           VALUES ($1, $2, $3, $4)
           RETURNING id, project_id, parent_id, name, sort_order, created_at, updated_at,
                     0::bigint AS requirement_count, 0::bigint AS direct_requirement_count"#,
    )
    .bind(project_id)
    .bind(body.parent_id)
    .bind(body.name.trim())
    .bind(body.sort_order)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(folder_from_row(row)))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/requirement-folders/{folder_id}",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("folder_id" = Uuid, Path, description = "Requirement folder id")
    ),
    responses(
        (status = 200, body = RequirementFolder),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_requirement_folder(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, folder_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<RequirementFolder>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let folder = get_requirement_folder_with_counts(&state.pool, project_id, folder_id)
        .await?
        .ok_or_else(|| AppError::NotFound("requirement folder".into()))?;
    Ok(Json(folder))
}

async fn would_create_req_folder_cycle(
    pool: &sqlx::PgPool,
    folder_id: Uuid,
    new_parent: Uuid,
) -> AppResult<bool> {
    if folder_id == new_parent {
        return Ok(true);
    }
    let is_descendant: bool = sqlx::query_scalar(
        r#"WITH RECURSIVE tree AS (
             SELECT id FROM requirement_folders WHERE id = $1
             UNION ALL
             SELECT f.id FROM requirement_folders f INNER JOIN tree t ON f.parent_id = t.id
           )
           SELECT EXISTS(SELECT 1 FROM tree WHERE id = $2)"#,
    )
    .bind(folder_id)
    .bind(new_parent)
    .fetch_one(pool)
    .await?;
    Ok(is_descendant)
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/requirement-folders/{folder_id}",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("folder_id" = Uuid, Path, description = "Requirement folder id")
    ),
    request_body = UpdateRequirementFolder,
    responses(
        (status = 200, description = "Updated requirement folder", body = RequirementFolder),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_requirement_folder(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, folder_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateRequirementFolder>,
) -> AppResult<Json<RequirementFolder>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;
    let existing = get_requirement_folder_with_counts(&state.pool, project_id, folder_id)
        .await?
        .ok_or_else(|| AppError::NotFound("requirement folder".into()))?;

    let name = body.name.unwrap_or(existing.name);
    if name.trim().is_empty() {
        return Err(AppError::BadRequest("name is required".into()));
    }
    let parent_id = if body.clear_parent {
        None
    } else {
        body.parent_id.or(existing.parent_id)
    };
    let sort_order = body.sort_order.unwrap_or(existing.sort_order);

    if let Some(pid) = parent_id {
        if would_create_req_folder_cycle(&state.pool, folder_id, pid).await? {
            return Err(AppError::BadRequest(
                "cannot move a folder under itself or a descendant".into(),
            ));
        }
        ensure_requirement_folder_in_project(&state.pool, project_id, pid).await?;
    }

    sqlx::query(
        r#"UPDATE requirement_folders
           SET name = $3, parent_id = $4, sort_order = $5, updated_at = NOW()
           WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(folder_id)
    .bind(name.trim())
    .bind(parent_id)
    .bind(sort_order)
    .execute(&state.pool)
    .await?;

    let folder = get_requirement_folder_with_counts(&state.pool, project_id, folder_id)
        .await?
        .ok_or_else(|| AppError::NotFound("requirement folder".into()))?;
    Ok(Json(folder))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/requirement-folders/{folder_id}",
    tag = "requirements",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("folder_id" = Uuid, Path, description = "Requirement folder id"),
        ("on_nonempty" = Option<String>, Query, description = "move_to_parent (default) or delete_requirements")
    ),
    responses(
        (status = 204, description = "Deleted"),
        (status = 400, description = "Invalid on_nonempty policy"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_requirement_folder(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, folder_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<DeleteRequirementFolderQuery>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManageRequirements,
    )
    .await?;

    let existing = get_requirement_folder_with_counts(&state.pool, project_id, folder_id)
        .await?
        .ok_or_else(|| AppError::NotFound("requirement folder".into()))?;

    let mut tx = state.pool.begin().await?;

    let descendant_ids: Vec<Uuid> = sqlx::query_scalar(
        r#"WITH RECURSIVE tree AS (
             SELECT id FROM requirement_folders WHERE id = $1
             UNION ALL
             SELECT f.id FROM requirement_folders f INNER JOIN tree t ON f.parent_id = t.id
           )
           SELECT id FROM tree"#,
    )
    .bind(folder_id)
    .fetch_all(&mut *tx)
    .await?;

    match query.on_nonempty.as_str() {
        "delete_requirements" => {
            sqlx::query("DELETE FROM requirements WHERE project_id = $1 AND folder_id = ANY($2)")
                .bind(project_id)
                .bind(&descendant_ids)
                .execute(&mut *tx)
                .await?;
        }
        "move_to_parent" | "" => {
            let parent = existing.parent_id;
            sqlx::query(
                r#"UPDATE requirements
                   SET folder_id = $3, updated_at = NOW()
                   WHERE project_id = $1 AND folder_id = $2"#,
            )
            .bind(project_id)
            .bind(folder_id)
            .bind(parent)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                r#"UPDATE requirement_folders
                   SET parent_id = $3, updated_at = NOW()
                   WHERE project_id = $1 AND parent_id = $2"#,
            )
            .bind(project_id)
            .bind(folder_id)
            .bind(parent)
            .execute(&mut *tx)
            .await?;
        }
        other => {
            return Err(AppError::BadRequest(format!(
                "on_nonempty must be move_to_parent or delete_requirements, got {other}"
            )));
        }
    }

    let result = sqlx::query("DELETE FROM requirement_folders WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(folder_id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("requirement folder".into()));
    }
    tx.commit().await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Debug, sqlx::FromRow)]
struct RequirementFolderRow {
    id: Uuid,
    project_id: Uuid,
    parent_id: Option<Uuid>,
    name: String,
    sort_order: i32,
    requirement_count: i64,
    direct_requirement_count: i64,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

fn folder_from_row(r: RequirementFolderRow) -> RequirementFolder {
    RequirementFolder {
        id: r.id,
        project_id: r.project_id,
        parent_id: r.parent_id,
        name: r.name,
        sort_order: r.sort_order,
        requirement_count: r.requirement_count,
        direct_requirement_count: r.direct_requirement_count,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn list_requirement_folders_with_counts(
    pool: &sqlx::PgPool,
    project_id: Uuid,
) -> AppResult<Vec<RequirementFolder>> {
    let rows = sqlx::query_as::<_, RequirementFolderRow>(
        r#"
        WITH RECURSIVE folder_desc AS (
            SELECT id AS root_id, id AS descendant_id
            FROM requirement_folders
            WHERE project_id = $1
            UNION ALL
            SELECT fd.root_id, f.id
            FROM requirement_folders f
            INNER JOIN folder_desc fd ON f.parent_id = fd.descendant_id
            WHERE f.project_id = $1
        ),
        direct AS (
            SELECT folder_id, COUNT(*)::bigint AS n
            FROM requirements
            WHERE project_id = $1 AND folder_id IS NOT NULL
            GROUP BY folder_id
        ),
        totals AS (
            SELECT fd.root_id, COALESCE(SUM(d.n), 0)::bigint AS total
            FROM folder_desc fd
            LEFT JOIN direct d ON d.folder_id = fd.descendant_id
            GROUP BY fd.root_id
        )
        SELECT
            f.id,
            f.project_id,
            f.parent_id,
            f.name,
            f.sort_order,
            f.created_at,
            f.updated_at,
            COALESCE(t.total, 0) AS requirement_count,
            COALESCE(d.n, 0) AS direct_requirement_count
        FROM requirement_folders f
        LEFT JOIN totals t ON t.root_id = f.id
        LEFT JOIN direct d ON d.folder_id = f.id
        WHERE f.project_id = $1
        ORDER BY f.sort_order, f.name
        "#,
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(folder_from_row).collect())
}

async fn get_requirement_folder_with_counts(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    folder_id: Uuid,
) -> AppResult<Option<RequirementFolder>> {
    let folders = list_requirement_folders_with_counts(pool, project_id).await?;
    Ok(folders.into_iter().find(|f| f.id == folder_id))
}

async fn ensure_requirement_folder_in_project(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    folder_id: Uuid,
) -> AppResult<()> {
    let ok: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(
               SELECT 1 FROM requirement_folders WHERE id = $1 AND project_id = $2
           )"#,
    )
    .bind(folder_id)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    if !ok {
        return Err(AppError::BadRequest("parent folder not found".into()));
    }
    Ok(())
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
