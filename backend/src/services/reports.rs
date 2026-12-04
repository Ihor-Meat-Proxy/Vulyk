use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{
    FlakyCase, FlakyHistoryEntry, FlakyReport, PassFailTrends, ProjectDashboard,
    RequirementCoverageReport, RequirementCoverageRow, RunSummaryReport, StatusCounts, TrendPoint,
    BROKEN, FAILED, PASSED, SKIPPED, UNKNOWN,
};

#[derive(sqlx::FromRow)]
pub struct CountRow {
    pub status: String,
    pub count: i64,
}

pub fn empty_counts() -> StatusCounts {
    StatusCounts {
        total: 0,
        passed: 0,
        failed: 0,
        skipped: 0,
        blocked: 0,
        error: 0,
        untested: 0,
        retest: 0,
        other: 0,
    }
}

pub fn accumulate(counts: &mut StatusCounts, status: &str, n: i64) {
    counts.total += n;
    match status.to_ascii_lowercase().as_str() {
        "passed" => counts.passed += n,
        "failed" => counts.failed += n,
        "skipped" => counts.skipped += n,
        "blocked" => counts.blocked += n,
        // Legacy; new ingest maps JUnit error → Failed.
        "error" => counts.error += n,
        "untested" => counts.untested += n,
        "retest" => counts.retest += n,
        _ => counts.other += n,
    }
}

pub fn from_rows(rows: &[CountRow]) -> StatusCounts {
    let mut counts = empty_counts();
    for row in rows {
        accumulate(&mut counts, &row.status, row.count);
    }
    counts
}

pub async fn run_summary(
    pool: &PgPool,
    project_id: Uuid,
    run_id: Uuid,
) -> AppResult<RunSummaryReport> {
    let run = sqlx::query_as::<
        _,
        (
            Uuid,
            Uuid,
            String,
            String,
            Option<chrono::DateTime<chrono::Utc>>,
            Option<chrono::DateTime<chrono::Utc>>,
        ),
    >(
        r#"SELECT id, project_id, name, status, started_at, finished_at
           FROM test_runs WHERE id = $1 AND project_id = $2"#,
    )
    .bind(run_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("run {run_id}")))?;

    // Status bars use run_items (one status per case) — same SoT as Run detail
    // progress and denormalized test_runs.*_count. Flaky/history still use
    // append-only test_results elsewhere.
    let counts = crate::services::runs::compute_run_status_counts(pool, run_id)
        .await?
        .to_status_counts();

    let pass_rate = counts.pass_rate();
    Ok(RunSummaryReport {
        run_id: run.0,
        project_id: run.1,
        name: run.2,
        status: run.3,
        started_at: run.4,
        finished_at: run.5,
        counts,
        pass_rate,
    })
}

pub async fn pass_fail_trends(
    pool: &PgPool,
    project_id: Uuid,
    granularity: &str,
    limit: i64,
) -> AppResult<PassFailTrends> {
    let limit = limit.clamp(1, 100);
    let mut points = Vec::new();

    if granularity == "day" {
        #[derive(sqlx::FromRow)]
        struct DayRow {
            bucket: chrono::NaiveDate,
            status: String,
            count: i64,
        }
        let rows = sqlx::query_as::<_, DayRow>(
            r#"SELECT (COALESCE(r.executed_at, r.created_at) AT TIME ZONE 'UTC')::date AS bucket,
                      r.status,
                      COUNT(*)::bigint AS count
               FROM test_results r
               JOIN test_runs tr ON tr.id = r.run_id
               WHERE tr.project_id = $1
               GROUP BY 1, 2
               ORDER BY 1 DESC
               LIMIT 500"#,
        )
        .bind(project_id)
        .fetch_all(pool)
        .await?;

        use std::collections::BTreeMap;
        let mut by_day: BTreeMap<chrono::NaiveDate, StatusCounts> = BTreeMap::new();
        for row in rows {
            let entry = by_day.entry(row.bucket).or_insert_with(empty_counts);
            accumulate(entry, &row.status, row.count);
        }
        for (day, counts) in by_day.into_iter().rev().take(limit as usize) {
            let pass_rate = counts.pass_rate();
            points.push(TrendPoint {
                bucket: day.to_string(),
                run_id: None,
                run_name: None,
                counts,
                pass_rate,
            });
        }
        points.reverse();
    } else {
        let runs = sqlx::query_as::<_, (Uuid, String, chrono::DateTime<chrono::Utc>)>(
            r#"SELECT id, name, created_at FROM test_runs
               WHERE project_id = $1
               ORDER BY created_at DESC
               LIMIT $2"#,
        )
        .bind(project_id)
        .bind(limit)
        .fetch_all(pool)
        .await?;

        for (run_id, name, created_at) in runs.into_iter().rev() {
            let summary = run_summary(pool, project_id, run_id).await?;
            points.push(TrendPoint {
                bucket: created_at.date_naive().to_string(),
                run_id: Some(run_id),
                run_name: Some(name),
                counts: summary.counts,
                pass_rate: summary.pass_rate,
            });
        }
    }

    Ok(PassFailTrends {
        project_id,
        granularity: granularity.to_string(),
        points,
    })
}

pub async fn requirement_coverage(
    pool: &PgPool,
    project_id: Uuid,
) -> AppResult<RequirementCoverageReport> {
    #[derive(sqlx::FromRow)]
    struct CovRow {
        requirement_id: Uuid,
        external_key: Option<String>,
        title: String,
        source: String,
        linked_cases: i64,
        cases_with_results: i64,
        cases_passed: i64,
        cases_failed: i64,
    }

    let rows = sqlx::query_as::<_, CovRow>(
        r#"
        WITH linked AS (
            SELECT r.id AS requirement_id,
                   r.external_key,
                   r.title,
                   r.source,
                   cr.case_id
            FROM requirements r
            LEFT JOIN case_requirements cr ON cr.requirement_id = r.id
            WHERE r.project_id = $1
        ),
        latest AS (
            SELECT DISTINCT ON (tr.case_id)
                   tr.case_id,
                   tr.status
            FROM test_results tr
            JOIN test_runs run ON run.id = tr.run_id
            WHERE run.project_id = $1 AND tr.case_id IS NOT NULL
            ORDER BY tr.case_id, tr.executed_at DESC, tr.created_at DESC
        )
        SELECT linked.requirement_id,
               linked.external_key,
               linked.title,
               linked.source,
               COUNT(DISTINCT linked.case_id) FILTER (WHERE linked.case_id IS NOT NULL)::bigint AS linked_cases,
               COUNT(DISTINCT linked.case_id) FILTER (WHERE latest.status IS NOT NULL)::bigint AS cases_with_results,
               COUNT(DISTINCT linked.case_id) FILTER (WHERE latest.status = 'Passed')::bigint AS cases_passed,
               COUNT(DISTINCT linked.case_id) FILTER (
                   WHERE latest.status IN ('Failed', 'failed', 'error')
               )::bigint AS cases_failed
        FROM linked
        LEFT JOIN latest ON latest.case_id = linked.case_id
        GROUP BY linked.requirement_id, linked.external_key, linked.title, linked.source
        ORDER BY linked.title
        "#,
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let total_requirements = rows.len() as i64;
    let mut covered = 0i64;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        if row.linked_cases > 0 {
            covered += 1;
        }
        let coverage_percent =
            requirement_link_coverage_percent(row.linked_cases, row.cases_with_results);
        let decided = row.cases_passed + row.cases_failed;
        let pass_percent = if decided == 0 {
            0.0
        } else {
            (row.cases_passed as f64) / (decided as f64) * 100.0
        };
        out.push(RequirementCoverageRow {
            requirement_id: row.requirement_id,
            external_key: row.external_key,
            title: row.title,
            source: row.source,
            linked_cases: row.linked_cases,
            cases_with_results: row.cases_with_results,
            cases_passed: row.cases_passed,
            cases_failed: row.cases_failed,
            coverage_percent,
            pass_percent,
        });
    }

    let coverage_percent = if total_requirements == 0 {
        0.0
    } else {
        (covered as f64) / (total_requirements as f64) * 100.0
    };

    Ok(RequirementCoverageReport {
        project_id,
        total_requirements,
        covered_requirements: covered,
        coverage_percent,
        rows: out,
    })
}

/// Normalize a result/attempt status for flaky scoring (#319).
fn flaky_norm_status(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pass" | "passed" | "success" | "successful" | "ok" => PASSED.into(),
        "fail" | "failed" | "failure" => FAILED.into(),
        "broken" | "error" | "errored" => BROKEN.into(),
        "skip" | "skipped" | "ignored" | "pending" => SKIPPED.into(),
        "unknown" | "other" | "" => UNKNOWN.into(),
        other => {
            // Keep PascalCase knowns.
            for s in [PASSED, FAILED, BROKEN, SKIPPED, UNKNOWN] {
                if s.eq_ignore_ascii_case(other) {
                    return s.into();
                }
            }
            UNKNOWN.into()
        }
    }
}

fn is_significant(status: &str) -> bool {
    matches!(status, PASSED | FAILED | BROKEN)
}

/// Transition vs the most recent previous significant status.
fn transition_marker(current: &str, previous_significant: Option<&str>) -> Option<String> {
    if !is_significant(current) {
        return None;
    }
    let Some(prev) = previous_significant else {
        return Some("new".into());
    };
    if current == FAILED && prev != FAILED {
        return Some("new_failed".into());
    }
    if current == BROKEN && prev != BROKEN {
        return Some("new_broken".into());
    }
    if current == PASSED && prev != PASSED {
        return Some("fixed".into());
    }
    None
}

/// History-rule flake: current failed/broken AND within the previous 5
/// significant runs (newest first) there is a Passed more recent than a Failed.
fn history_flaky_marker(current: &str, older_significant: &[&str]) -> bool {
    if current != FAILED && current != BROKEN {
        return false;
    }
    let window: Vec<&str> = older_significant.iter().copied().take(5).collect();
    let mut saw_passed = false;
    for s in &window {
        if *s == PASSED {
            saw_passed = true;
        } else if *s == FAILED && saw_passed {
            return true;
        }
    }
    false
}

/// Instability score over significant statuses (newest first).
/// 0.0 = stable, 1.0 = unstable. See `docs/dev/flaky-scoring.md`.
pub fn instability_score(significant_newest_first: &[String]) -> f64 {
    if significant_newest_first.len() < 2 {
        return 0.0;
    }
    // Work oldest→newest for streak / change counting.
    let seq: Vec<&str> = significant_newest_first
        .iter()
        .rev()
        .map(String::as_str)
        .collect();
    // Last streak of up to 5 identical statuses at the end of the oldest prefix…
    // Spec: find the last streak of 5 identical statuses; count status changes after it.
    let mut streak_end = 0usize; // index after the streak (in oldest→newest)
    let mut i = 0usize;
    while i < seq.len() {
        let mut j = i + 1;
        while j < seq.len() && seq[j] == seq[i] {
            j += 1;
        }
        if j - i >= 5 {
            streak_end = j;
        }
        i = j;
    }
    let after = &seq[streak_end..];
    if after.len() < 2 {
        return 0.0;
    }
    // Single fail-then-recover (passed→failed→passed) counts as stable.
    if after.len() == 3 && after[0] == PASSED && after[1] == FAILED && after[2] == PASSED {
        return 0.0;
    }
    let mut changes = 0i64;
    for w in after.windows(2) {
        if w[0] != w[1] {
            changes += 1;
        }
    }
    if changes <= 1 {
        0.0
    } else {
        1.0
    }
}

pub async fn flaky_cases(
    pool: &PgPool,
    project_id: Uuid,
    lookback_runs: i64,
    limit: i64,
) -> AppResult<FlakyReport> {
    let lookback_runs = lookback_runs.clamp(2, 100);
    let limit = limit.clamp(1, 200);

    #[derive(sqlx::FromRow)]
    struct RawRow {
        result_id: Uuid,
        case_id: Uuid,
        case_key: String,
        title: String,
        identity_key: String,
        run_id: Uuid,
        status: String,
        message: String,
        executed_at: DateTime<Utc>,
        duration_ms: Option<i32>,
        flaky_marker: bool,
        attempt_count: i64,
        distinct_attempt_statuses: i64,
    }

    // Latest result per (case, identity, run) inside the lookback window.
    let rows = sqlx::query_as::<_, RawRow>(
        r#"
        WITH recent_runs AS (
            SELECT id
            FROM test_runs
            WHERE project_id = $1
            ORDER BY created_at DESC
            LIMIT $2
        ),
        ranked AS (
            SELECT tr.id AS result_id,
                   tr.case_id,
                   tc.key AS case_key,
                   tc.title,
                   COALESCE(NULLIF(btrim(tr.identity_key), ''), tr.case_id::text) AS identity_key,
                   tr.run_id,
                   tr.status,
                   tr.message,
                   tr.executed_at,
                   tr.duration_ms,
                   tr.flaky_marker,
                   ROW_NUMBER() OVER (
                       PARTITION BY tr.case_id,
                                    COALESCE(NULLIF(btrim(tr.identity_key), ''), tr.case_id::text),
                                    tr.run_id
                       ORDER BY tr.executed_at DESC, tr.created_at DESC
                   ) AS rn
            FROM test_results tr
            JOIN recent_runs rr ON rr.id = tr.run_id
            JOIN test_cases tc ON tc.id = tr.case_id
            WHERE tr.case_id IS NOT NULL
        )
        SELECT r.result_id, r.case_id, r.case_key, r.title, r.identity_key, r.run_id,
               r.status, r.message, r.executed_at, r.duration_ms, r.flaky_marker,
               COALESCE((SELECT COUNT(*)::bigint FROM result_attempts ra WHERE ra.result_id = r.result_id), 1) AS attempt_count,
               COALESCE((SELECT COUNT(DISTINCT ra.status)::bigint FROM result_attempts ra WHERE ra.result_id = r.result_id), 1) AS distinct_attempt_statuses
        FROM ranked r
        WHERE r.rn = 1
        ORDER BY r.case_id, r.identity_key, r.executed_at DESC
        "#,
    )
    .bind(project_id)
    .bind(lookback_runs)
    .fetch_all(pool)
    .await?;

    #[derive(Default)]
    struct Agg {
        case_id: Uuid,
        case_key: String,
        title: String,
        identity_key: String,
        history: Vec<FlakyHistoryEntry>,
        significant: Vec<String>, // newest first
    }

    let mut by_key: HashMap<(Uuid, String), Agg> = HashMap::new();
    let mut runs_with_flake: std::collections::HashSet<Uuid> = std::collections::HashSet::new();
    let mut lookback_run_ids: std::collections::HashSet<Uuid> = std::collections::HashSet::new();

    for row in rows {
        lookback_run_ids.insert(row.run_id);
        let status = flaky_norm_status(&row.status);
        let retries_count = (row.attempt_count.saturating_sub(1)).max(0) as i32;
        let retries_status_change = row.attempt_count > 1 && row.distinct_attempt_statuses > 1;
        let key = (row.case_id, row.identity_key.clone());
        let agg = by_key.entry(key).or_insert_with(|| Agg {
            case_id: row.case_id,
            case_key: row.case_key.clone(),
            title: row.title.clone(),
            identity_key: row.identity_key.clone(),
            history: Vec::new(),
            significant: Vec::new(),
        });
        // Rows arrive newest-first per identity; keep that order.
        let prev_sig = agg.significant.first().map(String::as_str);
        // For transition, previous = next older significant → computed after full history.
        agg.history.push(FlakyHistoryEntry {
            run_id: row.run_id,
            result_id: row.result_id,
            status: status.clone(),
            message: row.message,
            executed_at: row.executed_at,
            duration_ms: row.duration_ms,
            retries_count,
            retries_status_change,
            flaky_marker: row.flaky_marker,
            transition: None, // filled below
        });
        let _ = prev_sig;
        if is_significant(&status) {
            agg.significant.push(status);
        }
    }

    // Fill transitions (newest first): previous significant = next older in the list.
    for agg in by_key.values_mut() {
        let mut prev: Option<String> = None;
        // Walk oldest→newest to know previous, then assign onto history entries.
        let mut transitions: Vec<Option<String>> = Vec::with_capacity(agg.history.len());
        for entry in agg.history.iter().rev() {
            let cur = entry.status.as_str();
            let t = if is_significant(cur) {
                let marker = transition_marker(cur, prev.as_deref());
                prev = Some(cur.to_string());
                marker
            } else {
                None
            };
            transitions.push(t);
        }
        transitions.reverse();
        for (entry, t) in agg.history.iter_mut().zip(transitions) {
            entry.transition = t;
        }
    }

    let mut cases: Vec<FlakyCase> = Vec::new();
    for agg in by_key.into_values() {
        let runs_seen = agg.history.len() as i64;
        let passes = agg.history.iter().filter(|h| h.status == PASSED).count() as i64;
        let failures = agg.history.iter().filter(|h| h.status == FAILED).count() as i64;
        let broken = agg.history.iter().filter(|h| h.status == BROKEN).count() as i64;
        let retries = agg
            .history
            .iter()
            .filter(|h| h.retries_status_change)
            .count() as i64;

        let mut reasons = Vec::new();
        let cross_run = passes > 0 && (failures > 0 || broken > 0);
        if cross_run {
            reasons.push("cross_run".into());
        }
        let in_run_retry = agg.history.iter().any(|h| h.retries_status_change);
        if in_run_retry {
            reasons.push("in_run_retry".into());
        }
        let ingest_marker = agg.history.iter().any(|h| h.flaky_marker);
        if ingest_marker {
            reasons.push("ingest_marker".into());
        }
        // History rule on the newest significant status.
        let history_rule = {
            let sig: Vec<&str> = agg.significant.iter().map(String::as_str).collect();
            if let Some(current) = sig.first().copied() {
                let older = &sig[1..];
                history_flaky_marker(current, older)
            } else {
                false
            }
        };
        if history_rule {
            reasons.push("history_rule".into());
        }

        if reasons.is_empty() {
            continue;
        }

        for h in &agg.history {
            if h.retries_status_change || h.flaky_marker || cross_run {
                runs_with_flake.insert(h.run_id);
            }
        }

        // Legacy flake_score: min(passes, failures_or_broken) / runs_seen.
        // In-run-only flakes get a synthetic failure so score > 0.
        let fail_like = failures + broken;
        let score_failures = if fail_like == 0 && in_run_retry {
            retries.max(1)
        } else {
            fail_like
        };
        let flake_score = if runs_seen == 0 {
            0.0
        } else {
            (passes.min(score_failures) as f64) / (runs_seen as f64)
        };

        let mut first_flaky_at = None;
        let mut last_flaky_at = None;
        for h in agg.history.iter().rev() {
            let marked = h.flaky_marker
                || h.retries_status_change
                || (h.status == FAILED || h.status == BROKEN);
            if marked && (cross_run || in_run_retry || ingest_marker || history_rule) {
                if first_flaky_at.is_none() {
                    first_flaky_at = Some(h.executed_at);
                }
                last_flaky_at = Some(h.executed_at);
            }
        }

        let history: Vec<FlakyHistoryEntry> = agg.history.into_iter().take(20).collect();
        let last_statuses: Vec<String> =
            history.iter().map(|h| h.status.clone()).take(10).collect();

        cases.push(FlakyCase {
            case_id: agg.case_id,
            case_key: agg.case_key,
            title: agg.title,
            identity_key: agg.identity_key,
            runs_seen,
            passes,
            failures,
            broken,
            retries,
            flake_score,
            instability_score: instability_score(&agg.significant),
            last_statuses,
            history,
            first_flaky_at,
            last_flaky_at,
            reasons,
            lifetime_passed: 0,
            lifetime_failed: 0,
            lifetime_broken: 0,
            lifetime_skipped: 0,
            lifetime_unknown: 0,
            lifetime_total: 0,
        });
    }

    // Lifetime counts for flaky identities only (bounded by limit after sort).
    cases.sort_by(|a, b| {
        b.flake_score
            .partial_cmp(&a.flake_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.runs_seen.cmp(&a.runs_seen))
    });
    cases.truncate(limit as usize);

    if !cases.is_empty() {
        let case_ids: Vec<Uuid> = cases.iter().map(|c| c.case_id).collect();
        let identity_keys: Vec<String> = cases.iter().map(|c| c.identity_key.clone()).collect();
        #[derive(sqlx::FromRow)]
        struct LifeRow {
            case_id: Uuid,
            identity_key: String,
            status: String,
            n: i64,
        }
        let life = sqlx::query_as::<_, LifeRow>(
            r#"
            SELECT case_id,
                   COALESCE(NULLIF(btrim(identity_key), ''), case_id::text) AS identity_key,
                   status,
                   COUNT(*)::bigint AS n
            FROM test_results
            WHERE case_id = ANY($1)
              AND COALESCE(NULLIF(btrim(identity_key), ''), case_id::text) = ANY($2)
            GROUP BY case_id, COALESCE(NULLIF(btrim(identity_key), ''), case_id::text), status
            "#,
        )
        .bind(&case_ids)
        .bind(&identity_keys)
        .fetch_all(pool)
        .await?;

        #[derive(Default)]
        struct LifeCounts {
            passed: i64,
            failed: i64,
            broken: i64,
            skipped: i64,
            unknown: i64,
            total: i64,
        }
        let mut counts: HashMap<(Uuid, String), LifeCounts> = HashMap::new();
        for row in life {
            let e = counts.entry((row.case_id, row.identity_key)).or_default();
            let st = flaky_norm_status(&row.status);
            e.total += row.n;
            match st.as_str() {
                PASSED => e.passed += row.n,
                FAILED => e.failed += row.n,
                BROKEN => e.broken += row.n,
                SKIPPED => e.skipped += row.n,
                _ => e.unknown += row.n,
            }
        }
        for c in &mut cases {
            if let Some(e) = counts.get(&(c.case_id, c.identity_key.clone())) {
                c.lifetime_passed = e.passed;
                c.lifetime_failed = e.failed;
                c.lifetime_broken = e.broken;
                c.lifetime_skipped = e.skipped;
                c.lifetime_unknown = e.unknown;
                c.lifetime_total = e.total;
            }
        }
    }

    let flake_rate = if lookback_run_ids.is_empty() {
        0.0
    } else {
        runs_with_flake.len() as f64 / lookback_run_ids.len() as f64
    };

    Ok(FlakyReport {
        project_id,
        lookback_runs,
        cases,
        flake_rate,
    })
}

pub async fn project_dashboard(pool: &PgPool, project_id: Uuid) -> AppResult<ProjectDashboard> {
    let project = sqlx::query_as::<_, (Uuid, String, String)>(
        r#"SELECT id, key, name FROM projects WHERE id = $1"#,
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("project {project_id}")))?;

    let total_cases: (i64,) =
        sqlx::query_as(r#"SELECT COUNT(*)::bigint FROM test_cases WHERE project_id = $1"#)
            .bind(project_id)
            .fetch_one(pool)
            .await?;
    let total_runs: (i64,) =
        sqlx::query_as(r#"SELECT COUNT(*)::bigint FROM test_runs WHERE project_id = $1"#)
            .bind(project_id)
            .fetch_one(pool)
            .await?;
    let total_requirements: (i64,) =
        sqlx::query_as(r#"SELECT COUNT(*)::bigint FROM requirements WHERE project_id = $1"#)
            .bind(project_id)
            .fetch_one(pool)
            .await?;

    let recent_ids: Vec<(Uuid,)> = sqlx::query_as(
        r#"SELECT id FROM test_runs WHERE project_id = $1 ORDER BY created_at DESC LIMIT 5"#,
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let mut recent_run_summaries = Vec::new();
    for (id,) in recent_ids {
        recent_run_summaries.push(run_summary(pool, project_id, id).await?);
    }

    let trends = pass_fail_trends(pool, project_id, "run", 10).await?;
    let coverage = requirement_coverage(pool, project_id).await?;
    let flaky = flaky_cases(pool, project_id, 20, 20).await?;

    Ok(ProjectDashboard {
        project_id: project.0,
        project_key: project.1,
        project_name: project.2,
        total_cases: total_cases.0,
        total_runs: total_runs.0,
        total_requirements: total_requirements.0,
        recent_run_summaries,
        trends,
        coverage,
        flaky,
    })
}

/// Build a CSV export for the selected report kind.
pub fn dashboard_to_csv(dash: &ProjectDashboard) -> String {
    let mut out = String::from("section,metric,value\n");
    out.push_str(&format!("project,key,{}\n", csv_escape(&dash.project_key)));
    out.push_str(&format!(
        "project,name,{}\n",
        csv_escape(&dash.project_name)
    ));
    out.push_str(&format!("project,total_cases,{}\n", dash.total_cases));
    out.push_str(&format!("project,total_runs,{}\n", dash.total_runs));
    out.push_str(&format!(
        "project,total_requirements,{}\n",
        dash.total_requirements
    ));
    out.push_str(&format!(
        "coverage,percent,{:.2}\n",
        dash.coverage.coverage_percent
    ));
    out.push_str("run_id,name,status,passed,failed,pass_rate\n");
    for s in &dash.recent_run_summaries {
        out.push_str(&format!(
            "{},{},{},{},{},{:.2}\n",
            s.run_id,
            csv_escape(&s.name),
            csv_escape(&s.status),
            s.counts.passed,
            s.counts.failed,
            s.pass_rate
        ));
    }
    out.push_str("requirement_id,title,linked_cases,cases_passed,cases_failed,pass_percent\n");
    for r in &dash.coverage.rows {
        out.push_str(&format!(
            "{},{},{},{},{},{:.2}\n",
            r.requirement_id,
            csv_escape(&r.title),
            r.linked_cases,
            r.cases_passed,
            r.cases_failed,
            r.pass_percent
        ));
    }
    out.push_str(
        "case_key,title,identity_key,runs_seen,passes,failures,broken,retries,flake_score,instability_score\n",
    );
    for f in &dash.flaky.cases {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{:.3},{:.1}\n",
            csv_escape(&f.case_key),
            csv_escape(&f.title),
            csv_escape(&f.identity_key),
            f.runs_seen,
            f.passes,
            f.failures,
            f.broken,
            f.retries,
            f.flake_score,
            f.instability_score
        ));
    }
    out
}

pub fn coverage_to_csv(report: &RequirementCoverageReport) -> String {
    let mut out = String::from(
        "requirement_id,external_key,title,source,linked_cases,cases_with_results,cases_passed,cases_failed,coverage_percent,pass_percent\n",
    );
    for r in &report.rows {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{:.2},{:.2}\n",
            r.requirement_id,
            csv_escape(r.external_key.as_deref().unwrap_or("")),
            csv_escape(&r.title),
            csv_escape(&r.source),
            r.linked_cases,
            r.cases_with_results,
            r.cases_passed,
            r.cases_failed,
            r.coverage_percent,
            r.pass_percent
        ));
    }
    out
}

pub fn trends_to_csv(report: &PassFailTrends) -> String {
    let mut out = String::from("bucket,run_id,run_name,passed,failed,skipped,pass_rate\n");
    for p in &report.points {
        out.push_str(&format!(
            "{},{},{},{},{},{},{:.2}\n",
            csv_escape(&p.bucket),
            p.run_id.map(|id| id.to_string()).unwrap_or_default(),
            csv_escape(p.run_name.as_deref().unwrap_or("")),
            p.counts.passed,
            p.counts.failed,
            p.counts.skipped,
            p.pass_rate
        ));
    }
    out
}

pub fn flaky_to_csv(report: &FlakyReport) -> String {
    let mut out = String::from(
        "case_id,case_key,title,runs_seen,passes,failures,flake_score,last_statuses\n",
    );
    for f in &report.cases {
        out.push_str(&format!(
            "{},{},{},{},{},{},{:.3},{}\n",
            f.case_id,
            csv_escape(&f.case_key),
            csv_escape(&f.title),
            f.runs_seen,
            f.passes,
            f.failures,
            f.flake_score,
            csv_escape(&f.last_statuses.join("|"))
        ));
    }
    out
}

pub fn run_summary_to_csv(s: &RunSummaryReport) -> String {
    format!(
        "run_id,name,status,total,passed,failed,skipped,blocked,error,pass_rate\n{},{},{},{},{},{},{},{},{},{:.2}\n",
        s.run_id,
        csv_escape(&s.name),
        csv_escape(&s.status),
        s.counts.total,
        s.counts.passed,
        s.counts.failed,
        s.counts.skipped,
        s.counts.blocked,
        s.counts.error,
        s.pass_rate
    )
}

/// Minimal single-page PDF with report title + body lines (no external crate).
pub fn text_report_to_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    let mut content = String::from("BT /F1 14 Tf 50 780 Td (");
    content.push_str(&pdf_escape(title));
    content.push_str(") Tj 0 -24 Td /F1 10 Tf ");
    for (i, line) in lines.iter().take(60).enumerate() {
        if i > 0 {
            content.push_str("0 -14 Td ");
        }
        content.push('(');
        content.push_str(&pdf_escape(line));
        content.push_str(") Tj ");
    }
    content.push_str("ET");

    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{}\nendstream", content.len(), content),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];

    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, obj));
    }
    let xref_at = pdf.len();
    pdf.push_str(&format!("xref\n0 {}\n", objects.len() + 1));
    pdf.push_str("0000000000 65535 f \n");
    for off in offsets {
        pdf.push_str(&format!("{off:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
        objects.len() + 1,
        xref_at
    ));
    pdf.into_bytes()
}

pub fn dashboard_pdf_lines(dash: &ProjectDashboard) -> Vec<String> {
    let mut lines = vec![
        format!(
            "Project {} ({}) — cases {} runs {} requirements {}",
            dash.project_name,
            dash.project_key,
            dash.total_cases,
            dash.total_runs,
            dash.total_requirements
        ),
        format!(
            "Requirement coverage: {:.1}% ({}/{})",
            dash.coverage.coverage_percent,
            dash.coverage.covered_requirements,
            dash.coverage.total_requirements
        ),
        "Recent runs:".into(),
    ];
    for s in &dash.recent_run_summaries {
        lines.push(format!(
            "  {} — pass {:.1}% ({} passed / {} failed)",
            s.name, s.pass_rate, s.counts.passed, s.counts.failed
        ));
    }
    if !dash.flaky.cases.is_empty() {
        lines.push("Flaky cases:".into());
        for f in dash.flaky.cases.iter().take(15) {
            lines.push(format!(
                "  {} {} — flake {:.2} ({}P/{}F over {} runs)",
                f.case_key, f.title, f.flake_score, f.passes, f.failures, f.runs_seen
            ));
        }
    }
    lines
}

/// Per-requirement coverage: share of linked cases that have ≥1 result.
pub fn requirement_link_coverage_percent(linked_cases: i64, cases_with_results: i64) -> f64 {
    if linked_cases <= 0 {
        0.0
    } else {
        (cases_with_results as f64) / (linked_cases as f64) * 100.0
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn pdf_escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\\' => "\\\\".to_string(),
            '(' => "\\(".to_string(),
            ')' => "\\)".to_string(),
            c if c.is_ascii() && !c.is_control() => c.to_string(),
            _ => "?".to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        history_flaky_marker, instability_score, requirement_link_coverage_percent,
        transition_marker, BROKEN, FAILED, PASSED,
    };

    #[test]
    fn link_coverage_percent_is_proportional() {
        assert_eq!(requirement_link_coverage_percent(0, 0), 0.0);
        assert_eq!(requirement_link_coverage_percent(4, 0), 0.0);
        assert_eq!(requirement_link_coverage_percent(4, 2), 50.0);
        assert_eq!(requirement_link_coverage_percent(4, 4), 100.0);
        // Must not collapse any non-zero link count to a binary 100%.
        assert!(requirement_link_coverage_percent(10, 1) < 100.0);
    }

    #[test]
    fn alternating_pass_fail_is_unstable() {
        // Newest first: P F P F
        let seq = vec![
            PASSED.to_string(),
            FAILED.to_string(),
            PASSED.to_string(),
            FAILED.to_string(),
        ];
        assert_eq!(instability_score(&seq), 1.0);
    }

    #[test]
    fn single_fail_then_recover_is_stable() {
        // Newest first: P F P → oldest→newest P F P
        let seq = vec![PASSED.to_string(), FAILED.to_string(), PASSED.to_string()];
        assert_eq!(instability_score(&seq), 0.0);
    }

    #[test]
    fn history_rule_requires_passed_then_failed_in_window() {
        assert!(history_flaky_marker(FAILED, &[PASSED, FAILED]));
        assert!(!history_flaky_marker(FAILED, &[FAILED, FAILED]));
        assert!(!history_flaky_marker(PASSED, &[PASSED, FAILED]));
        assert!(!history_flaky_marker(BROKEN, &[BROKEN]));
    }

    #[test]
    fn transition_markers() {
        assert_eq!(transition_marker(FAILED, None).as_deref(), Some("new"));
        assert_eq!(
            transition_marker(FAILED, Some(PASSED)).as_deref(),
            Some("new_failed")
        );
        assert_eq!(
            transition_marker(PASSED, Some(FAILED)).as_deref(),
            Some("fixed")
        );
        assert_eq!(transition_marker(PASSED, Some(PASSED)), None);
    }
}
