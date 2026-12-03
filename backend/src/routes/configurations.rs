//! Configuration groups / matrix library (#238).

use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::AppResult;
use crate::models::{
    ConfigurationDetail, ConfigurationGroupDetail, ConfigurationGroupSummary, CreateConfiguration,
    CreateConfigurationGroup, RunConfigurationView, UpdateConfiguration, UpdateConfigurationGroup,
};
use crate::routes::AppState;
use crate::services::cases::ensure_project;
use crate::services::configurations;
use crate::services::display_ids::resolve_run_id;
use crate::services::runs::load_run;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/configuration-groups",
            get(list_configuration_groups).post(create_configuration_group),
        )
        .route(
            "/api/v1/projects/{project_id}/configuration-groups/{group_id}",
            get(get_configuration_group)
                .put(update_configuration_group)
                .delete(delete_configuration_group),
        )
        .route(
            "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
            get(list_configurations).post(create_configuration),
        )
        .route(
            "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
            get(get_configuration)
                .put(update_configuration)
                .delete(delete_configuration),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/configurations",
            get(list_run_configurations),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/configuration-groups",
    tag = "configurations",
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Configuration groups", body = [ConfigurationGroupSummary]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_configuration_groups(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<ConfigurationGroupSummary>>> {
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
        configurations::list_groups(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/configuration-groups",
    tag = "configurations",
    params(("project_id" = Uuid, Path)),
    request_body = CreateConfigurationGroup,
    responses(
        (status = 200, description = "Created", body = ConfigurationGroupDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found"),
        (status = 409, description = "Name already used in this project")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_configuration_group(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateConfigurationGroup>,
) -> AppResult<Json<ConfigurationGroupDetail>> {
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
        configurations::create_group(&state.pool, project_id, &body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}",
    tag = "configurations",
    params(("project_id" = Uuid, Path), ("group_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Group with configurations", body = ConfigurationGroupDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_configuration_group(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<ConfigurationGroupDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        configurations::get_group_detail(&state.pool, project_id, group_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}",
    tag = "configurations",
    params(("project_id" = Uuid, Path), ("group_id" = Uuid, Path)),
    request_body = UpdateConfigurationGroup,
    responses(
        (status = 200, description = "Updated", body = ConfigurationGroupDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Name already used in this project")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_configuration_group(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateConfigurationGroup>,
) -> AppResult<Json<ConfigurationGroupDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    Ok(Json(
        configurations::update_group(&state.pool, project_id, group_id, &body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}",
    tag = "configurations",
    params(("project_id" = Uuid, Path), ("group_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Group configurations referenced by run matrix cells")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_configuration_group(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id)): Path<(Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    configurations::delete_group(&state.pool, project_id, group_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
    tag = "configurations",
    params(("project_id" = Uuid, Path), ("group_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Configurations in group", body = [ConfigurationDetail]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Group not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_configurations(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Vec<ConfigurationDetail>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        configurations::list_configurations(&state.pool, project_id, group_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
    tag = "configurations",
    params(("project_id" = Uuid, Path), ("group_id" = Uuid, Path)),
    request_body = CreateConfiguration,
    responses(
        (status = 200, description = "Created", body = ConfigurationDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Group not found"),
        (status = 409, description = "Name already used in this group")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_configuration(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<CreateConfiguration>,
) -> AppResult<Json<ConfigurationDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    Ok(Json(
        configurations::create_configuration(&state.pool, project_id, group_id, &body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
    tag = "configurations",
    params(
        ("project_id" = Uuid, Path),
        ("group_id" = Uuid, Path),
        ("configuration_id" = Uuid, Path)
    ),
    responses(
        (status = 200, description = "Configuration with variables", body = ConfigurationDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_configuration(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id, configuration_id)): Path<(Uuid, Uuid, Uuid)>,
) -> AppResult<Json<ConfigurationDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        configurations::get_configuration(&state.pool, project_id, group_id, configuration_id)
            .await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
    tag = "configurations",
    params(
        ("project_id" = Uuid, Path),
        ("group_id" = Uuid, Path),
        ("configuration_id" = Uuid, Path)
    ),
    request_body = UpdateConfiguration,
    responses(
        (status = 200, description = "Updated", body = ConfigurationDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Name already used in this group")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_configuration(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id, configuration_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(body): Json<UpdateConfiguration>,
) -> AppResult<Json<ConfigurationDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    Ok(Json(
        configurations::update_configuration(
            &state.pool,
            project_id,
            group_id,
            configuration_id,
            &body,
        )
        .await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
    tag = "configurations",
    params(
        ("project_id" = Uuid, Path),
        ("group_id" = Uuid, Path),
        ("configuration_id" = Uuid, Path)
    ),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Configuration referenced by run matrix cells")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_configuration(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, group_id, configuration_id)): Path<(Uuid, Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    configurations::delete_configuration(&state.pool, project_id, group_id, configuration_id)
        .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/configurations",
    tag = "configurations",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug")
    ),
    responses(
        (status = 200, description = "Run matrix cells for report filters", body = [RunConfigurationView]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_run_configurations(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
) -> AppResult<Json<Vec<RunConfigurationView>>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let _ = load_run(&state.pool, project_id, run_id).await?;
    Ok(Json(
        configurations::list_run_configurations(&state.pool, run_id).await?,
    ))
}
