use sqlx::Row;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::{RunItem, RunItemView, RunProgress, StatusCounts, TestRun};

pub async fn load_run(pool: &sqlx::PgPool, project_id: Uuid, run_id: Uuid) -> AppResult<TestRun> {
    let run = sqlx::query_as::<_, TestRun>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {} FROM test_runs WHERE project_id = $1 AND id = $2"#,
        crate::models::TEST_RUN_COLS
    )))
    .bind(project_id)
    .bind(run_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| crate::error::AppError::NotFound("run".into()))?;
    Ok(run)
}

/// Per-case status aggregates from `run_items` (UI progress + denormalized counters SoT).
#[derive(Debug, Clone, Copy, Default)]
pub struct RunStatusCounts {
    pub total: i64,
    pub untested: i64,
    pub passed: i64,
    pub failed: i64,
    pub blocked: i64,
    pub skipped: i64,
    pub retest: i64,
    pub other: i64,
}

impl RunStatusCounts {
    pub fn to_progress(self) -> RunProgress {
        let completed = self.total - self.untested;
        let percent = if self.total == 0 {
            0.0
        } else {
            (completed as f64 / self.total as f64) * 100.0
        };
        RunProgress {
            total: self.total,
            untested: self.untested,
            passed: self.passed,
            failed: self.failed,
            blocked: self.blocked,
            skipped: self.skipped,
            retest: self.retest,
            completed,
            percent,
        }
    }

    pub fn to_status_counts(self) -> StatusCounts {
        StatusCounts {
            total: self.total,
            passed: self.passed,
            failed: self.failed,
            skipped: self.skipped,
            blocked: self.blocked,
            error: 0,
            untested: self.untested,
            retest: self.retest,
            other: self.other,
        }
    }
}

/// Aggregate status counts from `run_items` after ensuring historical CI results
/// are represented (one status per case). This is the single source of truth for
/// Run detail progress, denormalized `test_runs.*_count`, and Reports summary bars.
pub async fn compute_run_status_counts(
    pool: &sqlx::PgPool,
    run_id: Uuid,
) -> AppResult<RunStatusCounts> {
    ensure_run_items_from_results(pool, run_id).await?;

    let row = sqlx::query(
        r#"SELECT
             COUNT(*)::bigint AS total,
             COUNT(*) FILTER (WHERE status = 'Untested')::bigint AS untested,
             COUNT(*) FILTER (WHERE status = 'Passed')::bigint AS passed,
             COUNT(*) FILTER (WHERE status = 'Failed')::bigint AS failed,
             COUNT(*) FILTER (WHERE status IN ('Blocked', 'Untestable'))::bigint AS blocked,
             COUNT(*) FILTER (WHERE status = 'Skipped')::bigint AS skipped,
             COUNT(*) FILTER (WHERE status = 'Retest')::bigint AS retest,
             COUNT(*) FILTER (
               WHERE status NOT IN (
                 'Untested', 'Passed', 'Failed', 'Blocked', 'Untestable', 'Skipped', 'Retest'
               )
             )::bigint AS other
           FROM run_items WHERE run_id = $1"#,
    )
    .bind(run_id)
    .fetch_one(pool)
    .await?;

    Ok(RunStatusCounts {
        total: row.try_get("total")?,
        untested: row.try_get("untested")?,
        passed: row.try_get("passed")?,
        failed: row.try_get("failed")?,
        blocked: row.try_get("blocked")?,
        skipped: row.try_get("skipped")?,
        retest: row.try_get("retest")?,
        other: row.try_get("other")?,
    })
}

pub async fn run_progress(pool: &sqlx::PgPool, run_id: Uuid) -> AppResult<RunProgress> {
    let mut progress = compute_run_status_counts(pool, run_id).await?.to_progress();
    // CI open may publish planned_total before any results exist. Grow the
    // denominator so live UI does not read N/N (100%) while the suite runs.
    let planned: Option<i64> = sqlx::query_scalar(
        r#"SELECT CASE
             WHEN jsonb_typeof(meta->'planned_total') = 'number'
               THEN (meta->>'planned_total')::bigint
             ELSE NULL
           END
           FROM test_runs WHERE id = $1"#,
    )
    .bind(run_id)
    .fetch_optional(pool)
    .await?
    .flatten();
    if let Some(planned) = planned.filter(|p| *p > progress.total) {
        let extra = planned - progress.total;
        progress.total = planned;
        progress.untested += extra;
        progress.completed = progress.total - progress.untested;
        progress.percent = if progress.total == 0 {
            0.0
        } else {
            (progress.completed as f64 / progress.total as f64) * 100.0
        };
    }
    Ok(progress)
}

/// Refresh denormalized `test_runs` pass/fail/skip/blocked from `run_items`
/// (after ensure). Duration stays summed from append-only `test_results`.
pub async fn refresh_run_counters(pool: &sqlx::PgPool, run_id: Uuid) -> AppResult<()> {
    ensure_run_items_from_results(pool, run_id).await?;
    sqlx::query(
        r#"UPDATE test_runs r SET
             pass_count = COALESCE((
               SELECT COUNT(*) FILTER (WHERE status = 'Passed') FROM run_items WHERE run_id = r.id
             ), 0),
             fail_count = COALESCE((
               SELECT COUNT(*) FILTER (WHERE status = 'Failed') FROM run_items WHERE run_id = r.id
             ), 0),
             skip_count = COALESCE((
               SELECT COUNT(*) FILTER (WHERE status = 'Skipped') FROM run_items WHERE run_id = r.id
             ), 0),
             blocked_count = COALESCE((
               SELECT COUNT(*) FILTER (WHERE status IN ('Blocked', 'Untestable'))
               FROM run_items WHERE run_id = r.id
             ), 0),
             duration_ms = COALESCE((
               SELECT SUM(COALESCE(duration_ms, 0))::bigint FROM test_results WHERE run_id = r.id
             ), 0),
             updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(run_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Upsert `run_items` from the latest `test_results` per case when the run has
/// results but no (or incomplete) items — CI ingest historically only wrote
/// `test_results`, which left Run detail at Progress 0/0.
pub async fn ensure_run_items_from_results(pool: &sqlx::PgPool, run_id: Uuid) -> AppResult<()> {
    let result_cases: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(DISTINCT case_id)::bigint FROM test_results
           WHERE run_id = $1 AND case_id IS NOT NULL"#,
    )
    .bind(run_id)
    .fetch_one(pool)
    .await?;
    if result_cases == 0 {
        return Ok(());
    }

    let item_cases: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(DISTINCT case_id)::bigint FROM run_items WHERE run_id = $1"#,
    )
    .bind(run_id)
    .fetch_one(pool)
    .await?;
    // Fast path: every matched result case already has a run_item.
    if item_cases >= result_cases {
        return Ok(());
    }

    // Backfill without dataset_row_id / configuration_id (CI history).
    // Uniqueness is (run_id, case_id, dataset_row_id, configuration_id)
    // NULLS NOT DISTINCT (#237 + #238).
    sqlx::query(
        r#"
        INSERT INTO run_items
          (run_id, case_id, status, sort_order, comment, executed_at,
           dataset_row_id, configuration_id)
        SELECT
            $1,
            lr.case_id,
            lr.status,
            COALESCE(
              (SELECT MAX(sort_order) FROM run_items WHERE run_id = $1),
              -1
            ) + ROW_NUMBER() OVER (ORDER BY tc.key),
            COALESCE(lr.message, ''),
            lr.executed_at,
            NULL,
            NULL
        FROM (
            SELECT DISTINCT ON (case_id)
                   case_id, status, message, executed_at
            FROM test_results
            WHERE run_id = $1 AND case_id IS NOT NULL
            ORDER BY case_id, executed_at DESC NULLS LAST, created_at DESC
        ) lr
        INNER JOIN test_cases tc ON tc.id = lr.case_id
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
    .execute(pool)
    .await?;
    Ok(())
}

/// Upsert run_items for matched ingest rows (case_id, status). Last status wins.
pub async fn upsert_run_items_for_statuses(
    pool: &sqlx::PgPool,
    run_id: Uuid,
    matched: &[(Uuid, String)],
) -> AppResult<()> {
    if matched.is_empty() {
        return Ok(());
    }
    let mut by_case: std::collections::HashMap<Uuid, String> = std::collections::HashMap::new();
    for (case_id, status) in matched {
        by_case.insert(*case_id, status.clone());
    }
    let (case_ids, statuses): (Vec<Uuid>, Vec<String>) = by_case.into_iter().unzip();

    sqlx::query(
        r#"
        INSERT INTO run_items
          (run_id, case_id, status, sort_order, executed_at, dataset_row_id, configuration_id)
        SELECT
            $1,
            v.id,
            v.status,
            COALESCE(
              (SELECT MAX(sort_order) FROM run_items WHERE run_id = $1),
              -1
            ) + ROW_NUMBER() OVER (ORDER BY v.id),
            NOW(),
            NULL,
            NULL
        FROM UNNEST($2::uuid[], $3::text[]) AS v(id, status)
        ON CONFLICT (run_id, case_id, dataset_row_id, configuration_id) DO UPDATE SET
            status = EXCLUDED.status,
            executed_at = COALESCE(EXCLUDED.executed_at, run_items.executed_at),
            updated_at = NOW()
        "#,
    )
    .bind(run_id)
    .bind(&case_ids)
    .bind(&statuses)
    .execute(pool)
    .await?;
    Ok(())
}

fn run_item_view_from_row(row: sqlx::postgres::PgRow) -> AppResult<RunItemView> {
    Ok(RunItemView {
        item: RunItem {
            id: row.try_get("id")?,
            run_id: row.try_get("run_id")?,
            case_id: row.try_get("case_id")?,
            assignee: row.try_get("assignee")?,
            status: row.try_get("status")?,
            sort_order: row.try_get("sort_order")?,
            comment: row.try_get("comment")?,
            executed_at: row.try_get("executed_at")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
            dataset_row_id: row.try_get("dataset_row_id")?,
            configuration_id: row.try_get("configuration_id")?,
        },
        case_key: row.try_get("case_key")?,
        case_title: row.try_get("case_title")?,
        case_priority: row.try_get("case_priority")?,
    })
}

const RUN_ITEM_SELECT: &str = r#"SELECT
             ri.id, ri.run_id, ri.case_id, ri.assignee, ri.status, ri.sort_order,
             ri.comment, ri.executed_at, ri.created_at, ri.updated_at, ri.dataset_row_id,
             ri.configuration_id,
             tc.key AS case_key, tc.title AS case_title, tc.priority AS case_priority
           FROM run_items ri
           INNER JOIN test_cases tc ON tc.id = ri.case_id
           WHERE ri.run_id = $1
           ORDER BY ri.sort_order, tc.key"#;

/// Full item list for run detail embed (progress UI). Prefer [`load_run_items_page`] for list APIs.
pub async fn load_run_items(pool: &sqlx::PgPool, run_id: Uuid) -> AppResult<Vec<RunItemView>> {
    ensure_run_items_from_results(pool, run_id).await?;
    let items = sqlx::query(RUN_ITEM_SELECT)
        .bind(run_id)
        .fetch_all(pool)
        .await?;
    let mut out = Vec::with_capacity(items.len());
    for row in items {
        out.push(run_item_view_from_row(row)?);
    }
    Ok(out)
}

/// Paginated run items (review #15). `limit`/`offset` should already be clamped by the caller.
pub async fn load_run_items_page(
    pool: &sqlx::PgPool,
    run_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<RunItemView>, i64)> {
    ensure_run_items_from_results(pool, run_id).await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*)::bigint FROM run_items WHERE run_id = $1")
        .bind(run_id)
        .fetch_one(pool)
        .await?;

    let sql = format!("{RUN_ITEM_SELECT} LIMIT $2 OFFSET $3");
    let items = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(run_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let mut out = Vec::with_capacity(items.len());
    for row in items {
        out.push(run_item_view_from_row(row)?);
    }
    Ok((out, total))
}

pub async fn collect_case_ids_for_run(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    plan_id: Option<Uuid>,
    suite_ids: &[Uuid],
    case_ids: &[Uuid],
    case_statuses: &[String],
    tag_names: &[String],
) -> AppResult<Vec<Uuid>> {
    // Never trust client case_ids across projects (review #37).
    let mut ids =
        crate::services::cases::filter_case_ids_in_project(pool, project_id, case_ids).await?;

    if let Some(plan_id) = plan_id {
        let plan_cases: Vec<Uuid> = sqlx::query_scalar(
            r#"SELECT tpc.case_id
               FROM test_plan_cases tpc
               INNER JOIN test_plans tp ON tp.id = tpc.plan_id
               WHERE tpc.plan_id = $1 AND tp.project_id = $2"#,
        )
        .bind(plan_id)
        .bind(project_id)
        .fetch_all(pool)
        .await?;
        for id in plan_cases {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }

    if !suite_ids.is_empty() {
        let suite_cases: Vec<Uuid> = sqlx::query_scalar(
            r#"SELECT id FROM test_cases
               WHERE project_id = $1 AND suite_id = ANY($2)"#,
        )
        .bind(project_id)
        .bind(suite_ids)
        .fetch_all(pool)
        .await?;
        for id in suite_cases {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }

    if !case_statuses.is_empty() || !tag_names.is_empty() {
        let filtered: Vec<Uuid> = sqlx::query_scalar(
            r#"SELECT DISTINCT tc.id
               FROM test_cases tc
               LEFT JOIN case_tags ct ON ct.case_id = tc.id
               LEFT JOIN tags t ON t.id = ct.tag_id
               WHERE tc.project_id = $1
                 AND (cardinality($2::text[]) = 0 OR tc.status = ANY($2))
                 AND (cardinality($3::text[]) = 0 OR t.name = ANY($3))"#,
        )
        .bind(project_id)
        .bind(case_statuses)
        .bind(tag_names)
        .fetch_all(pool)
        .await?;

        if case_ids.is_empty() && suite_ids.is_empty() && plan_id.is_none() {
            ids = filtered;
        } else {
            ids.retain(|id| filtered.contains(id));
        }
    }

    Ok(ids)
}

pub async fn all_project_case_ids(pool: &sqlx::PgPool, project_id: Uuid) -> AppResult<Vec<Uuid>> {
    Ok(
        sqlx::query_scalar(r#"SELECT id FROM test_cases WHERE project_id = $1 ORDER BY key"#)
            .bind(project_id)
            .fetch_all(pool)
            .await?,
    )
}
