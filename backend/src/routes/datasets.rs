use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::AppResult;
use crate::models::{
    BindCaseDataset, CaseDatasetBinding, CreateDataset, DatasetDetail, DatasetSummary,
    UpdateDataset,
};
use crate::routes::AppState;
use crate::services::cases::ensure_project;
use crate::services::datasets;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/datasets",
            get(list_datasets).post(create_dataset),
        )
        .route(
            "/api/v1/projects/{project_id}/datasets/{dataset_id}",
            get(get_dataset).put(update_dataset).delete(delete_dataset),
        )
        .route(
            "/api/v1/projects/{project_id}/cases/{case_id}/dataset",
            get(get_case_dataset)
                .put(bind_case_dataset)
                .delete(unbind_case_dataset),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/datasets",
    tag = "datasets",
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Datasets with usage counts", body = [DatasetSummary]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_datasets(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<DatasetSummary>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(datasets::list(&state.pool, project_id).await?))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/datasets",
    tag = "datasets",
    params(("project_id" = Uuid, Path)),
    request_body = CreateDataset,
    responses(
        (status = 200, description = "Created", body = DatasetDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found"),
        (status = 409, description = "Name already used in this project")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateDataset>,
) -> AppResult<Json<DatasetDetail>> {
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
        datasets::create(&state.pool, project_id, &body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/datasets/{dataset_id}",
    tag = "datasets",
    params(("project_id" = Uuid, Path), ("dataset_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Dataset with parameters and rows", body = DatasetDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, dataset_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<DatasetDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        datasets::get_detail(&state.pool, project_id, dataset_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/datasets/{dataset_id}",
    tag = "datasets",
    params(("project_id" = Uuid, Path), ("dataset_id" = Uuid, Path)),
    request_body = UpdateDataset,
    responses(
        (status = 200, description = "Updated", body = DatasetDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Name already used in this project")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, dataset_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateDataset>,
) -> AppResult<Json<DatasetDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    Ok(Json(
        datasets::update(&state.pool, project_id, dataset_id, &body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/datasets/{dataset_id}",
    tag = "datasets",
    params(("project_id" = Uuid, Path), ("dataset_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found"),
        (status = 409, description = "Dataset is still used by one or more cases or plan cases")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, dataset_id)): Path<(Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    datasets::delete(&state.pool, project_id, dataset_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/cases/{case_id}/dataset",
    tag = "datasets",
    params(("project_id" = Uuid, Path), ("case_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Case dataset binding", body = CaseDatasetBinding),
        (status = 400, description = "Case not in project"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_case_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, case_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<CaseDatasetBinding>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(
        datasets::get_case_binding(&state.pool, project_id, case_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/cases/{case_id}/dataset",
    tag = "datasets",
    params(("project_id" = Uuid, Path), ("case_id" = Uuid, Path)),
    request_body = BindCaseDataset,
    responses(
        (status = 200, description = "Bound", body = CaseDatasetBinding),
        (status = 400, description = "Case not in project"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Dataset not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn bind_case_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, case_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<BindCaseDataset>,
) -> AppResult<Json<CaseDatasetBinding>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    Ok(Json(
        datasets::bind_case(&state.pool, project_id, case_id, &body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/cases/{case_id}/dataset",
    tag = "datasets",
    params(("project_id" = Uuid, Path), ("case_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Unbound"),
        (status = 400, description = "Case not in project"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn unbind_case_dataset(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, case_id)): Path<(Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::CreateEditCases,
    )
    .await?;
    datasets::unbind_case(&state.pool, project_id, case_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
