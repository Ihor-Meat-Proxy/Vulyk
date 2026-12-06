//! Plans/runs/results surface for UI (W3), MCP (W10), and CI ingest (W4).
//! Format ingest (JUnit / Vulyk JSON) lives in `routes::ingest`.
//! Result rows are append-only history; see `services::results`.

use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::auth::{require_permission, OptionalAuthUser, Permission};
use crate::error::{AppError, AppResult};
use crate::models::{
    normalize_result_status, AbandonRunRequest, BulkIngestResults, CreateResult, CreateRun, Page,
    PageQuery, ResultStep, RunItem, RunItemExecution, RunItemView, TestResult, TestResultDetail,
    TestResultHistoryItem, TestRun, TestRunDetail, UpdateRun, UpdateRunItem, UNTESTED,
};
use crate::routes::AppState;
use crate::services::cases::ensure_project;
use crate::services::display_ids::{allocate_run_ids, normalize_run_source, resolve_run_id};
use crate::services::milestones::{
    ensure_milestone_compatible, ensure_milestone_in_project, resolve_effective_milestone,
};
use crate::services::results::{list_run_item_history, list_run_results_history, RESULT_COLS};
use crate::services::runs::{
    all_project_case_ids, collect_case_ids_for_run, load_run, load_run_items, load_run_items_page,
    run_progress,
};

async fn run_detail(pool: &sqlx::PgPool, run: TestRun) -> AppResult<TestRunDetail> {
    let progress = run_progress(pool, run.id).await?;
    let items = load_run_items(pool, run.id).await?;
    let (effective_milestone, milestone_conflict) = resolve_effective_milestone(pool, &run).await?;
    Ok(TestRunDetail {
        run,
        progress,
        items,
        effective_milestone,
        milestone_conflict,
    })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/projects/{project_id}/runs",
            get(list_runs).post(create_run),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}",
            get(get_run).put(update_run).delete(delete_run),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/trigger",
            post(trigger_run),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/abandon",
            post(abandon_run),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/items",
            get(list_run_items),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
            get(get_run_item).put(update_run_item),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results",
            get(list_run_item_results),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/results",
            get(list_results).post(ingest_results),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/results/history",
            get(list_run_results_history_endpoint),
        )
        .route(
            "/api/v1/projects/{project_id}/runs/{run_id}/results/execute",
            post(create_result),
        )
        .route(
            "/api/v1/runs/{id}",
            get(get_run_by_id)
                .put(update_run_by_id)
                .delete(delete_run_by_id),
        )
        .route("/api/v1/runs/{id}/results", get(list_results_by_id))
}

use crate::models::TEST_RUN_COLS as RUN_COLS;

#[derive(Debug, Deserialize)]
pub struct ListRunsQuery {
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("status" = Option<String>, Query),
        ("limit" = Option<i64>, Query),
        ("offset" = Option<i64>, Query)
    ),
    responses(
        (status = 200, description = "Runs", body = Page<TestRun>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_runs(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ListRunsQuery>,
) -> AppResult<Json<Page<TestRun>>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    // Lazy cancel on a coarse timer (worker is primary); avoid per-list DB sweep (#426).
    let _ = crate::jobs::maybe_expire_stale_runs(&state.pool).await;
    let page = PageQuery {
        limit: query.limit,
        offset: query.offset,
    };
    let limit = page.limit();
    let offset = page.offset();

    let total: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM test_runs
           WHERE project_id = $1 AND ($2::text IS NULL OR status = $2)"#,
    )
    .bind(project_id)
    .bind(query.status.as_deref())
    .fetch_one(&state.pool)
    .await?;

    let runs = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {RUN_COLS}
           FROM test_runs
           WHERE project_id = $1 AND ($2::text IS NULL OR status = $2)
           ORDER BY created_at DESC
           LIMIT $3 OFFSET $4"#
    )))
    .bind(project_id)
    .bind(query.status.as_deref())
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(Page::new(runs, total, limit, offset)))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/runs",
    tag = "runs",
    params(("project_id" = Uuid, Path)),
    request_body = CreateRun,
    responses(
        (status = 200, description = "Created run", body = TestRunDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Project not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_run(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(project_id): Path<Uuid>,
    Json(body): Json<CreateRun>,
) -> AppResult<Json<TestRunDetail>> {
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    ensure_project(&state.pool, project_id).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }

    let has_selectors = body.plan_id.is_some()
        || !body.suite_ids.is_empty()
        || !body.case_ids.is_empty()
        || !body.case_statuses.is_empty()
        || !body.tag_names.is_empty();

    let mut case_ids = if has_selectors {
        collect_case_ids_for_run(
            &state.pool,
            project_id,
            body.plan_id,
            &body.suite_ids,
            &body.case_ids,
            &body.case_statuses,
            &body.tag_names,
        )
        .await?
    } else {
        Vec::new()
    };

    if body.include_all_cases && case_ids.is_empty() {
        case_ids = all_project_case_ids(&state.pool, project_id).await?;
    }

    if has_selectors && case_ids.is_empty() {
        return Err(AppError::BadRequest(
            "no cases matched the selection filters".into(),
        ));
    }

    let status = if body.start && !case_ids.is_empty() {
        "in_progress".to_string()
    } else {
        body.status
            .unwrap_or_else(|| "draft".to_string())
            .trim()
            .to_string()
    };
    let started_at = if status == "in_progress" || status == "running" {
        Some(chrono::Utc::now())
    } else {
        None
    };

    let meta = if body.meta.is_null() {
        json!({})
    } else {
        body.meta
    };
    let source = if body.source.trim().is_empty() {
        "manual".to_string()
    } else {
        body.source.trim().to_string()
    };

    ensure_milestone_in_project(&state.pool, project_id, body.milestone_id).await?;
    ensure_milestone_compatible(&state.pool, body.plan_id, None, body.milestone_id).await?;

    let created_at = chrono::Utc::now();
    let src = normalize_run_source(None, Some(&source), None);
    let mut tx = state.pool.begin().await?;
    let (display_id, slug, seq_number) =
        allocate_run_ids(&mut tx, project_id, src, created_at).await?;
    let run = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO test_runs
             (project_id, plan_id, name, description, status, source, external_ref, meta,
              started_at, created_at, display_id, slug, seq_number, milestone_id)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
           RETURNING {RUN_COLS}"#
    )))
    .bind(project_id)
    .bind(body.plan_id)
    .bind(body.name.trim())
    .bind(&body.description)
    .bind(&status)
    .bind(&source)
    .bind(&body.external_ref)
    .bind(meta)
    .bind(started_at)
    .bind(created_at)
    .bind(&display_id)
    .bind(&slug)
    .bind(seq_number)
    .bind(body.milestone_id)
    .fetch_one(&mut *tx)
    .await?;

    // Matrix cells from selected library configs (#238), then expand
    // case × dataset row × run_configuration (#237 + #238).
    let run_configuration_ids = if body.configuration_ids.is_empty() {
        Vec::new()
    } else {
        let combos = crate::services::configurations::materialize_run_matrix(
            &mut tx,
            project_id,
            run.id,
            &body.configuration_ids,
        )
        .await?;
        let estimated = crate::services::configurations::estimate_matrix_item_count(
            &mut tx,
            &case_ids,
            body.plan_id,
            combos.len(),
        )
        .await?;
        if estimated > crate::services::configurations::MAX_MATRIX_ITEMS {
            return Err(AppError::BadRequest(format!(
                "configuration matrix would create {estimated} run items (max {})",
                crate::services::configurations::MAX_MATRIX_ITEMS
            )));
        }
        combos
    };
    if body.configuration_ids.is_empty() {
        let estimated = crate::services::configurations::estimate_matrix_item_count(
            &mut tx,
            &case_ids,
            body.plan_id,
            1,
        )
        .await?;
        if estimated > crate::services::configurations::MAX_MATRIX_ITEMS {
            return Err(AppError::BadRequest(format!(
                "dataset expansion would create {estimated} run items (max {})",
                crate::services::configurations::MAX_MATRIX_ITEMS
            )));
        }
    }
    crate::services::datasets::insert_expanded_run_items(
        &mut tx,
        run.id,
        &case_ids,
        body.plan_id,
        &run_configuration_ids,
    )
    .await?;
    tx.commit().await?;

    let detail = run_detail(&state.pool, run.clone()).await?;
    crate::services::outbound_webhooks::enqueue_event(
        &state.pool,
        project_id,
        crate::services::outbound_webhooks::EVENT_RUN_CREATED,
        serde_json::json!({
            "id": run.id,
            "display_id": run.display_id,
            "name": run.name,
            "status": run.status,
            "source": run.source,
        }),
    )
    .await;
    Ok(Json(detail))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    responses(
        (status = 200, description = "Run detail", body = TestRunDetail),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_run(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
) -> AppResult<Json<TestRunDetail>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    // Lazy cancel on a coarse timer only — not a full sweep on every GET (#426).
    let _ = crate::jobs::maybe_expire_stale_runs(&state.pool).await;
    let run = load_run(&state.pool, project_id, run_id).await?;
    Ok(Json(run_detail(&state.pool, run).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/runs/{run_id}",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    request_body = UpdateRun,
    responses(
        (status = 200, description = "Updated", body = TestRunDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_run(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Json(body): Json<UpdateRun>,
) -> AppResult<Json<TestRunDetail>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    let existing = load_run(&state.pool, project_id, run_id).await?;
    let status = body.status.unwrap_or(existing.status);
    let finished_at = body.finished_at.or_else(|| {
        if status == "completed" || status == "closed" {
            Some(chrono::Utc::now())
        } else {
            existing.finished_at
        }
    });
    let started_at = body.started_at.or_else(|| {
        if (status == "in_progress" || status == "running") && existing.started_at.is_none() {
            Some(chrono::Utc::now())
        } else {
            existing.started_at
        }
    });
    let external_ref = body.external_ref.or(existing.external_ref);
    let meta = body.meta.unwrap_or(existing.meta);
    let milestone_id = match &body.milestone_id {
        Some(v) => *v,
        None => existing.milestone_id,
    };
    ensure_milestone_in_project(&state.pool, project_id, milestone_id).await?;
    ensure_milestone_compatible(
        &state.pool,
        existing.plan_id,
        existing.iteration_id,
        milestone_id,
    )
    .await?;

    let run = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE test_runs
           SET name = $3, description = $4, status = $5,
               external_ref = $6, meta = $7,
               started_at = $8, finished_at = $9, milestone_id = $10, updated_at = NOW()
           WHERE project_id = $1 AND id = $2
           RETURNING {RUN_COLS}"#
    )))
    .bind(project_id)
    .bind(run_id)
    .bind(body.name.unwrap_or(existing.name))
    .bind(body.description.unwrap_or(existing.description))
    .bind(status)
    .bind(external_ref)
    .bind(meta)
    .bind(started_at)
    .bind(finished_at)
    .bind(milestone_id)
    .fetch_one(&state.pool)
    .await?;

    let detail = run_detail(&state.pool, run.clone()).await?;
    crate::services::outbound_webhooks::enqueue_run_updated(
        &state.pool,
        project_id,
        serde_json::json!({
            "id": run.id,
            "display_id": run.display_id,
            "name": run.name,
            "status": run.status,
        }),
    )
    .await;
    Ok(Json(detail))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/trigger",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    responses(
        (status = 200, description = "Triggered", body = TestRun),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn trigger_run(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
) -> AppResult<Json<TestRun>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::TriggerCi,
    )
    .await?;
    let _ = load_run(&state.pool, project_id, run_id).await?;
    let row = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE test_runs
           SET status = 'running',
               started_at = COALESCE(started_at, NOW()),
               updated_at = NOW()
           WHERE id = $1 AND project_id = $2
           RETURNING {RUN_COLS}"#
    )))
    .bind(run_id)
    .bind(project_id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(row))
}

fn is_abandonable_status(status: &str) -> bool {
    matches!(status, "in_progress" | "running")
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/abandon",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    request_body = AbandonRunRequest,
    responses(
        (status = 200, description = "Run marked cancelled", body = TestRun),
        (status = 400, description = "Run is not in_progress"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Requires project admin"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn abandon_run(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Json(body): Json<AbandonRunRequest>,
) -> AppResult<Json<TestRun>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    // Project admin (DeleteProject) or system admin — not CI tokens / viewers.
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::DeleteProject,
    )
    .await?;
    let existing = load_run(&state.pool, project_id, run_id).await?;
    if !is_abandonable_status(&existing.status) {
        return Err(AppError::BadRequest(format!(
            "cannot abandon run in status '{}'; only in_progress or running",
            existing.status
        )));
    }

    let message = body
        .message
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("abandoned by admin");
    let mut meta = existing.meta.clone();
    if let Some(obj) = meta.as_object_mut() {
        obj.insert("cancelled".into(), json!(true));
        obj.insert("cancel_reason".into(), json!("admin_abandon"));
        obj.insert("cancel_message".into(), json!(message));
    } else {
        meta = json!({
            "cancelled": true,
            "cancel_reason": "admin_abandon",
            "cancel_message": message,
        });
    }

    let row = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE test_runs
           SET status = 'cancelled',
               finished_at = COALESCE(finished_at, NOW()),
               meta = $3,
               updated_at = NOW()
           WHERE id = $1 AND project_id = $2
             AND status IN ('in_progress', 'running')
           RETURNING {RUN_COLS}"#
    )))
    .bind(run_id)
    .bind(project_id)
    .bind(&meta)
    .fetch_optional(&state.pool)
    .await?;

    match row {
        Some(run) => {
            let _ = crate::services::campaigns::refresh_run_counters(&state.pool, run.id).await;
            Ok(Json(run))
        }
        None => Err(AppError::BadRequest(
            "run is no longer in_progress (already closed or cancelled)".into(),
        )),
    }
}

#[utoipa::path(
    delete,
    path = "/api/v1/projects/{project_id}/runs/{run_id}",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_run(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
) -> AppResult<axum::http::StatusCode> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    let res = sqlx::query("DELETE FROM test_runs WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(run_id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("run".into()));
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/items",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("limit" = Option<i64>, Query, description = "Page size (default 50, max 500)"),
        ("offset" = Option<i64>, Query)
    ),
    responses(
        (status = 200, description = "Run items", body = Page<RunItemView>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_run_items(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Query(page): Query<PageQuery>,
) -> AppResult<Json<Page<RunItemView>>> {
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
    let limit = page.limit();
    let offset = page.offset();
    let (items, total) = load_run_items_page(&state.pool, run_id, limit, offset).await?;
    Ok(Json(Page::new(items, total, limit, offset)))
}

async fn load_item(pool: &sqlx::PgPool, run_id: Uuid, item_id: Uuid) -> AppResult<RunItem> {
    sqlx::query_as::<_, RunItem>(
        r#"SELECT id, run_id, case_id, assignee, status, sort_order, comment,
                  executed_at, created_at, updated_at, dataset_row_id, configuration_id
           FROM run_items WHERE run_id = $1 AND id = $2"#,
    )
    .bind(run_id)
    .bind(item_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("run item".into()))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("item_id" = Uuid, Path)
    ),
    responses(
        (status = 200, description = "Result view", body = RunItemExecution),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run or item not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_run_item(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param, item_id)): Path<(Uuid, String, Uuid)>,
) -> AppResult<Json<RunItemExecution>> {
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
    let item = load_item(&state.pool, run_id, item_id).await?;
    let case_row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT key, title, priority FROM test_cases WHERE id = $1",
    )
    .bind(item.case_id)
    .fetch_one(&state.pool)
    .await?;
    let mut steps =
        crate::services::call_to_test::expand_steps_for_execution(&state.pool, item.case_id)
            .await?;
    // Interpolate {{param}} after call-to-test expansion.
    // Precedence: config values first, then dataset params override (#237 + #238).
    {
        let mut config_values = std::collections::HashMap::new();
        if let Some(cfg_id) = item.configuration_id {
            config_values =
                crate::services::configurations::load_run_configuration_values(&state.pool, cfg_id)
                    .await?;
        }
        let mut dataset_values = std::collections::HashMap::new();
        if let Some(row_id) = item.dataset_row_id {
            dataset_values = crate::services::datasets::row_values_map(&state.pool, row_id).await?;
        }
        let values = crate::services::configurations::merge_interpolation_values(
            &config_values,
            &dataset_values,
        );
        if !values.is_empty() {
            for step in &mut steps {
                step.action = crate::services::datasets::interpolate_params(&step.action, &values);
                step.expected_result =
                    crate::services::datasets::interpolate_params(&step.expected_result, &values);
                step.data = crate::services::datasets::interpolate_params(&step.data, &values);
            }
        }
    }
    let history = list_run_item_history(&state.pool, item.id, true).await?;
    let latest_result = history.last().map(|h| TestResultDetail {
        result: h.result.clone(),
        steps: h.steps.clone(),
    });
    Ok(Json(RunItemExecution {
        item: RunItemView {
            item,
            case_key: case_row.0,
            case_title: case_row.1,
            case_priority: case_row.2,
        },
        steps,
        latest_result,
        history,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("item_id" = Uuid, Path)
    ),
    responses(
        (status = 200, description = "Per-case result history timeline", body = [TestResultHistoryItem]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run or item not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_run_item_results(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param, item_id)): Path<(Uuid, String, Uuid)>,
) -> AppResult<Json<Vec<TestResultHistoryItem>>> {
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
    let _ = load_item(&state.pool, run_id, item_id).await?;
    let history = list_run_item_history(&state.pool, item_id, true).await?;
    Ok(Json(history))
}

#[derive(Debug, Deserialize)]
pub struct RunHistoryQuery {
    pub case_id: Option<Uuid>,
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/results/history",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("case_id" = Option<Uuid>, Query)
    ),
    responses(
        (status = 200, description = "Run-level result history", body = [TestResultHistoryItem]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_run_results_history_endpoint(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Query(query): Query<RunHistoryQuery>,
) -> AppResult<Json<Vec<TestResultHistoryItem>>> {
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
    let history = list_run_results_history(&state.pool, run_id, query.case_id).await?;
    Ok(Json(history))
}

#[utoipa::path(
    put,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("item_id" = Uuid, Path)
    ),
    request_body = UpdateRunItem,
    responses(
        (status = 200, description = "Updated item", body = RunItemView),
        (status = 400, description = "Invalid status"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run or item not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_run_item(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param, item_id)): Path<(Uuid, String, Uuid)>,
    Json(body): Json<UpdateRunItem>,
) -> AppResult<Json<RunItemView>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    let _ = load_run(&state.pool, project_id, run_id).await?;
    let existing = load_item(&state.pool, run_id, item_id).await?;
    // Only recompute status / executed_at when the client sends `status`.
    // Assignee/comment-only updates must preserve the original execution time.
    let status = match &body.status {
        Some(raw) => normalize_result_status(raw),
        None => existing.status.clone(),
    };
    if !crate::models::is_valid_run_item_status(&status) {
        return Err(AppError::BadRequest("invalid status".into()));
    }
    let executed_at = match &body.status {
        None => existing.executed_at,
        Some(_) if status == UNTESTED => None,
        Some(_) => Some(chrono::Utc::now()),
    };

    let item = sqlx::query_as::<_, RunItem>(
        r#"UPDATE run_items
           SET status = $3, assignee = COALESCE($4, assignee),
               comment = COALESCE($5, comment), executed_at = $6, updated_at = NOW()
           WHERE run_id = $1 AND id = $2
           RETURNING id, run_id, case_id, assignee, status, sort_order, comment,
                     executed_at, created_at, updated_at, dataset_row_id, configuration_id"#,
    )
    .bind(run_id)
    .bind(item_id)
    .bind(&status)
    .bind(body.assignee.as_deref())
    .bind(body.comment.as_deref())
    .bind(executed_at)
    .fetch_one(&state.pool)
    .await?;

    let remaining: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM run_items
           WHERE run_id = $1 AND status = 'Untested'"#,
    )
    .bind(run_id)
    .fetch_one(&state.pool)
    .await?;
    if remaining == 0 {
        sqlx::query(
            r#"UPDATE test_runs
               SET status = 'completed', finished_at = NOW(), updated_at = NOW()
               WHERE id = $1 AND status IN ('in_progress', 'running')"#,
        )
        .bind(run_id)
        .execute(&state.pool)
        .await?;
    }

    // Keep denormalized pass/fail/skip/blocked in sync with run_items SoT.
    crate::services::runs::refresh_run_counters(&state.pool, run_id).await?;

    let case_row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT key, title, priority FROM test_cases WHERE id = $1",
    )
    .bind(item.case_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(RunItemView {
        item,
        case_key: case_row.0,
        case_title: case_row.1,
        case_priority: case_row.2,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ListResultsQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// Filter by run matrix cell (`run_configurations.id`).
    pub configuration_id: Option<Uuid>,
}

impl ListResultsQuery {
    fn page(&self) -> PageQuery {
        PageQuery {
            limit: self.limit,
            offset: self.offset,
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/results",
    tag = "runs",
    params(
        ("project_id" = Uuid, Path),
        ("run_id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("limit" = Option<i64>, Query, description = "Page size (default 50, max 500)"),
        ("offset" = Option<i64>, Query),
        ("configuration_id" = Option<Uuid>, Query, description = "Filter by run matrix cell")
    ),
    responses(
        (status = 200, description = "Results", body = Page<TestResult>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_results(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Query(query): Query<ListResultsQuery>,
) -> AppResult<Json<Page<TestResult>>> {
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
    let page = query.page();
    let limit = page.limit();
    let offset = page.offset();
    let total: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM test_results
           WHERE run_id = $1
             AND ($2::uuid IS NULL OR configuration_id = $2)"#,
    )
    .bind(run_id)
    .bind(query.configuration_id)
    .fetch_one(&state.pool)
    .await?;
    let results = sqlx::query_as::<_, TestResult>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {RESULT_COLS}
           FROM test_results
           WHERE run_id = $1
             AND ($2::uuid IS NULL OR configuration_id = $2)
           ORDER BY executed_at DESC
           LIMIT $3 OFFSET $4"#
    )))
    .bind(run_id)
    .bind(query.configuration_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(Page::new(results, total, limit, offset)))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/results",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    request_body = BulkIngestResults,
    responses(
        (status = 200, description = "Ingested results", body = [TestResult]),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn ingest_results(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Json(body): Json<BulkIngestResults>,
) -> AppResult<Json<Vec<TestResult>>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::UploadResults,
    )
    .await?;
    let _ = load_run(&state.pool, project_id, run_id).await?;
    // All-or-nothing: a mid-batch 400 must not leave earlier rows committed (review #40).
    let mut tx = state.pool.begin().await?;
    let mut out = Vec::with_capacity(body.results.len());
    // Last status per case wins for run_items SoT (same as CI ingest).
    let mut matched_statuses: Vec<(Uuid, String)> = Vec::new();
    for item in body.results {
        let case_id = if let Some(id) = item.case_id {
            crate::services::cases::ensure_case_in_project(&state.pool, project_id, id).await?;
            Some(id)
        } else if let Some(key) = item.case_key.as_ref() {
            let by_key: Option<Uuid> = sqlx::query_scalar(
                "SELECT id FROM test_cases WHERE project_id = $1 AND upper(key) = upper($2)",
            )
            .bind(project_id)
            .bind(key)
            .fetch_optional(&mut *tx)
            .await?;
            if by_key.is_some() {
                by_key
            } else if let Some(aid) = item.automation_id.as_ref() {
                sqlx::query_scalar(
                    "SELECT id FROM test_cases WHERE project_id = $1 AND upper(automation_id) = upper($2)",
                )
                .bind(project_id)
                .bind(aid)
                .fetch_optional(&mut *tx)
                .await?
            } else {
                None
            }
        } else if let Some(aid) = item.automation_id.as_ref() {
            sqlx::query_scalar(
                "SELECT id FROM test_cases WHERE project_id = $1 AND upper(automation_id) = upper($2)",
            )
            .bind(project_id)
            .bind(aid)
            .fetch_optional(&mut *tx)
            .await?
        } else {
            None
        };

        let status = normalize_result_status(&item.status);
        if !crate::models::is_valid_result_status(&status) {
            return Err(AppError::BadRequest(format!(
                "invalid status: {}",
                item.status
            )));
        }

        let case_version: Option<i32> = if let Some(cid) = case_id {
            sqlx::query_scalar("SELECT version FROM test_cases WHERE id = $1")
                .bind(cid)
                .fetch_optional(&mut *tx)
                .await?
        } else {
            None
        };

        let row = sqlx::query_as::<_, TestResult>(sqlx::AssertSqlSafe(format!(
            r#"INSERT INTO test_results
                 (run_id, case_id, status, message, source, external_id, duration_ms, raw, case_version)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
               RETURNING {RESULT_COLS}"#
        )))
        .bind(run_id)
        .bind(case_id)
        .bind(&status)
        .bind(&item.message)
        .bind(&item.source)
        .bind(&item.external_id)
        .bind(item.duration_ms)
        .bind(&item.raw)
        .bind(case_version)
        .fetch_one(&mut *tx)
        .await?;
        if let Some(cid) = case_id {
            matched_statuses.push((cid, status));
        }
        out.push(row);
    }
    let touched: Vec<Uuid> = out.iter().filter_map(|r| r.case_id).collect();
    crate::services::results::refresh_last_run_status_tx(&mut tx, &touched).await?;
    tx.commit().await?;

    // Keep run_items + denormalized counters aligned with bulk /results
    // (include_all_cases runs start as Untested; e2e posts here).
    if !matched_statuses.is_empty() {
        crate::services::runs::upsert_run_items_for_statuses(
            &state.pool,
            run_id,
            &matched_statuses,
        )
        .await?;
        crate::services::runs::refresh_run_counters(&state.pool, run_id).await?;
    }

    Ok(Json(out))
}

#[utoipa::path(
    post,
    path = "/api/v1/projects/{project_id}/runs/{run_id}/results/execute",
    tag = "runs",
    params(("project_id" = Uuid, Path), ("run_id" = String, Path, description = "Run UUID, display_id, or slug")),
    request_body = CreateResult,
    responses(
        (status = 200, description = "Manual result", body = TestResultDetail),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_result(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path((project_id, run_id_param)): Path<(Uuid, String)>,
    Json(body): Json<CreateResult>,
) -> AppResult<Json<TestResultDetail>> {
    let run_id = resolve_run_id(&state.pool, Some(project_id), &run_id_param).await?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    let _ = load_run(&state.pool, project_id, run_id).await?;

    let status = normalize_result_status(&body.status);
    if !crate::models::is_valid_result_status(&status) {
        return Err(AppError::BadRequest(format!(
            "invalid status: {}",
            body.status
        )));
    }

    let mut case_id = body.case_id;
    let mut dataset_row_id: Option<Uuid> = None;
    let mut dataset_values: Option<serde_json::Value> = None;
    let mut configuration_id: Option<Uuid> = None;
    let mut configuration_values: Option<serde_json::Value> = None;
    if let Some(run_item_id) = body.run_item_id {
        let item = load_item(&state.pool, run_id, run_item_id).await?;
        case_id = Some(item.case_id);
        dataset_row_id = item.dataset_row_id;
        if let Some(row_id) = item.dataset_row_id {
            let values = crate::services::datasets::row_values_map(&state.pool, row_id).await?;
            dataset_values = Some(crate::services::datasets::values_to_json(&values));
        }
        configuration_id = item.configuration_id;
        if let Some(cfg_id) = item.configuration_id {
            let values =
                crate::services::configurations::load_run_configuration_values(&state.pool, cfg_id)
                    .await?;
            configuration_values = Some(crate::services::configurations::values_to_json(&values));
        }
    }
    if let Some(cid) = case_id {
        // Run items are project-scoped via the run; direct case_id must be too (#37).
        crate::services::cases::ensure_case_in_project(&state.pool, project_id, cid).await?;
    }

    let case_version: Option<i32> = if let Some(cid) = case_id {
        sqlx::query_scalar("SELECT version FROM test_cases WHERE id = $1 AND project_id = $2")
            .bind(cid)
            .bind(project_id)
            .fetch_optional(&state.pool)
            .await?
    } else {
        None
    };
    let executed_by = auth.as_ref().map(|u| u.id());

    let mut tx = state.pool.begin().await?;
    let result = sqlx::query_as::<_, TestResult>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO test_results
             (run_id, case_id, run_item_id, status, message, source, raw, assignee, elapsed_ms,
              executed_by, case_version, dataset_row_id, dataset_values,
              configuration_id, configuration_values)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
           RETURNING {RESULT_COLS}"#
    )))
    .bind(run_id)
    .bind(case_id)
    .bind(body.run_item_id)
    .bind(&status)
    .bind(&body.message)
    .bind(&body.source)
    .bind(&body.raw)
    .bind(body.assignee.as_deref())
    .bind(body.elapsed_ms)
    .bind(executed_by)
    .bind(case_version)
    .bind(dataset_row_id)
    .bind(&dataset_values)
    .bind(configuration_id)
    .bind(&configuration_values)
    .fetch_one(&mut *tx)
    .await?;

    // Config values first; dataset params override same keys (#238).
    let mut config_map = std::collections::HashMap::new();
    if let Some(cfg_id) = configuration_id {
        config_map =
            crate::services::configurations::load_run_configuration_values_tx(&mut tx, cfg_id)
                .await?;
    }
    let dataset_map = if let Some(row_id) = dataset_row_id {
        crate::services::datasets::row_values_map_tx(&mut tx, row_id).await?
    } else {
        std::collections::HashMap::new()
    };
    let param_values =
        crate::services::configurations::merge_interpolation_values(&config_map, &dataset_map);

    let mut steps = Vec::new();
    if body.steps.is_empty() {
        if let Some(cid) = case_id {
            let mut case_steps =
                crate::services::call_to_test::expand_steps_for_execution_tx(&mut tx, cid).await?;
            for step in &mut case_steps {
                step.action =
                    crate::services::datasets::interpolate_params(&step.action, &param_values);
                step.expected_result = crate::services::datasets::interpolate_params(
                    &step.expected_result,
                    &param_values,
                );
                step.data =
                    crate::services::datasets::interpolate_params(&step.data, &param_values);
            }
            for step in case_steps {
                let row = sqlx::query_as::<_, ResultStep>(
                    r#"INSERT INTO result_steps
                         (result_id, step_id, position, action, expected_result, status)
                       VALUES ($1, $2, $3, $4, $5, 'Untested')
                       RETURNING id, result_id, step_id, position, action, expected_result,
                                 status, actual_result, comment"#,
                )
                .bind(result.id)
                .bind(step.id)
                .bind(step.position)
                .bind(&step.action)
                .bind(&step.expected_result)
                .fetch_one(&mut *tx)
                .await?;
                steps.push(row);
            }
        }
    } else {
        for step in &body.steps {
            let step_status = normalize_result_status(&step.status);
            if !crate::models::is_valid_step_status(&step_status) {
                return Err(AppError::BadRequest(format!(
                    "invalid step status: {}",
                    step.status
                )));
            }
            let action = crate::services::datasets::interpolate_params(&step.action, &param_values);
            let expected =
                crate::services::datasets::interpolate_params(&step.expected_result, &param_values);
            let row = sqlx::query_as::<_, ResultStep>(
                r#"INSERT INTO result_steps
                     (result_id, step_id, position, action, expected_result, status,
                      actual_result, comment)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                   RETURNING id, result_id, step_id, position, action, expected_result,
                             status, actual_result, comment"#,
            )
            .bind(result.id)
            .bind(step.step_id)
            .bind(step.position)
            .bind(&action)
            .bind(&expected)
            .bind(&step_status)
            .bind(&step.actual_result)
            .bind(&step.comment)
            .fetch_one(&mut *tx)
            .await?;
            steps.push(row);
        }
    }

    if body.sync_run_item {
        if let Some(run_item_id) = body.run_item_id {
            sqlx::query(
                r#"UPDATE run_items
                   SET status = $2, assignee = COALESCE($3, assignee),
                       comment = CASE WHEN $4 = '' THEN comment ELSE $4 END,
                       executed_at = NOW(), updated_at = NOW()
                   WHERE id = $1"#,
            )
            .bind(run_item_id)
            .bind(&status)
            .bind(body.assignee.as_deref())
            .bind(&body.message)
            .execute(&mut *tx)
            .await?;
        } else if let Some(cid) = case_id {
            // No run_item_id: upsert by case (NULL dataset_row_id + configuration_id)
            // so progress stays aligned for non-matrix paths (CI ingest).
            sqlx::query(
                r#"
                INSERT INTO run_items
                  (run_id, case_id, status, sort_order, comment, executed_at,
                   dataset_row_id, configuration_id)
                VALUES (
                    $1, $2, $3,
                    COALESCE((SELECT MAX(sort_order) FROM run_items WHERE run_id = $1), -1) + 1,
                    $4, NOW(), NULL, NULL
                )
                ON CONFLICT (run_id, case_id, dataset_row_id, configuration_id) DO UPDATE SET
                    status = EXCLUDED.status,
                    comment = CASE
                        WHEN EXCLUDED.comment <> '' THEN EXCLUDED.comment
                        ELSE run_items.comment
                    END,
                    executed_at = COALESCE(EXCLUDED.executed_at, run_items.executed_at),
                    updated_at = NOW()
                "#,
            )
            .bind(run_id)
            .bind(cid)
            .bind(&status)
            .bind(&body.message)
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(cid) = case_id {
        crate::services::results::refresh_last_run_status_tx(&mut tx, &[cid]).await?;
    }

    tx.commit().await?;
    // Denormalized counters follow run_items (SoT), not raw test_results rows.
    crate::services::runs::refresh_run_counters(&state.pool, run_id).await?;
    Ok(Json(TestResultDetail { result, steps }))
}

#[utoipa::path(
    get,
    path = "/api/v1/runs/{id}",
    tag = "runs",
    params(("id" = String, Path, description = "Run UUID, display_id, or slug")),
    responses(
        (status = 200, body = TestRun),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_run_by_id(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(id_param): Path<String>,
) -> AppResult<Json<TestRun>> {
    let id = resolve_run_id(&state.pool, None, &id_param).await?;
    let row = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {RUN_COLS} FROM test_runs WHERE id = $1"#
    )))
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("run".into()))?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        row.project_id,
        Permission::ViewProject,
    )
    .await?;
    Ok(Json(row))
}

#[utoipa::path(
    put,
    path = "/api/v1/runs/{id}",
    tag = "runs",
    request_body = UpdateRun,
    params(("id" = String, Path, description = "Run UUID, display_id, or slug")),
    responses(
        (status = 200, body = TestRun),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_run_by_id(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(id_param): Path<String>,
    Json(body): Json<UpdateRun>,
) -> AppResult<Json<TestRun>> {
    let id = resolve_run_id(&state.pool, None, &id_param).await?;
    let existing = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {RUN_COLS} FROM test_runs WHERE id = $1"#
    )))
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("run".into()))?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        existing.project_id,
        Permission::ExecuteRuns,
    )
    .await?;

    let name = body.name.unwrap_or(existing.name);
    let description = body.description.unwrap_or(existing.description);
    let status = body.status.unwrap_or(existing.status);
    let external_ref = body.external_ref.or(existing.external_ref);
    let meta = body.meta.unwrap_or(existing.meta);
    let started_at = body.started_at.or(existing.started_at);
    let finished_at = body.finished_at.or(existing.finished_at);
    let milestone_id = match &body.milestone_id {
        Some(v) => *v,
        None => existing.milestone_id,
    };
    ensure_milestone_in_project(&state.pool, existing.project_id, milestone_id).await?;
    ensure_milestone_compatible(
        &state.pool,
        existing.plan_id,
        existing.iteration_id,
        milestone_id,
    )
    .await?;

    let row = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE test_runs
           SET name = $2, description = $3, status = $4, external_ref = $5, meta = $6,
               started_at = $7, finished_at = $8, milestone_id = $9, updated_at = NOW()
           WHERE id = $1
           RETURNING {RUN_COLS}"#
    )))
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(status)
    .bind(external_ref)
    .bind(meta)
    .bind(started_at)
    .bind(finished_at)
    .bind(milestone_id)
    .fetch_one(&state.pool)
    .await?;
    crate::services::outbound_webhooks::enqueue_run_updated(
        &state.pool,
        existing.project_id,
        serde_json::json!({
            "id": row.id,
            "display_id": row.display_id,
            "name": row.name,
            "status": row.status,
        }),
    )
    .await;
    Ok(Json(row))
}

#[utoipa::path(
    delete,
    path = "/api/v1/runs/{id}",
    tag = "runs",
    params(("id" = String, Path, description = "Run UUID, display_id, or slug")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_run_by_id(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(id_param): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let id = resolve_run_id(&state.pool, None, &id_param).await?;
    let project_id: Option<Uuid> =
        sqlx::query_scalar("SELECT project_id FROM test_runs WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let project_id = project_id.ok_or_else(|| AppError::NotFound("run".into()))?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ExecuteRuns,
    )
    .await?;
    let result = sqlx::query("DELETE FROM test_runs WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("run".into()));
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/runs/{id}/results",
    tag = "runs",
    params(
        ("id" = String, Path, description = "Run UUID, display_id, or slug"),
        ("limit" = Option<i64>, Query, description = "Page size (default 50, max 500)"),
        ("offset" = Option<i64>, Query)
    ),
    responses(
        (status = 200, body = Page<TestResult>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Run not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_results_by_id(
    State(state): State<AppState>,
    OptionalAuthUser(auth): OptionalAuthUser,
    Path(id_param): Path<String>,
    Query(page): Query<PageQuery>,
) -> AppResult<Json<Page<TestResult>>> {
    let id = resolve_run_id(&state.pool, None, &id_param).await?;
    let project_id: Option<Uuid> =
        sqlx::query_scalar("SELECT project_id FROM test_runs WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let project_id = project_id.ok_or_else(|| AppError::NotFound("run".into()))?;
    require_permission(
        &state.pool,
        &auth,
        state.auth.required,
        project_id,
        Permission::ViewProject,
    )
    .await?;
    let limit = page.limit();
    let offset = page.offset();
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::bigint FROM test_results WHERE run_id = $1")
            .bind(id)
            .fetch_one(&state.pool)
            .await?;
    let rows = sqlx::query_as::<_, TestResult>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {RESULT_COLS}
           FROM test_results WHERE run_id = $1
           ORDER BY executed_at, created_at
           LIMIT $2 OFFSET $3"#
    )))
    .bind(id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(Page::new(rows, total, limit, offset)))
}
