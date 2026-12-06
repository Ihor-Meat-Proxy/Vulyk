//! W8: run summaries, trends, requirement coverage, flaky detection, export.
//! Run drill-down: detailed header, filtered case results, groups, coverage detail.

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::models::{
    CategoriesQuery, CategoriesReport, ClassifyBySignatureRequest, ClassifyBySignatureResponse,
    ClustersQuery, ClustersReport, ExportQuery, FailureCategoryRulesReport, FlakyQuery,
    FlakyReport, PassFailTrends, ProjectDashboard, PutFailureCategoryRules,
    RequirementCoverageDetail, RequirementCoverageReport, RunCaseResultExpand, RunCaseResultsPage,
    RunGroupsQuery, RunReportDetail, RunResultGroups, RunResultsQuery, RunSummaryReport,
    RunTimelineQuery, RunTimelineReport, TrendsQuery,
};
use crate::routes::AppState;
use crate::services::cases::ensure_project;
use crate::services::display_ids::resolve_run_id;
use crate::services::{failure_categories, reports, run_reports};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/reports/dashboard",
            get(project_dashboard),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}/summary",
            get(run_summary),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}",
            get(run_report_detail),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}/results",
            get(run_case_results),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id}",
            get(run_case_expand),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}/groups",
            get(run_groups),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}/timeline",
            get(run_timeline),
        )
        .route("/api/v1/projects/{project_id}/reports/trends", get(trends))
        .route(
            "/api/v1/projects/{project_id}/reports/coverage",
            get(coverage),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/coverage/detail",
            get(coverage_detail),
        )
        .route("/api/v1/projects/{project_id}/reports/flaky", get(flaky))
        .route(
            "/api/v1/projects/{project_id}/reports/categories",
            get(categories),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/clusters",
            get(clusters),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/category-rules",
            get(get_category_rules).put(put_category_rules),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/runs/{run_id}/classify-by-signature",
            post(classify_by_signature),
        )
        .route(
            "/api/v1/projects/{project_id}/reports/export",
            get(export_report),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/dashboard",
    tag = "reports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, description = "Per-project dashboard", body = ProjectDashboard),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn project_dashboard(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<ProjectDashboard>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        reports::project_dashboard(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}/summary",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
    ),
    responses(
        (status = 200, description = "Run summary", body = RunSummaryReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_summary(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
) -> AppResult<Json<RunSummaryReport>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        reports::run_summary(&state.pool, project_id, run_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
    ),
    responses(
        (status = 200, description = "Run report detail", body = RunReportDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_report_detail(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
) -> AppResult<Json<RunReportDetail>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        run_reports::run_report_detail(&state.pool, project_id, run_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}/results",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
        RunResultsQuery,
    ),
    responses(
        (status = 200, description = "Paginated run case results", body = RunCaseResultsPage),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_case_results(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Query(q): Query<RunResultsQuery>,
) -> AppResult<Json<RunCaseResultsPage>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        run_reports::list_run_case_results(&state.pool, project_id, run_id, &q).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id}",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
        ("case_id" = Uuid, Path, description = "Case id"),
    ),
    responses(
        (status = 200, description = "Expanded steps and comment history", body = RunCaseResultExpand),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project, run, or case not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_case_expand(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param, case_id)): Path<(Uuid, String, Uuid)>,
) -> AppResult<Json<RunCaseResultExpand>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        run_reports::expand_run_case_result(&state.pool, project_id, run_id, case_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}/groups",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
        RunGroupsQuery,
    ),
    responses(
        (status = 200, description = "Grouped run results", body = RunResultGroups),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_groups(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Query(q): Query<RunGroupsQuery>,
) -> AppResult<Json<RunResultGroups>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        run_reports::run_result_groups(&state.pool, project_id, run_id, &q).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}/timeline",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
        RunTimelineQuery,
    ),
    responses(
        (status = 200, description = "Run timeline attempt bars", body = RunTimelineReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn run_timeline(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Query(q): Query<RunTimelineQuery>,
) -> AppResult<Json<RunTimelineReport>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        run_reports::run_timeline(&state.pool, project_id, run_id, &q).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/trends",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("granularity" = Option<String>, Query, description = "run or day"),
        ("limit" = Option<i64>, Query, description = "Max points"),
    ),
    responses(
        (status = 200, description = "Pass/fail trends", body = PassFailTrends),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn trends(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<TrendsQuery>,
) -> AppResult<Json<PassFailTrends>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let granularity = q.granularity.as_deref().unwrap_or("run");
    let limit = q.limit.unwrap_or(20);
    Ok(Json(
        reports::pass_fail_trends(&state.pool, project_id, granularity, limit).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/coverage",
    tag = "reports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, description = "Requirement coverage", body = RequirementCoverageReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn coverage(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<RequirementCoverageReport>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        reports::requirement_coverage(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/coverage/detail",
    tag = "reports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, description = "Coverage drill-down with linked cases", body = RequirementCoverageDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn coverage_detail(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<RequirementCoverageDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        run_reports::requirement_coverage_detail(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/flaky",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("lookback_runs" = Option<i64>, Query, description = "Recent runs to inspect (default 20, clamp 2–100)"),
        ("limit" = Option<i64>, Query, description = "Max flaky cases (default 20, clamp 1–200)"),
    ),
    responses(
        (status = 200, description = "Flaky cases (retry-aware; see docs/dev/flaky-scoring.md)", body = FlakyReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn flaky(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<FlakyQuery>,
) -> AppResult<Json<FlakyReport>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        reports::flaky_cases(
            &state.pool,
            project_id,
            q.lookback_runs.unwrap_or(20),
            q.limit.unwrap_or(50),
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/categories",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Option<Uuid>, Query, description = "Limit to one run"),
        ("lookback_runs" = Option<i64>, Query, description = "Recent runs when run_id omitted (default 20, clamp 1–100)"),
    ),
    responses(
        (status = 200, description = "Failure category tree", body = CategoriesReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn categories(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<CategoriesQuery>,
) -> AppResult<Json<CategoriesReport>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        failure_categories::categories_report(&state.pool, project_id, q.run_id, q.lookback_runs)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/clusters",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Option<Uuid>, Query, description = "Limit to one run"),
        ("lookback_runs" = Option<i64>, Query, description = "Recent runs when run_id omitted (default 20, clamp 1–100)"),
        ("limit" = Option<i64>, Query, description = "Max clusters (default 50, clamp 1–200)"),
    ),
    responses(
        (status = 200, description = "Failure clusters by normalised signature", body = ClustersReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn clusters(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<ClustersQuery>,
) -> AppResult<Json<ClustersReport>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        failure_categories::clusters_report(
            &state.pool,
            project_id,
            q.run_id,
            q.lookback_runs,
            q.limit,
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/category-rules",
    tag = "reports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    responses(
        (status = 200, description = "Effective category rules (built-in or project)", body = FailureCategoryRulesReport),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_category_rules(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
) -> AppResult<Json<FailureCategoryRulesReport>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    Ok(Json(
        failure_categories::get_category_rules(&state.pool, project_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/reports/category-rules",
    tag = "reports",
    params(("project_id" = Uuid, Path, description = "Project id")),
    request_body = PutFailureCategoryRules,
    responses(
        (status = 200, description = "Updated category rules", body = FailureCategoryRulesReport),
        (status = 400, description = "Invalid rules"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn put_category_rules(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<PutFailureCategoryRules>,
) -> AppResult<Json<FailureCategoryRulesReport>> {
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
        failure_categories::put_category_rules(&state.pool, project_id, body.rules).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/reports/runs/{run_id}/classify-by-signature",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("run_id" = Uuid, Path, description = "Run id"),
    ),
    request_body = ClassifyBySignatureRequest,
    responses(
        (status = 200, description = "Category overrides applied for matching signatures", body = ClassifyBySignatureResponse),
        (status = 400, description = "Invalid signature or category"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project or run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn classify_by_signature(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Json(body): Json<ClassifyBySignatureRequest>,
) -> AppResult<Json<ClassifyBySignatureResponse>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let set_by = auth.as_ref().map(|u| u.id());
    Ok(Json(
        failure_categories::classify_by_signature(
            &state.pool,
            project_id,
            run_id,
            &body.signature,
            &body.category,
            set_by,
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/reports/export",
    tag = "reports",
    params(
        ("project_id" = Uuid, Path, description = "Project id"),
        ("format" = Option<String>, Query, description = "csv, pdf, or ctrf"),
        ("report" = Option<String>, Query, description = "dashboard|coverage|trends|flaky|run|run_results (ctrf requires report=run)"),
        ("run_id" = Option<Uuid>, Query, description = "Required when report=run or run_results, or format=ctrf"),
    ),
    responses(
        (status = 200, description = "Exported report file"),
        (status = 400, description = "Bad request"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn export_report(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<ExportQuery>,
) -> AppResult<impl IntoResponse> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExportReports,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    let format = q.format.as_deref().unwrap_or("csv").to_ascii_lowercase();
    let report = q
        .report
        .as_deref()
        .unwrap_or("dashboard")
        .to_ascii_lowercase();

    let (filename, content_type, body) = match (format.as_str(), report.as_str()) {
        ("csv", "dashboard") => {
            let dash = reports::project_dashboard(&state.pool, project_id).await?;
            (
                "vulyk-dashboard.csv",
                "text/csv; charset=utf-8",
                reports::dashboard_to_csv(&dash).into_bytes(),
            )
        }
        ("csv", "coverage") => {
            let cov = reports::requirement_coverage(&state.pool, project_id).await?;
            (
                "vulyk-coverage.csv",
                "text/csv; charset=utf-8",
                reports::coverage_to_csv(&cov).into_bytes(),
            )
        }
        ("csv", "trends") => {
            let trends = reports::pass_fail_trends(&state.pool, project_id, "run", 50).await?;
            (
                "vulyk-trends.csv",
                "text/csv; charset=utf-8",
                reports::trends_to_csv(&trends).into_bytes(),
            )
        }
        ("csv", "flaky") => {
            let flaky = reports::flaky_cases(&state.pool, project_id, 20, 100).await?;
            (
                "vulyk-flaky.csv",
                "text/csv; charset=utf-8",
                reports::flaky_to_csv(&flaky).into_bytes(),
            )
        }
        ("csv", "run") => {
            let run_id = q
                .run_id
                .ok_or_else(|| crate::error::AppError::BadRequest("run_id required".into()))?;
            let summary = reports::run_summary(&state.pool, project_id, run_id).await?;
            (
                "vulyk-run-summary.csv",
                "text/csv; charset=utf-8",
                reports::run_summary_to_csv(&summary).into_bytes(),
            )
        }
        ("csv", "run_results") => {
            let run_id = q
                .run_id
                .ok_or_else(|| crate::error::AppError::BadRequest("run_id required".into()))?;
            // Cap export rows with PageQuery max (review #15); clients can filter/paginate.
            let results_q = RunResultsQuery {
                status: q.status.clone(),
                folder: q.folder.clone(),
                suite_id: q.suite_id,
                priority: q.priority.clone(),
                assignee: q.assignee.clone(),
                q: q.q.clone(),
                sort: q.sort.clone(),
                limit: Some(crate::models::PAGE_MAX_LIMIT),
                offset: Some(0),
            };
            let page = run_reports::list_run_case_results_for_export(
                &state.pool,
                project_id,
                run_id,
                &results_q,
            )
            .await?;
            (
                "vulyk-run-results.csv",
                "text/csv; charset=utf-8",
                run_reports::run_results_to_csv(&page.items).into_bytes(),
            )
        }
        ("pdf", "run_results") => {
            let run_id = q
                .run_id
                .ok_or_else(|| crate::error::AppError::BadRequest("run_id required".into()))?;
            let detail = run_reports::run_report_detail(&state.pool, project_id, run_id).await?;
            let results_q = RunResultsQuery {
                status: q.status.clone(),
                folder: q.folder.clone(),
                suite_id: q.suite_id,
                priority: q.priority.clone(),
                assignee: q.assignee.clone(),
                q: q.q.clone(),
                sort: q.sort.clone(),
                limit: Some(crate::models::PAGE_MAX_LIMIT),
                offset: Some(0),
            };
            let page = run_reports::list_run_case_results_for_export(
                &state.pool,
                project_id,
                run_id,
                &results_q,
            )
            .await?;
            let lines = run_reports::run_results_pdf_lines(&detail, &page.items);
            (
                "vulyk-run-results.pdf",
                "application/pdf",
                reports::text_report_to_pdf(&format!("Run report — {}", detail.name), &lines),
            )
        }
        ("pdf", _) => {
            let dash = reports::project_dashboard(&state.pool, project_id).await?;
            let lines = reports::dashboard_pdf_lines(&dash);
            (
                "vulyk-report.pdf",
                "application/pdf",
                reports::text_report_to_pdf("Vulyk project report", &lines),
            )
        }
        ("ctrf", "run") => {
            let run_id = q.run_id.ok_or_else(|| {
                crate::error::AppError::BadRequest("run_id required for CTRF export".into())
            })?;
            let doc =
                crate::services::ctrf_export::export_run_ctrf(&state.pool, project_id, run_id)
                    .await?;
            let body = serde_json::to_vec_pretty(&doc)
                .map_err(|e| crate::error::AppError::Internal(format!("ctrf export json: {e}")))?;
            (
                "vulyk-run.ctrf.json",
                "application/json; charset=utf-8",
                body,
            )
        }
        ("ctrf", _) => {
            return Err(crate::error::AppError::BadRequest(
                "CTRF export requires report=run".into(),
            ));
        }
        _ => {
            return Err(crate::error::AppError::BadRequest(format!(
                "unsupported export format={format} report={report}"
            )));
        }
    };

    attachment_download(filename, content_type, body)
}

/// Build download headers without panicking on malformed values.
fn attachment_download(
    filename: &str,
    content_type: &str,
    body: Vec<u8>,
) -> AppResult<(StatusCode, HeaderMap, Vec<u8>)> {
    let safe_name = sanitize_attachment_filename(filename);
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(content_type)
            .map_err(|e| AppError::Internal(format!("content-type: {e}")))?,
    );
    let disposition = format!("attachment; filename=\"{safe_name}\"");
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .map_err(|e| AppError::Internal(format!("content-disposition: {e}")))?,
    );
    Ok((StatusCode::OK, headers, body))
}

/// Strip characters that break `Content-Disposition` / `HeaderValue`.
fn sanitize_attachment_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '"' | '\\' | '\r' | '\n' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    if cleaned.is_empty() {
        "download.bin".into()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_attachment_filename;

    #[test]
    fn sanitize_strips_quotes_and_controls() {
        assert_eq!(
            sanitize_attachment_filename("report\"evil\n.pdf"),
            "report_evil_.pdf"
        );
        assert_eq!(sanitize_attachment_filename(""), "download.bin");
    }
}
