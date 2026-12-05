//! Project milestones / releases (#241).

use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{
    CreateMilestone, EffectiveMilestone, Milestone, MilestoneReport, TestRun, UpdateMilestone,
    MILESTONE_COLS,
};

const NAME_UNIQUE: &str = "milestones_project_id_name_key";

fn map_name_conflict(err: sqlx::Error) -> AppError {
    match &err {
        sqlx::Error::Database(db) if db.constraint() == Some(NAME_UNIQUE) => {
            AppError::Conflict("a milestone with this name already exists".into())
        }
        _ => err.into(),
    }
}

fn normalize_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }
    Ok(name.to_string())
}

fn normalize_kind(kind: &str) -> AppResult<String> {
    match kind.trim() {
        "milestone" | "release" => Ok(kind.trim().to_string()),
        _ => Err(AppError::BadRequest(
            "kind must be 'milestone' or 'release'".into(),
        )),
    }
}

fn normalize_status(status: &str) -> AppResult<String> {
    match status.trim() {
        "open" | "closed" => Ok(status.trim().to_string()),
        _ => Err(AppError::BadRequest(
            "status must be 'open' or 'closed'".into(),
        )),
    }
}

pub async fn list_milestones(pool: &sqlx::PgPool, project_id: Uuid) -> AppResult<Vec<Milestone>> {
    let rows = sqlx::query_as::<_, Milestone>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {MILESTONE_COLS}
           FROM milestones WHERE project_id = $1
           ORDER BY
             CASE status WHEN 'open' THEN 0 ELSE 1 END,
             COALESCE(end_date, start_date, (created_at AT TIME ZONE 'UTC')::date) DESC NULLS LAST,
             name"#
    )))
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn create_milestone(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    body: &CreateMilestone,
) -> AppResult<Milestone> {
    let name = normalize_name(&body.name)?;
    let kind = normalize_kind(&body.kind)?;
    let status = normalize_status(&body.status)?;
    let row = sqlx::query_as::<_, Milestone>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO milestones
             (project_id, name, description, kind, status, start_date, end_date)
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           RETURNING {MILESTONE_COLS}"#
    )))
    .bind(project_id)
    .bind(&name)
    .bind(body.description.trim())
    .bind(&kind)
    .bind(&status)
    .bind(body.start_date)
    .bind(body.end_date)
    .fetch_one(pool)
    .await
    .map_err(map_name_conflict)?;
    Ok(row)
}

pub async fn get_milestone(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    milestone_id: Uuid,
) -> AppResult<Milestone> {
    sqlx::query_as::<_, Milestone>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {MILESTONE_COLS}
           FROM milestones WHERE project_id = $1 AND id = $2"#
    )))
    .bind(project_id)
    .bind(milestone_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("milestone".into()))
}

/// Ensure `milestone_id` belongs to `project_id` (or is None).
pub async fn ensure_milestone_in_project(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    milestone_id: Option<Uuid>,
) -> AppResult<()> {
    let Some(id) = milestone_id else {
        return Ok(());
    };
    let ok: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(
             SELECT 1 FROM milestones WHERE id = $1 AND project_id = $2
           )"#,
    )
    .bind(id)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    if !ok {
        return Err(AppError::BadRequest(
            "milestone_id does not belong to this project".into(),
        ));
    }
    Ok(())
}

/// Milestone derived from iteration→campaign or plan (excludes the run's explicit id).
async fn derived_milestone_id(
    pool: &sqlx::PgPool,
    plan_id: Option<Uuid>,
    iteration_id: Option<Uuid>,
) -> AppResult<Option<(Uuid, &'static str)>> {
    if let Some(it) = iteration_id {
        let campaign_ms: Option<Uuid> = sqlx::query_scalar(
            r#"SELECT c.milestone_id
               FROM iterations i
               INNER JOIN campaigns c ON c.id = i.campaign_id
               WHERE i.id = $1"#,
        )
        .bind(it)
        .fetch_optional(pool)
        .await?
        .flatten();
        if let Some(id) = campaign_ms {
            return Ok(Some((id, "campaign")));
        }
    }
    if let Some(pid) = plan_id {
        let plan_ms: Option<Uuid> =
            sqlx::query_scalar(r#"SELECT milestone_id FROM test_plans WHERE id = $1"#)
                .bind(pid)
                .fetch_optional(pool)
                .await?
                .flatten();
        if let Some(id) = plan_ms {
            return Ok(Some((id, "plan")));
        }
    }
    Ok(None)
}

/// Reject writes where explicit `milestone_id` disagrees with campaign/plan derivation (#654).
pub async fn ensure_milestone_compatible(
    pool: &sqlx::PgPool,
    plan_id: Option<Uuid>,
    iteration_id: Option<Uuid>,
    explicit: Option<Uuid>,
) -> AppResult<()> {
    let Some(exp) = explicit else {
        return Ok(());
    };
    let Some((der, _)) = derived_milestone_id(pool, plan_id, iteration_id).await? else {
        return Ok(());
    };
    if exp != der {
        return Err(AppError::BadRequest(
            "milestone_id conflicts with the plan or campaign milestone".into(),
        ));
    }
    Ok(())
}

/// Effective milestone: campaign (via iteration) → plan → run explicit (#654).
pub async fn resolve_effective_milestone(
    pool: &sqlx::PgPool,
    run: &TestRun,
) -> AppResult<(Option<EffectiveMilestone>, bool)> {
    let derived = derived_milestone_id(pool, run.plan_id, run.iteration_id).await?;
    let conflict = match (run.milestone_id, derived.as_ref().map(|(id, _)| *id)) {
        (Some(exp), Some(der)) if exp != der => true,
        _ => false,
    };
    let chosen = if let Some((id, source)) = derived {
        Some((id, source))
    } else if let Some(id) = run.milestone_id {
        Some((id, "run"))
    } else {
        None
    };
    let Some((id, source)) = chosen else {
        return Ok((None, conflict));
    };
    let name: String = sqlx::query_scalar(r#"SELECT name FROM milestones WHERE id = $1"#)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .unwrap_or_else(|| id.to_string());
    Ok((
        Some(EffectiveMilestone {
            id,
            name,
            source: source.to_string(),
        }),
        conflict,
    ))
}

pub async fn update_milestone(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    milestone_id: Uuid,
    body: &UpdateMilestone,
) -> AppResult<Milestone> {
    let current = get_milestone(pool, project_id, milestone_id).await?;
    let name = match &body.name {
        Some(n) => normalize_name(n)?,
        None => current.name.clone(),
    };
    let description = body
        .description
        .as_deref()
        .map(str::trim)
        .unwrap_or(current.description.as_str());
    let kind = match &body.kind {
        Some(k) => normalize_kind(k)?,
        None => current.kind.clone(),
    };
    let status = match &body.status {
        Some(s) => normalize_status(s)?,
        None => current.status.clone(),
    };
    let start_date = match &body.start_date {
        Some(v) => *v,
        None => current.start_date,
    };
    let end_date = match &body.end_date {
        Some(v) => *v,
        None => current.end_date,
    };

    let row = sqlx::query_as::<_, Milestone>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE milestones
           SET name = $3, description = $4, kind = $5, status = $6,
               start_date = $7, end_date = $8, updated_at = NOW()
           WHERE project_id = $1 AND id = $2
           RETURNING {MILESTONE_COLS}"#
    )))
    .bind(project_id)
    .bind(milestone_id)
    .bind(&name)
    .bind(description)
    .bind(&kind)
    .bind(&status)
    .bind(start_date)
    .bind(end_date)
    .fetch_one(pool)
    .await
    .map_err(map_name_conflict)?;
    Ok(row)
}

pub async fn delete_milestone(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    milestone_id: Uuid,
) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM milestones WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(milestone_id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("milestone".into()));
    }
    Ok(())
}

pub async fn milestone_report(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    milestone_id: Uuid,
) -> AppResult<MilestoneReport> {
    let milestone = get_milestone(pool, project_id, milestone_id).await?;

    let plan_count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM test_plans
           WHERE project_id = $1 AND milestone_id = $2"#,
    )
    .bind(project_id)
    .bind(milestone_id)
    .fetch_one(pool)
    .await?;

    let campaign_count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM campaigns
           WHERE project_id = $1 AND milestone_id = $2"#,
    )
    .bind(project_id)
    .bind(milestone_id)
    .fetch_one(pool)
    .await?;

    let run_row = sqlx::query(
        r#"SELECT
             COUNT(*)::bigint AS run_count,
             COUNT(*) FILTER (WHERE lower(status) IN ('passed', 'pass', 'completed', 'closed')
               AND fail_count = 0 AND pass_count > 0)::bigint AS runs_passed,
             COUNT(*) FILTER (WHERE fail_count > 0 OR lower(status) IN ('failed', 'fail'))::bigint AS runs_failed
           FROM test_runs
           WHERE project_id = $1 AND milestone_id = $2"#,
    )
    .bind(project_id)
    .bind(milestone_id)
    .fetch_one(pool)
    .await?;

    use sqlx::Row;
    let run_count: i64 = run_row.get("run_count");
    let runs_passed: i64 = run_row.get("runs_passed");
    let runs_failed: i64 = run_row.get("runs_failed");
    let runs_other = (run_count - runs_passed - runs_failed).max(0);

    let item_row = sqlx::query(
        r#"SELECT
             COUNT(*)::bigint AS items_total,
             COUNT(*) FILTER (WHERE lower(ri.status) IN ('passed', 'pass'))::bigint AS items_passed,
             COUNT(*) FILTER (WHERE lower(ri.status) IN ('failed', 'fail'))::bigint AS items_failed,
             COUNT(*) FILTER (WHERE lower(ri.status) = 'blocked')::bigint AS items_blocked,
             COUNT(*) FILTER (WHERE lower(ri.status) IN ('skipped', 'skip'))::bigint AS items_skipped,
             COUNT(*) FILTER (WHERE lower(ri.status) IN ('untested', 'ready', '')
               OR ri.status IS NULL)::bigint AS items_untested
           FROM run_items ri
           INNER JOIN test_runs r ON r.id = ri.run_id
           WHERE r.project_id = $1 AND r.milestone_id = $2"#,
    )
    .bind(project_id)
    .bind(milestone_id)
    .fetch_one(pool)
    .await?;

    Ok(MilestoneReport {
        milestone,
        plan_count,
        campaign_count,
        run_count,
        runs_passed,
        runs_failed,
        runs_other,
        items_total: item_row.get("items_total"),
        items_passed: item_row.get("items_passed"),
        items_failed: item_row.get("items_failed"),
        items_blocked: item_row.get("items_blocked"),
        items_skipped: item_row.get("items_skipped"),
        items_untested: item_row.get("items_untested"),
    })
}
