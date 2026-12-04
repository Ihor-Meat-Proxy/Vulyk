//! #320: deterministic failure categories + error-signature clustering.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use regex::Regex;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::status::{normalize_result_status, BROKEN, FAILED, PASSED, SKIPPED, UNKNOWN};
use crate::models::{
    CategoriesReport, CategoryMessageNode, CategoryResultRef, CategoryStatusCounts,
    CategoryTreeNode, ClustersReport, FailureCategoryRule, FailureCategoryRulesReport,
    FailureCluster, FailureClusterOccurrence,
};

pub const DEFAULT_PRODUCT: &str = "Product defects";
pub const DEFAULT_TEST: &str = "Test defects";

const ANSI_RE: &str = r"\x1b\[[0-9;]*[A-Za-z]";
const UUID_RE: &str = r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b";
const ISO_TS_RE: &str =
    r"\b\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?\b";
const LINE_RE: &str = r"(?i)(:\d{1,6}\b)|(\bline\s+\d+\b)";
const HEX_RE: &str = r"\b0x[0-9a-fA-F]+\b";
const WS_RE: &str = r"\s+";

/// Built-in rules (first match wins). Empty project rules → these.
pub fn builtin_rules() -> Vec<FailureCategoryRule> {
    vec![
        FailureCategoryRule {
            name: "Timeout".into(),
            matched_statuses: vec![FAILED.into(), BROKEN.into()],
            message_regex: Some(r"(?is).*\btimeout\b.*".into()),
            trace_regex: None,
            flaky: None,
            description: Some("Timed out waiting for a condition or response".into()),
        },
        FailureCategoryRule {
            name: "Assertion".into(),
            matched_statuses: vec![FAILED.into(), BROKEN.into()],
            message_regex: Some(
                r"(?is).*(assertion|assert\.|expect\(|expected\b|toEqual\b|toBe\b).*"
                    .into(),
            ),
            trace_regex: None,
            flaky: None,
            description: Some("Expectation / assertion failure".into()),
        },
        FailureCategoryRule {
            name: "Infrastructure".into(),
            matched_statuses: vec![FAILED.into(), BROKEN.into()],
            message_regex: Some(
                r"(?is).*(connection refused|econnrefused|enotfound|econnreset|socket hang up|network error|dns|ETIMEDOUT).*"
                    .into(),
            ),
            trace_regex: None,
            flaky: None,
            description: Some("Connection / environment / infrastructure error".into()),
        },
        FailureCategoryRule {
            name: "Skipped/known".into(),
            matched_statuses: vec![SKIPPED.into()],
            message_regex: None,
            trace_regex: None,
            flaky: None,
            description: Some("Skipped or known issue".into()),
        },
    ]
}

pub fn strip_ansi(input: &str) -> String {
    Regex::new(ANSI_RE)
        .map(|re| re.replace_all(input, "").into_owned())
        .unwrap_or_else(|_| input.to_string())
}

/// Normalise an error message for clustering (drop UUIDs, timestamps, line nos).
pub fn normalize_error_signature(input: &str) -> String {
    let mut s = strip_ansi(input);
    for (pat, repl) in [
        (UUID_RE, "<uuid>"),
        (ISO_TS_RE, "<ts>"),
        (LINE_RE, ":<n>"),
        (HEX_RE, "<hex>"),
    ] {
        if let Ok(re) = Regex::new(pat) {
            s = re.replace_all(&s, repl).into_owned();
        }
    }
    if let Ok(re) = Regex::new(WS_RE) {
        s = re.replace_all(&s, " ").into_owned();
    }
    s.trim().to_ascii_lowercase()
}

fn compile_whole(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn status_matches(rule_statuses: &[String], status: &str) -> bool {
    if rule_statuses.is_empty() {
        return true;
    }
    let norm = normalize_result_status(status);
    rule_statuses
        .iter()
        .any(|s| normalize_result_status(s) == norm)
}

/// First matching rule wins. Defaults: Failed→Product defects, Broken→Test defects.
pub fn classify_result(
    status: &str,
    message: &str,
    trace: &str,
    flaky: bool,
    rules: &[FailureCategoryRule],
) -> Option<String> {
    let msg = strip_ansi(message);
    let tr = strip_ansi(trace);
    for rule in rules {
        if !status_matches(&rule.matched_statuses, status) {
            continue;
        }
        if let Some(want) = rule.flaky {
            if want != flaky {
                continue;
            }
        }
        if let Some(pat) = rule.message_regex.as_deref() {
            match compile_whole(pat) {
                Ok(re) if re.is_match(&msg) => {}
                _ => continue,
            }
        }
        if let Some(pat) = rule.trace_regex.as_deref() {
            match compile_whole(pat) {
                Ok(re) if re.is_match(&tr) => {}
                _ => continue,
            }
        }
        return Some(rule.name.clone());
    }
    match normalize_result_status(status).as_str() {
        FAILED => Some(DEFAULT_PRODUCT.into()),
        BROKEN => Some(DEFAULT_TEST.into()),
        _ => None,
    }
}

pub fn validate_rules(rules: &[FailureCategoryRule]) -> AppResult<()> {
    for (i, rule) in rules.iter().enumerate() {
        if rule.name.trim().is_empty() {
            return Err(AppError::BadRequest(format!(
                "category rule[{i}]: name must not be empty"
            )));
        }
        if let Some(pat) = rule.message_regex.as_deref() {
            compile_whole(pat).map_err(|e| {
                AppError::BadRequest(format!("category rule[{i}] messageRegex: {e}"))
            })?;
        }
        if let Some(pat) = rule.trace_regex.as_deref() {
            compile_whole(pat)
                .map_err(|e| AppError::BadRequest(format!("category rule[{i}] traceRegex: {e}")))?;
        }
    }
    Ok(())
}

fn bump(counts: &mut CategoryStatusCounts, status: &str) {
    counts.total += 1;
    match normalize_result_status(status).as_str() {
        PASSED => counts.passed += 1,
        FAILED => counts.failed += 1,
        BROKEN => counts.broken += 1,
        SKIPPED => counts.skipped += 1,
        UNKNOWN => counts.unknown += 1,
        _ => counts.other += 1,
    }
}

fn clamp_lookback(raw: Option<i64>) -> i64 {
    raw.unwrap_or(20).clamp(1, 100)
}

struct ClassifiedRow {
    result_id: Uuid,
    run_id: Uuid,
    case_id: Option<Uuid>,
    status: String,
    message: String,
    executed_at: DateTime<Utc>,
    category: String,
    signature: String,
}

async fn load_effective_rules(
    pool: &PgPool,
    project_id: Uuid,
) -> AppResult<(Vec<FailureCategoryRule>, bool)> {
    let raw: serde_json::Value =
        sqlx::query_scalar("SELECT category_rules FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| AppError::NotFound("project".into()))?;

    let stored: Vec<FailureCategoryRule> = serde_json::from_value(raw.clone()).unwrap_or_default();
    if stored.is_empty() {
        Ok((builtin_rules(), true))
    } else {
        Ok((stored, false))
    }
}

async fn load_classified(
    pool: &PgPool,
    project_id: Uuid,
    run_id: Option<Uuid>,
    lookback_runs: i64,
    rules: &[FailureCategoryRule],
) -> AppResult<Vec<ClassifiedRow>> {
    #[derive(sqlx::FromRow)]
    struct Raw {
        result_id: Uuid,
        run_id: Uuid,
        case_id: Option<Uuid>,
        status: String,
        message: String,
        trace: String,
        flaky_marker: bool,
        executed_at: DateTime<Utc>,
    }

    let rows = sqlx::query_as::<_, Raw>(
        r#"
        WITH recent_runs AS (
            SELECT id
            FROM test_runs
            WHERE project_id = $1
              AND ($3::uuid IS NULL OR id = $3)
            ORDER BY created_at DESC
            LIMIT CASE WHEN $3::uuid IS NULL THEN $2 ELSE 1 END
        )
        SELECT tr.id AS result_id,
               tr.run_id,
               tr.case_id,
               tr.status,
               COALESCE(
                   (SELECT ra.message FROM result_attempts ra
                    WHERE ra.result_id = tr.id
                    ORDER BY ra.attempt_index DESC LIMIT 1),
                   tr.message
               ) AS message,
               COALESCE(
                   (SELECT ra.trace FROM result_attempts ra
                    WHERE ra.result_id = tr.id
                    ORDER BY ra.attempt_index DESC LIMIT 1),
                   COALESCE(tr.raw->>'trace', tr.raw->>'stack', '')
               ) AS trace,
               tr.flaky_marker,
               tr.executed_at
        FROM test_results tr
        JOIN recent_runs rr ON rr.id = tr.run_id
        ORDER BY tr.executed_at DESC
        "#,
    )
    .bind(project_id)
    .bind(lookback_runs)
    .bind(run_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(category) = classify_result(
            &row.status,
            &row.message,
            &row.trace,
            row.flaky_marker,
            rules,
        ) else {
            continue;
        };
        let signature = normalize_error_signature(&row.message);
        out.push(ClassifiedRow {
            result_id: row.result_id,
            run_id: row.run_id,
            case_id: row.case_id,
            status: row.status,
            message: row.message,
            executed_at: row.executed_at,
            category,
            signature,
        });
    }
    Ok(out)
}

async fn persist_run_counts(
    pool: &PgPool,
    run_id: Uuid,
    nodes: &[CategoryTreeNode],
) -> AppResult<()> {
    let mut map = serde_json::Map::new();
    for node in nodes {
        map.insert(
            node.name.clone(),
            json!({
                "total": node.counts.total,
                "passed": node.counts.passed,
                "failed": node.counts.failed,
                "broken": node.counts.broken,
                "skipped": node.counts.skipped,
                "unknown": node.counts.unknown,
                "other": node.counts.other,
            }),
        );
    }
    sqlx::query("UPDATE test_runs SET category_counts = $2 WHERE id = $1")
        .bind(run_id)
        .bind(serde_json::Value::Object(map))
        .execute(pool)
        .await?;
    Ok(())
}

fn build_category_tree(rows: &[ClassifiedRow]) -> Vec<CategoryTreeNode> {
    #[derive(Default)]
    struct MsgAgg {
        message: String,
        signature: String,
        counts: CategoryStatusCounts,
        results: Vec<CategoryResultRef>,
    }
    #[derive(Default)]
    struct CatAgg {
        counts: CategoryStatusCounts,
        messages: HashMap<String, MsgAgg>,
    }

    let mut by_cat: HashMap<String, CatAgg> = HashMap::new();
    for row in rows {
        let cat = by_cat.entry(row.category.clone()).or_default();
        bump(&mut cat.counts, &row.status);
        let msg = cat
            .messages
            .entry(row.signature.clone())
            .or_insert_with(|| MsgAgg {
                message: row.message.clone(),
                signature: row.signature.clone(),
                counts: CategoryStatusCounts::default(),
                results: Vec::new(),
            });
        bump(&mut msg.counts, &row.status);
        if msg.results.len() < 20 {
            msg.results.push(CategoryResultRef {
                result_id: row.result_id,
                run_id: row.run_id,
                case_id: row.case_id,
                status: row.status.clone(),
                message: row.message.clone(),
                executed_at: row.executed_at,
            });
        }
    }

    let mut nodes: Vec<CategoryTreeNode> = by_cat
        .into_iter()
        .map(|(name, agg)| {
            let mut messages: Vec<CategoryMessageNode> = agg
                .messages
                .into_values()
                .map(|m| CategoryMessageNode {
                    message: m.message,
                    signature: m.signature,
                    counts: m.counts,
                    results: m.results,
                })
                .collect();
            messages.sort_by(|a, b| {
                b.counts
                    .total
                    .cmp(&a.counts.total)
                    .then_with(|| a.signature.cmp(&b.signature))
            });
            CategoryTreeNode {
                name,
                counts: agg.counts,
                messages,
            }
        })
        .collect();
    nodes.sort_by(|a, b| {
        b.counts
            .total
            .cmp(&a.counts.total)
            .then_with(|| a.name.cmp(&b.name))
    });
    nodes
}

pub async fn get_category_rules(
    pool: &PgPool,
    project_id: Uuid,
) -> AppResult<FailureCategoryRulesReport> {
    let (rules, using_builtin) = load_effective_rules(pool, project_id).await?;
    Ok(FailureCategoryRulesReport {
        project_id,
        using_builtin,
        rules,
    })
}

pub async fn put_category_rules(
    pool: &PgPool,
    project_id: Uuid,
    rules: Vec<FailureCategoryRule>,
) -> AppResult<FailureCategoryRulesReport> {
    validate_rules(&rules)?;
    let value = serde_json::to_value(&rules)
        .map_err(|e| AppError::BadRequest(format!("category rules json: {e}")))?;
    let updated =
        sqlx::query("UPDATE projects SET category_rules = $2, updated_at = NOW() WHERE id = $1")
            .bind(project_id)
            .bind(value)
            .execute(pool)
            .await?
            .rows_affected();
    if updated == 0 {
        return Err(AppError::NotFound("project".into()));
    }
    get_category_rules(pool, project_id).await
}

pub async fn categories_report(
    pool: &PgPool,
    project_id: Uuid,
    run_id: Option<Uuid>,
    lookback_runs: Option<i64>,
) -> AppResult<CategoriesReport> {
    let lookback = clamp_lookback(lookback_runs);
    let (rules, _) = load_effective_rules(pool, project_id).await?;
    let rows = load_classified(pool, project_id, run_id, lookback, &rules).await?;
    let categories = build_category_tree(&rows);
    if let Some(rid) = run_id {
        persist_run_counts(pool, rid, &categories).await?;
    }
    let top: Vec<CategoryTreeNode> = categories.iter().take(10).cloned().collect();
    Ok(CategoriesReport {
        project_id,
        run_id,
        lookback_runs: lookback,
        top,
        categories,
    })
}

pub async fn clusters_report(
    pool: &PgPool,
    project_id: Uuid,
    run_id: Option<Uuid>,
    lookback_runs: Option<i64>,
    limit: Option<i64>,
) -> AppResult<ClustersReport> {
    let lookback = clamp_lookback(lookback_runs);
    let limit = limit.unwrap_or(50).clamp(1, 200) as usize;
    let (rules, _) = load_effective_rules(pool, project_id).await?;
    let rows = load_classified(pool, project_id, run_id, lookback, &rules).await?;

    #[derive(Default)]
    struct Agg {
        sample_message: String,
        category: String,
        size: i64,
        recent: Vec<FailureClusterOccurrence>,
    }

    let mut by_sig: HashMap<String, Agg> = HashMap::new();
    for row in rows {
        // Only cluster failures / broken / unknown — skip pure skips that matched Skipped/known
        // unless they carry a message signature worth grouping.
        let status = normalize_result_status(&row.status);
        if status == PASSED {
            continue;
        }
        if row.signature.is_empty() && status == SKIPPED {
            continue;
        }
        let agg = by_sig.entry(row.signature.clone()).or_insert_with(|| Agg {
            sample_message: row.message.clone(),
            category: row.category.clone(),
            size: 0,
            recent: Vec::new(),
        });
        agg.size += 1;
        if agg.recent.len() < 10 {
            agg.recent.push(FailureClusterOccurrence {
                result_id: row.result_id,
                run_id: row.run_id,
                case_id: row.case_id,
                status: row.status.clone(),
                message: row.message.clone(),
                category: row.category.clone(),
                executed_at: row.executed_at,
            });
        }
    }

    let mut clusters: Vec<FailureCluster> = by_sig
        .into_iter()
        .filter(|(sig, _)| !sig.is_empty())
        .map(|(signature, agg)| FailureCluster {
            signature,
            sample_message: agg.sample_message,
            category: agg.category,
            size: agg.size,
            recent: agg.recent,
        })
        .collect();
    clusters.sort_by(|a, b| {
        b.size
            .cmp(&a.size)
            .then_with(|| a.signature.cmp(&b.signature))
    });
    clusters.truncate(limit);

    Ok(ClustersReport {
        project_id,
        run_id,
        lookback_runs: lookback,
        clusters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_ansi_removes_colour() {
        let raw = "\x1b[31mExpected\x1b[0m true";
        assert_eq!(strip_ansi(raw), "Expected true");
    }

    #[test]
    fn signature_collapses_uuid_and_ts() {
        let a = "boom id=550e8400-e29b-41d4-a716-446655440000 at 2026-12-01T10:00:00Z line 42";
        let b = "boom id=11111111-1111-1111-1111-111111111111 at 2026-11-01T09:00:00Z line 99";
        assert_eq!(normalize_error_signature(a), normalize_error_signature(b));
        assert_ne!(
            normalize_error_signature(a),
            normalize_error_signature("totally different failure")
        );
    }

    #[test]
    fn builtin_classifies_fixtures() {
        let rules = builtin_rules();
        assert_eq!(
            classify_result(FAILED, "Error: Timeout 5000ms exceeded", "", false, &rules).as_deref(),
            Some("Timeout")
        );
        assert_eq!(
            classify_result(FAILED, "Expected true to be false", "", false, &rules).as_deref(),
            Some("Assertion")
        );
        assert_eq!(
            classify_result(
                BROKEN,
                "connect ECONNREFUSED 127.0.0.1:5432",
                "",
                false,
                &rules
            )
            .as_deref(),
            Some("Infrastructure")
        );
        assert_eq!(
            classify_result(SKIPPED, "not now", "", false, &rules).as_deref(),
            Some("Skipped/known")
        );
        assert_eq!(
            classify_result(FAILED, "weird product bug", "", false, &rules).as_deref(),
            Some(DEFAULT_PRODUCT)
        );
        assert_eq!(
            classify_result(BROKEN, "setup exploded", "", false, &rules).as_deref(),
            Some(DEFAULT_TEST)
        );
        assert_eq!(classify_result(PASSED, "ok", "", false, &rules), None);
    }

    #[test]
    fn rule_order_shadows_later() {
        let rules = vec![
            FailureCategoryRule {
                name: "Early".into(),
                matched_statuses: vec![FAILED.into()],
                message_regex: Some(r"(?is).*timeout.*".into()),
                trace_regex: None,
                flaky: None,
                description: None,
            },
            FailureCategoryRule {
                name: "Late".into(),
                matched_statuses: vec![FAILED.into()],
                message_regex: Some(r"(?is).*timeout.*".into()),
                trace_regex: None,
                flaky: None,
                description: None,
            },
        ];
        assert_eq!(
            classify_result(FAILED, "timeout waiting", "", false, &rules).as_deref(),
            Some("Early")
        );
    }

    #[test]
    fn flaky_condition_excludes() {
        let rules = vec![FailureCategoryRule {
            name: "FlakeOnly".into(),
            matched_statuses: vec![FAILED.into()],
            message_regex: None,
            trace_regex: None,
            flaky: Some(true),
            description: None,
        }];
        assert_eq!(
            classify_result(FAILED, "x", "", true, &rules).as_deref(),
            Some("FlakeOnly")
        );
        assert_eq!(
            classify_result(FAILED, "x", "", false, &rules).as_deref(),
            Some(DEFAULT_PRODUCT)
        );
    }

    #[test]
    fn ansi_message_still_matches_assertion() {
        let rules = builtin_rules();
        let msg = "\x1b[31mExpected\x1b[0m value toEqual 1";
        assert_eq!(
            classify_result(FAILED, msg, "", false, &rules).as_deref(),
            Some("Assertion")
        );
    }
}
