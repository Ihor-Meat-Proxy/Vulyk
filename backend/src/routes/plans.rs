use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::models::{CreatePlan, PlanCaseBinding, TestPlan, TestPlanDetail, UpdatePlan};
use crate::routes::AppState;
use crate::services::cases::ensure_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/plans",
            get(list_plans).post(create_plan),
        )
        .route(
            "/api/v1/projects/{project_id}/plans/{plan_id}",
            get(get_plan).put(update_plan).delete(delete_plan),
        )
}

async fn load_plan_detail(pool: &sqlx::PgPool, plan: TestPlan) -> AppResult<TestPlanDetail> {
    let cases: Vec<PlanCaseBinding> = sqlx::query_as::<_, PlanCaseBinding>(
        r#"SELECT case_id, dataset_id FROM test_plan_cases
           WHERE plan_id = $1 ORDER BY sort_order, case_id"#,
    )
    .bind(plan.id)
    .fetch_all(pool)
    .await?;
    let case_ids: Vec<Uuid> = cases.iter().map(|c| c.case_id).collect();
    let case_count = case_ids.len() as i64;
    Ok(TestPlanDetail {
        plan,
        case_ids,
        cases,
        case_count,
    })
}

async fn replace_plan_cases(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    project_id: Uuid,
    plan_id: Uuid,
    bindings: &[PlanCaseBinding],
) -> AppResult<()> {
    sqlx::query("DELETE FROM test_plan_cases WHERE plan_id = $1")
        .bind(plan_id)
        .execute(&mut **tx)
        .await?;
    for (idx, binding) in bindings.iter().enumerate() {
        let case_ok: bool = sqlx::query_scalar(
            r#"SELECT EXISTS(
                   SELECT 1 FROM test_cases WHERE id = $1 AND project_id = $2
               )"#,
        )
        .bind(binding.case_id)
        .bind(project_id)
        .fetch_one(&mut **tx)
        .await?;
        if !case_ok {
            return Err(AppError::BadRequest(
                "case_id does not belong to this project".into(),
            ));
        }
        if let Some(dataset_id) = binding.dataset_id {
            let ok: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM datasets WHERE id = $1 AND project_id = $2)",
            )
            .bind(dataset_id)
            .bind(project_id)
            .fetch_one(&mut **tx)
            .await?;
            if !ok {
                return Err(AppError::BadRequest(
                    "dataset_id does not belong to this project".into(),
                ));
            }
        }
        sqlx::query(
            r#"INSERT INTO test_plan_cases (plan_id, case_id, sort_order, dataset_id)
               VALUES ($1, $2, $3, $4)"#,
        )
        .bind(plan_id)
        .bind(binding.case_id)
        .bind(idx as i32)
        .bind(binding.dataset_id)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

fn plan_bindings_from_ids(case_ids: &[Uuid]) -> Vec<PlanCaseBinding> {
    case_ids
        .iter()
        .map(|case_id| PlanCaseBinding {
            case_id: *case_id,
            dataset_id: None,
        })
        .collect()
}

fn resolve_plan_bindings(cases: &[PlanCaseBinding], case_ids: &[Uuid]) -> Vec<PlanCaseBinding> {
    if !cases.is_empty() {
        cases.to_vec()
    } else {
        plan_bindings_from_ids(case_ids)
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/plans",
    tag = "plans",
    params(("project_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Plans", body = [TestPlan]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_plans(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<Vec<TestPlan>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let plans = sqlx::query_as::<_, TestPlan>(
        r#"SELECT id, project_id, name, description, created_at, updated_at, milestone_id
           FROM test_plans WHERE project_id = $1 ORDER BY updated_at DESC"#,
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(plans))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/plans",
    tag = "plans",
    params(("project_id" = Uuid, Path)),
    request_body = CreatePlan,
    responses(
        (status = 200, description = "Created", body = TestPlanDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_plan(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreatePlan>,
) -> AppResult<Json<TestPlanDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManagePlans,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }
    crate::services::milestones::ensure_milestone_in_project(
        &state.pool,
        project_id,
        body.milestone_id,
    )
    .await?;
    let mut tx = state.pool.begin().await?;
    let plan = sqlx::query_as::<_, TestPlan>(
        r#"INSERT INTO test_plans (project_id, name, description, milestone_id)
           VALUES ($1, $2, $3, $4)
           RETURNING id, project_id, name, description, created_at, updated_at, milestone_id"#,
    )
    .bind(project_id)
    .bind(body.name.trim())
    .bind(&body.description)
    .bind(body.milestone_id)
    .fetch_one(&mut *tx)
    .await?;
    let bindings = resolve_plan_bindings(&body.cases, &body.case_ids);
    replace_plan_cases(&mut tx, project_id, plan.id, &bindings).await?;
    tx.commit().await?;
    Ok(Json(load_plan_detail(&state.pool, plan).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/plans/{plan_id}",
    tag = "plans",
    params(("project_id" = Uuid, Path), ("plan_id" = Uuid, Path)),
    responses(
        (status = 200, description = "Plan", body = TestPlanDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_plan(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, plan_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TestPlanDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let plan = sqlx::query_as::<_, TestPlan>(
        r#"SELECT id, project_id, name, description, created_at, updated_at, milestone_id
           FROM test_plans WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(plan_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("plan".into()))?;
    Ok(Json(load_plan_detail(&state.pool, plan).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/plans/{plan_id}",
    tag = "plans",
    params(("project_id" = Uuid, Path), ("plan_id" = Uuid, Path)),
    request_body = UpdatePlan,
    responses(
        (status = 200, description = "Updated", body = TestPlanDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_plan(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, plan_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdatePlan>,
) -> AppResult<Json<TestPlanDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManagePlans,
    )
    .await?;
    let existing = sqlx::query_as::<_, TestPlan>(
        r#"SELECT id, project_id, name, description, created_at, updated_at, milestone_id
           FROM test_plans WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(plan_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("plan".into()))?;

    let milestone_id = match &body.milestone_id {
        Some(v) => *v,
        None => existing.milestone_id,
    };
    crate::services::milestones::ensure_milestone_in_project(&state.pool, project_id, milestone_id)
        .await?;

    let mut tx = state.pool.begin().await?;
    let plan = sqlx::query_as::<_, TestPlan>(
        r#"UPDATE test_plans
           SET name = $3, description = $4, milestone_id = $5, updated_at = NOW()
           WHERE project_id = $1 AND id = $2
           RETURNING id, project_id, name, description, created_at, updated_at, milestone_id"#,
    )
    .bind(project_id)
    .bind(plan_id)
    .bind(body.name.unwrap_or(existing.name))
    .bind(body.description.unwrap_or(existing.description))
    .bind(milestone_id)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(ref cases) = body.cases {
        replace_plan_cases(&mut tx, project_id, plan.id, cases).await?;
    } else if let Some(ref case_ids) = body.case_ids {
        let bindings = plan_bindings_from_ids(case_ids);
        replace_plan_cases(&mut tx, project_id, plan.id, &bindings).await?;
    }
    tx.commit().await?;
    Ok(Json(load_plan_detail(&state.pool, plan).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/plans/{plan_id}",
    tag = "plans",
    params(("project_id" = Uuid, Path), ("plan_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_plan(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, plan_id)): Path<(Uuid, Uuid)>,
) -> AppResult<axum::http::StatusCode> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ManagePlans,
    )
    .await?;
    let res = sqlx::query("DELETE FROM test_plans WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(plan_id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("plan".into()));
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}
