use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::result_attempt::ResultAttemptDetail;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StatusCounts {
    pub total: i64,
    pub passed: i64,
    pub failed: i64,
    pub skipped: i64,
    pub blocked: i64,
    pub error: i64,
    pub untested: i64,
    pub retest: i64,
    pub other: i64,
}

impl StatusCounts {
    pub fn pass_rate(&self) -> f64 {
        // `error` is retained for API compat but new ingest maps JUnit error → Failed.
        let decided = self.passed + self.failed + self.error;
        if decided == 0 {
            0.0
        } else {
            (self.passed as f64) / (decided as f64) * 100.0
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunSummaryReport {
    pub run_id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub counts: StatusCounts,
    pub pass_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TrendPoint {
    pub bucket: String,
    pub run_id: Option<Uuid>,
    pub run_name: Option<String>,
    pub counts: StatusCounts,
    pub pass_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PassFailTrends {
    pub project_id: Uuid,
    pub granularity: String,
    pub points: Vec<TrendPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RequirementCoverageRow {
    pub requirement_id: Uuid,
    pub external_key: Option<String>,
    pub title: String,
    pub source: String,
    pub linked_cases: i64,
    pub cases_with_results: i64,
    pub cases_passed: i64,
    pub cases_failed: i64,
    pub coverage_percent: f64,
    pub pass_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RequirementCoverageReport {
    pub project_id: Uuid,
    pub total_requirements: i64,
    pub covered_requirements: i64,
    pub coverage_percent: f64,
    pub rows: Vec<RequirementCoverageRow>,
}

/// One bounded history point for a flaky identity (#319).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FlakyHistoryEntry {
    pub run_id: Uuid,
    pub result_id: Uuid,
    pub status: String,
    pub message: String,
    pub executed_at: DateTime<Utc>,
    pub duration_ms: Option<i32>,
    /// Earlier attempts in this run (attempt_count − 1).
    pub retries_count: i32,
    /// True when any earlier attempt status differs from the final attempt.
    pub retries_status_change: bool,
    /// Ingest-declared flake (for example CTRF `flaky`).
    pub flaky_marker: bool,
    /// `new` | `new_failed` | `new_broken` | `fixed` | null when unchanged / skipped.
    pub transition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FlakyCase {
    pub case_id: Uuid,
    pub case_key: String,
    pub title: String,
    /// Result identity key (#316); parameter variants get distinct keys.
    #[serde(default)]
    pub identity_key: String,
    pub runs_seen: i64,
    pub passes: i64,
    pub failures: i64,
    /// Broken finals in the lookback window.
    #[serde(default)]
    pub broken: i64,
    /// Runs whose result had a status-changing retry.
    #[serde(default)]
    pub retries: i64,
    /// Legacy score: `min(passes, failures) / runs_seen`, with in-run retry
    /// flakes contributing a synthetic failure so they remain ranked.
    pub flake_score: f64,
    /// 0.0 = stable, 1.0 = unstable (see docs/dev/flaky-scoring.md).
    #[serde(default)]
    pub instability_score: f64,
    pub last_statuses: Vec<String>,
    /// Newest-first strip (≤20) for UI sparkline / drill-down.
    #[serde(default)]
    pub history: Vec<FlakyHistoryEntry>,
    #[serde(default)]
    pub first_flaky_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_flaky_at: Option<DateTime<Utc>>,
    /// Why this identity is listed: `cross_run`, `in_run_retry`, `ingest_marker`, `history_rule`.
    #[serde(default)]
    pub reasons: Vec<String>,
    /// Lifetime status counts (not limited to the lookback strip).
    #[serde(default)]
    pub lifetime_passed: i64,
    #[serde(default)]
    pub lifetime_failed: i64,
    #[serde(default)]
    pub lifetime_broken: i64,
    #[serde(default)]
    pub lifetime_skipped: i64,
    #[serde(default)]
    pub lifetime_unknown: i64,
    #[serde(default)]
    pub lifetime_total: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FlakyReport {
    pub project_id: Uuid,
    pub lookback_runs: i64,
    pub cases: Vec<FlakyCase>,
    /// Share of lookback runs that contain ≥1 flaky identity (0–1).
    #[serde(default)]
    pub flake_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProjectDashboard {
    pub project_id: Uuid,
    pub project_key: String,
    pub project_name: String,
    pub total_cases: i64,
    pub total_runs: i64,
    pub total_requirements: i64,
    pub recent_run_summaries: Vec<RunSummaryReport>,
    pub trends: PassFailTrends,
    pub coverage: RequirementCoverageReport,
    pub flaky: FlakyReport,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TrendsQuery {
    /// `run` (default) or `day`
    pub granularity: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FlakyQuery {
    pub lookback_runs: Option<i64>,
    pub limit: Option<i64>,
}

/// One ordered failure-category rule (#320). Empty arrays / nulls mean "any".
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FailureCategoryRule {
    pub name: String,
    /// Empty = any status. Canonical PascalCase preferred (`Failed`, `Broken`, …).
    #[serde(default)]
    pub matched_statuses: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_regex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_regex: Option<String>,
    /// `true` / `false` require matching `flaky_marker`; omit / null = any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flaky: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FailureCategoryRulesReport {
    pub project_id: Uuid,
    /// True when `projects.category_rules` is empty and built-ins are in effect.
    pub using_builtin: bool,
    pub rules: Vec<FailureCategoryRule>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PutFailureCategoryRules {
    pub rules: Vec<FailureCategoryRule>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoriesQuery {
    pub run_id: Option<Uuid>,
    pub lookback_runs: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ClustersQuery {
    pub run_id: Option<Uuid>,
    pub lookback_runs: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
pub struct CategoryStatusCounts {
    pub total: i64,
    pub passed: i64,
    pub failed: i64,
    pub broken: i64,
    pub skipped: i64,
    pub unknown: i64,
    pub other: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CategoryResultRef {
    pub result_id: Uuid,
    pub run_id: Uuid,
    pub case_id: Option<Uuid>,
    pub status: String,
    pub message: String,
    pub executed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CategoryMessageNode {
    pub message: String,
    pub signature: String,
    pub counts: CategoryStatusCounts,
    pub results: Vec<CategoryResultRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CategoryTreeNode {
    pub name: String,
    pub counts: CategoryStatusCounts,
    pub messages: Vec<CategoryMessageNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CategoriesReport {
    pub project_id: Uuid,
    pub run_id: Option<Uuid>,
    pub lookback_runs: i64,
    /// Top categories by total count (≤10) for overview widgets.
    pub top: Vec<CategoryTreeNode>,
    pub categories: Vec<CategoryTreeNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FailureClusterOccurrence {
    pub result_id: Uuid,
    pub run_id: Uuid,
    pub case_id: Option<Uuid>,
    pub status: String,
    pub message: String,
    pub category: String,
    pub executed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FailureCluster {
    pub signature: String,
    pub sample_message: String,
    pub category: String,
    pub size: i64,
    pub recent: Vec<FailureClusterOccurrence>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ClustersReport {
    pub project_id: Uuid,
    pub run_id: Option<Uuid>,
    pub lookback_runs: i64,
    pub clusters: Vec<FailureCluster>,
}

/// Bulk-apply a failure category to every result in a run that shares a signature (#525).
#[derive(Debug, Deserialize, ToSchema)]
pub struct ClassifyBySignatureRequest {
    /// Normalised signature (same as clusters / group_by=error_signature `key`).
    pub signature: String,
    /// Category label to store as a per-result override.
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ClassifyBySignatureResponse {
    pub signature: String,
    pub category: String,
    pub matched: i64,
    pub updated: i64,
    pub unchanged: i64,
    pub result_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ExportQuery {
    /// `csv` (default), `pdf`, or `ctrf` (requires `report=run` + `run_id`)
    pub format: Option<String>,
    /// `dashboard` (default), `coverage`, `trends`, `flaky`, `run`, `run_results`
    pub report: Option<String>,
    pub run_id: Option<Uuid>,
    /// Filters for `report=run_results` (same as RunResultsQuery).
    pub status: Option<String>,
    pub folder: Option<String>,
    pub suite_id: Option<Uuid>,
    pub priority: Option<String>,
    pub assignee: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
}

/// Detailed run header for the reports drill-down view.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunReportDetail {
    pub run_id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub status: String,
    /// Raw source (`manual`, `ci`, `junit`, `api`, …).
    pub source: String,
    /// Coarse kind for UI: `manual` | `automated` | `ci`.
    pub source_kind: String,
    pub external_ref: Option<String>,
    pub created_by_name: Option<String>,
    pub environment: serde_json::Value,
    pub artifacts: serde_json::Value,
    pub meta: serde_json::Value,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub pipeline_url: Option<String>,
    pub environment_label: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i64>,
    pub counts: StatusCounts,
    pub pass_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultDefect {
    pub id: Uuid,
    pub external_key: Option<String>,
    pub external_url: String,
    pub title: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultAttachment {
    pub id: Uuid,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: i64,
    /// Typed kind: screenshot | video | trace | log | other (#316).
    #[serde(default = "default_attachment_kind")]
    pub kind: String,
}

fn default_attachment_kind() -> String {
    "other".into()
}

/// One case row in a run report (paginated).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunCaseResultRow {
    pub case_id: Uuid,
    pub case_key: String,
    pub case_title: String,
    pub folder_path: String,
    pub suite_id: Option<Uuid>,
    pub priority: String,
    pub status: String,
    pub run_item_id: Option<Uuid>,
    pub result_id: Option<Uuid>,
    pub assignee: Option<String>,
    pub executed_by_name: Option<String>,
    pub duration_ms: Option<i64>,
    pub comment: String,
    pub attachment_count: i64,
    pub defect_count: i64,
    pub defects: Vec<RunResultDefect>,
    pub attachments: Vec<RunResultAttachment>,
    pub previous_status: Option<String>,
    /// `newly_failing` | `fixed` | `flaky` | `unchanged` | null
    pub comparison: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunCaseResultsPage {
    pub items: Vec<RunCaseResultRow>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultStepRow {
    pub position: i32,
    pub action: String,
    pub expected_result: String,
    pub actual_result: String,
    pub status: String,
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultCommentEntry {
    pub result_id: Uuid,
    pub status: String,
    pub message: String,
    pub executed_at: DateTime<Utc>,
    pub executed_by_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunCaseResultExpand {
    pub case_id: Uuid,
    pub run_item_id: Option<Uuid>,
    pub result_id: Option<Uuid>,
    pub steps: Vec<RunResultStepRow>,
    pub comment_history: Vec<RunResultCommentEntry>,
    /// In-run attempts ordered by index (#316). Empty when no result row exists.
    #[serde(default)]
    pub attempts: Vec<ResultAttemptDetail>,
}

/// One case/result inside an error-signature group (#525).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultGroupMember {
    pub case_id: Uuid,
    pub case_key: String,
    pub case_title: String,
    pub result_id: Option<Uuid>,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultGroup {
    pub key: String,
    pub label: String,
    pub counts: StatusCounts,
    pub pass_rate: f64,
    /// Normalised signature when `group_by=error_signature` (same as `key`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Expandable members for signature groups (empty for other group modes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<RunResultGroupMember>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunResultGroups {
    pub group_by: String,
    pub groups: Vec<RunResultGroup>,
}

/// One attempt bar for the run report timeline (#322).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunTimelineBar {
    pub case_id: Uuid,
    pub case_key: String,
    pub case_title: String,
    pub result_id: Uuid,
    pub attempt_index: i32,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i32>,
    pub host: Option<String>,
    pub thread: Option<String>,
    pub message: String,
    /// True when this result has more than one attempt.
    pub is_retry: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunTimelineReport {
    pub project_id: Uuid,
    pub run_id: Uuid,
    /// Soft cap applied (see `limit`).
    pub limit: i64,
    pub total_attempts: i64,
    /// True when at least one bar has a start timestamp.
    pub has_timings: bool,
    pub bars: Vec<RunTimelineBar>,
}

#[derive(Debug, Deserialize, ToSchema, utoipa::IntoParams)]
pub struct RunTimelineQuery {
    /// Max attempt bars (default 500, clamp 1–2000).
    pub limit: Option<i64>,
    /// Only include attempts with duration_ms >= this value (ms).
    pub min_duration_ms: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema, utoipa::IntoParams)]
pub struct RunResultsQuery {
    pub status: Option<String>,
    /// Folder path prefix (e.g. `Auth / Login`) or exact match.
    pub folder: Option<String>,
    pub suite_id: Option<Uuid>,
    pub priority: Option<String>,
    pub assignee: Option<String>,
    pub q: Option<String>,
    /// `key`, `title`, `status`, `duration`, `folder`, `priority`, `assignee`
    /// with optional `_asc` / `_desc` suffix (default `key_asc`).
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema, utoipa::IntoParams)]
pub struct RunGroupsQuery {
    /// `folder` / `suite` (default), `status`, `behaviour` (labels: feature/epic/story/tag),
    /// or `error_signature` / `signature` (normalised failure message; #525).
    pub group_by: Option<String>,
    pub status: Option<String>,
    pub folder: Option<String>,
    pub suite_id: Option<Uuid>,
    pub priority: Option<String>,
    pub assignee: Option<String>,
    pub q: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CoverageLinkedCase {
    pub case_id: Uuid,
    pub case_key: String,
    pub title: String,
    pub latest_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CoverageDetailRow {
    pub requirement_id: Uuid,
    pub external_key: Option<String>,
    pub title: String,
    pub source: String,
    pub covered: bool,
    pub linked_cases: Vec<CoverageLinkedCase>,
    pub cases_passed: i64,
    pub cases_failed: i64,
    pub pass_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RequirementCoverageDetail {
    pub project_id: Uuid,
    pub total_requirements: i64,
    pub covered_requirements: i64,
    pub uncovered_requirements: i64,
    pub coverage_percent: f64,
    pub covered: Vec<CoverageDetailRow>,
    pub uncovered: Vec<CoverageDetailRow>,
}
