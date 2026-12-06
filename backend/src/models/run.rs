use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::TestStep;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct TestRun {
    pub id: Uuid,
    pub project_id: Uuid,
    pub plan_id: Option<Uuid>,
    pub iteration_id: Option<Uuid>,
    pub name: String,
    pub description: String,
    pub status: String,
    pub source: String,
    pub external_ref: Option<String>,
    #[schema(value_type = Object)]
    pub meta: Value,
    pub created_by_name: Option<String>,
    #[schema(value_type = Object)]
    pub environment: Value,
    #[schema(value_type = Object)]
    pub artifacts: Value,
    pub pass_count: i32,
    pub fail_count: i32,
    pub skip_count: i32,
    pub blocked_count: i32,
    pub duration_ms: Option<i64>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub suite_name: Option<String>,
    pub ci_provider: Option<String>,
    pub ci_repo: Option<String>,
    pub ci_branch: Option<String>,
    pub ci_commit: Option<String>,
    pub pipeline_url: Option<String>,
    pub job_url: Option<String>,
    /// `legacy` (auto-close on ingest) or `ci` (open → in_progress → closed).
    #[serde(default = "default_lifecycle")]
    pub lifecycle: String,
    /// Seeded demo run (admin sample-data remove targets these).
    #[serde(default)]
    pub is_sample: bool,
    /// Human-readable never-reused id, e.g. `VQA-R-42`.
    pub display_id: String,
    /// Canonical URL slug, e.g. `VQA-R-jenkins-42-20261116T163512Z`.
    pub slug: String,
    /// Per-project monotonic sequence (never reused after delete).
    pub seq_number: i32,
    /// Optional milestone / release link (#241).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub milestone_id: Option<Uuid>,
}

fn default_lifecycle() -> String {
    "legacy".into()
}

/// Shared SELECT / RETURNING column list for `test_runs` → [`TestRun`].
pub const TEST_RUN_COLS: &str = "id, project_id, plan_id, iteration_id, name, description, status, source, external_ref, meta, created_by_name, environment, artifacts, pass_count, fail_count, skip_count, blocked_count, duration_ms, started_at, finished_at, created_at, updated_at, suite_name, ci_provider, ci_repo, ci_branch, ci_commit, pipeline_url, job_url, lifecycle, is_sample, display_id, slug, seq_number, milestone_id";

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct RunItem {
    pub id: Uuid,
    pub run_id: Uuid,
    pub case_id: Uuid,
    pub assignee: Option<String>,
    pub status: String,
    pub sort_order: i32,
    pub comment: String,
    pub executed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Dataset row for data-driven expansion (#237). Null when the case has no dataset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataset_row_id: Option<Uuid>,
    /// Run matrix cell (`run_configurations.id`) for configuration expansion (#238).
    /// Null when CreateRun omits `configuration_ids`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RunItemView {
    pub item: RunItem,
    pub case_key: String,
    pub case_title: String,
    pub case_priority: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RunProgress {
    pub total: i64,
    pub untested: i64,
    pub passed: i64,
    pub failed: i64,
    pub blocked: i64,
    pub skipped: i64,
    pub retest: i64,
    pub completed: i64,
    pub percent: f64,
}

/// Effective milestone for a run (#654): campaign (via iteration) → plan → run.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub struct EffectiveMilestone {
    pub id: Uuid,
    pub name: String,
    /// `campaign` | `plan` | `run`
    pub source: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TestRunDetail {
    pub run: TestRun,
    pub progress: RunProgress,
    /// Embedded preview of run items (capped at page max / 500). Use
    /// `GET .../runs/{id}/items` for full pagination; `progress.total` is authoritative.
    pub items: Vec<RunItemView>,
    /// Resolved milestone with source (additive; `run.milestone_id` stays the stored explicit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_milestone: Option<EffectiveMilestone>,
    /// True when stored `run.milestone_id` disagrees with plan/campaign-derived milestone.
    #[serde(default)]
    pub milestone_conflict: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateRun {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// MCP/CLI-compatible initial status (default draft; ignored when `start` is true).
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default = "default_run_source")]
    pub source: String,
    pub external_ref: Option<String>,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub meta: Value,
    pub plan_id: Option<Uuid>,
    #[serde(default)]
    pub suite_ids: Vec<Uuid>,
    #[serde(default)]
    pub case_ids: Vec<Uuid>,
    #[serde(default)]
    pub case_statuses: Vec<String>,
    #[serde(default)]
    pub tag_names: Vec<String>,
    /// When true, include every project case if no other selectors are set.
    #[serde(default)]
    pub include_all_cases: bool,
    /// Start the run immediately (status=in_progress) when creating with items.
    #[serde(default)]
    pub start: bool,
    /// Library configuration ids for matrix expansion (#238). Empty = no matrix
    /// (run items keep `configuration_id` NULL). Selected configs are grouped by
    /// group; the cartesian product across groups becomes run_configurations.
    #[serde(default)]
    pub configuration_ids: Vec<Uuid>,
    /// Optional milestone / release (#241).
    #[serde(default)]
    pub milestone_id: Option<Uuid>,
}

fn default_run_source() -> String {
    "manual".into()
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateRun {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub external_ref: Option<String>,
    #[schema(value_type = Object)]
    pub meta: Option<Value>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    /// Set to link; `null` clears. Omit to leave unchanged (#241).
    pub milestone_id: Option<Option<Uuid>>,
}

/// Admin abandon of a stuck `in_progress` / `running` run.
#[derive(Debug, Deserialize, ToSchema)]
pub struct AbandonRunRequest {
    /// Optional reason stored in `meta.cancel_message`.
    pub message: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateRunItem {
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct TestResult {
    pub id: Uuid,
    pub run_id: Uuid,
    pub case_id: Option<Uuid>,
    pub run_item_id: Option<Uuid>,
    pub status: String,
    pub message: String,
    pub source: String,
    pub external_id: Option<String>,
    pub duration_ms: Option<i32>,
    #[schema(value_type = Option<Object>)]
    pub raw: Option<Value>,
    pub assignee: Option<String>,
    pub elapsed_ms: Option<i32>,
    /// User who recorded this result (nullable for anonymous / CI ingest).
    pub executed_by: Option<Uuid>,
    /// Case version at the time of the result.
    pub case_version: Option<i32>,
    pub executed_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    /// Dataset row used for this result (#237). Distinct from legacy CI `dataset` TEXT.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataset_row_id: Option<Uuid>,
    /// Snapshot of parameter → value at execute time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Object>)]
    pub dataset_values: Option<Value>,
    /// Run matrix cell used for this result (#238). Distinct from legacy
    /// `environment` / `environment_vars` TEXT columns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_id: Option<Uuid>,
    /// Snapshot of configuration variable → value at execute time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Object>)]
    pub configuration_values: Option<Value>,
}

/// A result row enriched for history timelines (run name, executor, counts).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TestResultHistoryItem {
    pub result: TestResult,
    pub run_name: Option<String>,
    pub executed_by_name: Option<String>,
    pub executed_by_email: Option<String>,
    pub attachment_count: i64,
    pub defect_count: i64,
    pub steps: Vec<ResultStep>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CaseResultsSummary {
    pub case_id: Uuid,
    pub latest_status: Option<String>,
    pub latest_executed_at: Option<DateTime<Utc>>,
    pub total_results: i64,
    pub passed: i64,
    pub failed: i64,
    pub blocked: i64,
    pub skipped: i64,
    pub retest: i64,
    /// Pass rate over decided results (Passed / (Passed + Failed)).
    pub pass_rate: f64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CaseResultsPage {
    pub summary: CaseResultsSummary,
    pub items: Vec<TestResultHistoryItem>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct ResultStep {
    pub id: Uuid,
    pub result_id: Uuid,
    pub step_id: Option<Uuid>,
    pub position: i32,
    pub action: String,
    pub expected_result: String,
    pub status: String,
    pub actual_result: String,
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TestResultDetail {
    pub result: TestResult,
    pub steps: Vec<ResultStep>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateResultStep {
    pub step_id: Option<Uuid>,
    pub position: i32,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub expected_result: String,
    pub status: String,
    #[serde(default)]
    pub actual_result: String,
    #[serde(default)]
    pub comment: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateResult {
    pub case_id: Option<Uuid>,
    pub run_item_id: Option<Uuid>,
    pub status: String,
    #[serde(default)]
    pub message: String,
    #[serde(default = "default_manual")]
    pub source: String,
    pub raw: Option<Value>,
    pub assignee: Option<String>,
    pub elapsed_ms: Option<i32>,
    #[serde(default)]
    pub steps: Vec<CreateResultStep>,
    #[serde(default = "default_true")]
    pub sync_run_item: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RunItemExecution {
    pub item: RunItemView,
    pub steps: Vec<TestStep>,
    pub latest_result: Option<TestResultDetail>,
    /// Chronological result history for this run item (append-only timeline).
    #[serde(default)]
    pub history: Vec<TestResultHistoryItem>,
}

/// Legacy/simple bulk item used by MCP-friendly `POST .../results`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct IngestResultItem {
    pub case_id: Option<Uuid>,
    pub case_key: Option<String>,
    #[serde(default)]
    pub automation_id: Option<String>,
    pub status: String,
    #[serde(default)]
    pub message: String,
    #[serde(default = "default_source")]
    pub source: String,
    pub external_id: Option<String>,
    pub duration_ms: Option<i32>,
    pub raw: Option<Value>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BulkIngestResults {
    pub results: Vec<IngestResultItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkResultItem {
    pub status: String,
    #[serde(default)]
    pub message: String,
    pub case_id: Option<Uuid>,
    pub case_key: Option<String>,
    /// Explicit automation_id from JUnit/ingest properties (matched after case key).
    #[serde(default)]
    pub automation_id: Option<String>,
    pub external_id: Option<String>,
    pub title: Option<String>,
    pub duration_ms: Option<i32>,
    pub executed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    #[schema(value_type = Option<Object>)]
    pub raw: Option<Value>,
    /// In-run attempts (#317). Final item status should match the last attempt.
    /// Empty → DB trigger creates a single default attempt from the result row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attempts: Vec<crate::models::CreateResultAttempt>,
    /// Optional embedded attachments (base64) for the result / an attempt (#317).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<IngestAttachment>,
    /// CTRF / ingest-declared flake for this result (#318).
    #[serde(default)]
    pub flaky_marker: bool,
    /// Identity parameters (JSONB array of `{name,value,excluded?}`).
    #[serde(default = "default_parameters_json")]
    #[schema(value_type = Object)]
    pub parameters: Value,
    /// Suite / tag / file labels (JSONB object).
    #[serde(default = "default_labels_json")]
    #[schema(value_type = Object)]
    pub labels: Value,
    /// Precomputed identity key; trigger fills when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_key: Option<String>,
}

fn default_parameters_json() -> Value {
    Value::Array(vec![])
}

fn default_labels_json() -> Value {
    Value::Object(Default::default())
}

/// Attachment embedded in a Vulyk JSON / ingest result payload.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IngestAttachment {
    pub filename: String,
    #[serde(default = "default_ingest_content_type")]
    pub content_type: String,
    /// screenshot | video | trace | log | other (inferred when omitted).
    #[serde(default)]
    pub kind: Option<String>,
    pub content_base64: String,
    /// When set, attach as owner_type=attempt for that attempt_index.
    #[serde(default)]
    pub owner_attempt_index: Option<i32>,
}

fn default_ingest_content_type() -> String {
    "application/octet-stream".into()
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BulkResultsRequest {
    pub results: Vec<BulkResultItem>,
    /// Deprecated: results are append-only. When true with a matching external_id,
    /// a new history row is still inserted (never overwritten). Kept for API compat.
    #[serde(default)]
    pub upsert: bool,
    /// When true, report cases that would be auto-created without persisting creates.
    #[serde(default)]
    pub dry_run: bool,
}

/// Summary of a draft case auto-created (or that would be created under dry-run)
/// for an unmatched CI result.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AutoCreatedCaseSummary {
    /// Set when the case was actually persisted; `null` under dry-run.
    pub case_id: Option<Uuid>,
    /// Allocated Vulyk key when persisted; `null` under dry-run.
    pub key: Option<String>,
    pub title: String,
    pub automation_id: Option<String>,
    /// Lookup token that failed to match (case key / automation_id).
    pub matched_by: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BulkResultsResponse {
    pub inserted: i64,
    pub updated: i64,
    pub unmatched_case_keys: Vec<String>,
    pub job_id: Option<Uuid>,
    /// Duplicate `(external_id, status)` retries within the same run that were skipped.
    #[serde(default)]
    pub idempotent_replays: i64,
    /// Draft cases created (or previewed) for unmatched results under the project policy.
    #[serde(default)]
    pub auto_created_cases: Vec<AutoCreatedCaseSummary>,
    /// Echo of the request dry-run flag.
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct IngestRequest {
    /// `junit`, `vulyk_json`, `playwright_json`, `pytest_json`, `cucumber_json`, or `ctrf`
    pub format: String,
    /// Raw payload (XML or JSON text). Prefer multipart/file via CLI for large bodies.
    pub content: String,
    /// When true (or payload is large), enqueue a background job.
    #[serde(default)]
    pub async_mode: bool,
    #[serde(default = "default_ingest_source")]
    pub source: String,
    /// Optional CI actor / bot display name (stored on the run when provided).
    pub created_by_name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub environment: Option<Value>,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub artifacts: Option<Value>,
    /// When true, report cases that would be auto-created without persisting creates.
    #[serde(default)]
    pub dry_run: bool,
}

fn default_ingest_source() -> String {
    "junit".into()
}

#[derive(Debug, Serialize, ToSchema)]
pub struct IngestResponse {
    pub inserted: i64,
    pub updated: i64,
    pub unmatched_case_keys: Vec<String>,
    pub job_id: Option<Uuid>,
    pub parsed: i64,
    #[serde(default)]
    pub auto_created_cases: Vec<AutoCreatedCaseSummary>,
    #[serde(default)]
    pub dry_run: bool,
}

fn default_true() -> bool {
    true
}

fn default_manual() -> String {
    "manual".into()
}

fn default_source() -> String {
    "api".into()
}
