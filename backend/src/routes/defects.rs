use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::AppResult;
use crate::models::{
    CreateDefectRequest, DefectView, LinkDefectRequest, ListDefectsQuery, UpdateDefectRequest,
};
use crate::routes::AppState;
use crate::services::cases::ensure_project;
use crate::services::defects;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/defects",
            get(list_defects).post(create_defect),
        )
        .route(
            "/api/v1/projects/{project_id}/defects:link",
            axum::routing::post(link_defect),
        )
        .route(
            "/api/v1/projects/{project_id}/defects/{defect_id}",
            get(get_defect).put(update_defect),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/defects",
    tag = "defects",
    params(
        ("project_id" = Uuid, Path),
        ("status" = Option<String>, Query),
        ("case_id" = Option<Uuid>, Query),
        ("result_id" = Option<Uuid>, Query),
        ("integration_id" = Option<Uuid>, Query),
        ("q" = Option<String>, Query),
        ("limit" = Option<i64>, Query),
        ("offset" = Option<i64>, Query),
    ),
    responses(
        (status = 200, description = "Defects", body = [DefectView]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_defects(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ListDefectsQuery>,
) -> AppResult<Json<Vec<DefectView>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        defects::list_defects(&state.pool, project_id, &query).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/defects",
    tag = "defects",
    params(("project_id" = Uuid, Path)),
    request_body = CreateDefectRequest,
    responses(
        (status = 200, description = "Created", body = DefectView),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or integration not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_defect(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateDefectRequest>,
) -> AppResult<Json<DefectView>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::UpdateProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        defects::create_defect(&state, project_id, &body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/defects:link",
    tag = "defects",
    params(("project_id" = Uuid, Path)),
    request_body = LinkDefectRequest,
    responses(
        (status = 200, description = "Linked", body = DefectView),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or integration not found"),
        (status = 409, description = "External key already exists")
    ),
    security(("bearer_auth" = []))
)]
pub async fn link_defect(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<LinkDefectRequest>,
) -> AppResult<Json<DefectView>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::UpdateProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        defects::link_defect(&state.pool, project_id, &body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/defects/{defect_id}",
    tag = "defects",
    params(("project_id" = Uuid, Path), ("defect_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Defect", body = DefectView),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_defect(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, defect_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<DefectView>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        defects::get_defect(&state.pool, project_id, defect_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/defects/{defect_id}",
    tag = "defects",
    params(("project_id" = Uuid, Path), ("defect_id" = Uuid, Path)),
    request_body = UpdateDefectRequest,
    responses(
        (status = 200, description = "Updated", body = DefectView),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_defect(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, defect_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateDefectRequest>,
) -> AppResult<Json<DefectView>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::UpdateProject,
    )
    .await?;
    Ok(Json(
        defects::update_defect(&state.pool, project_id, defect_id, &body).await?,
    ))
}
