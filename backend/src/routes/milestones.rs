use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::AppResult;
use crate::models::{CreateMilestone, Milestone, MilestoneReport, UpdateMilestone};
use crate::routes::AppState;
use crate::services::cases::ensure_project;
use crate::services::milestones;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/milestones",
            get(list_milestones).post(create_milestone),
        )
        .route(
            "/api/v1/projects/{project_id}/milestones/{milestone_id}",
            get(get_milestone)
                .put(update_milestone)
                .delete(delete_milestone),
        )
        .route(
            "/api/v1/projects/{project_id}/milestones/{milestone_id}/report",
            get(get_milestone_report),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/milestones",
    tag = "milestones",
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Milestones", body = [Milestone]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_milestones(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<Milestone>>> {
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
        milestones::list_milestones(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/milestones",
    tag = "milestones",
    params(("project_id" = Uuid, Path)),
    request_body = CreateMilestone,
    responses(
        (status = 200, description = "Created", body = Milestone),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found"),
        (status = 409, description = "Name conflict")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_milestone(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateMilestone>,
) -> AppResult<Json<Milestone>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        milestones::create_milestone(&state.pool, project_id, &body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/milestones/{milestone_id}",
    tag = "milestones",
    params(("project_id" = Uuid, Path), ("milestone_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Milestone", body = Milestone),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_milestone(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, milestone_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Milestone>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        milestones::get_milestone(&state.pool, project_id, milestone_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/milestones/{milestone_id}",
    tag = "milestones",
    params(("project_id" = Uuid, Path), ("milestone_id" = Uuid, Path)),
    request_body = UpdateMilestone,
    responses(
        (status = 200, description = "Updated", body = Milestone),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Name conflict")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_milestone(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, milestone_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateMilestone>,
) -> AppResult<Json<Milestone>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    Ok(Json(
        milestones::update_milestone(&state.pool, project_id, milestone_id, &body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/milestones/{milestone_id}",
    tag = "milestones",
    params(("project_id" = Uuid, Path), ("milestone_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_milestone(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, milestone_id)): Path<(Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    milestones::delete_milestone(&state.pool, project_id, milestone_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/milestones/{milestone_id}/report",
    tag = "milestones",
    params(("project_id" = Uuid, Path), ("milestone_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Milestone report", body = MilestoneReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_milestone_report(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, milestone_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<MilestoneReport>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        milestones::milestone_report(&state.pool, project_id, milestone_id).await?,
    ))
}
