use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LlmConfigPublic {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub provider: String,
    pub name: String,
    pub base_url: Option<String>,
    pub model: String,
    pub has_api_key: bool,
    pub extra: Value,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct LlmConfigRow {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub provider: String,
    pub name: String,
    pub base_url: Option<String>,
    pub model: String,
    pub api_key_ciphertext: Option<Vec<u8>>,
    pub api_key_nonce: Option<Vec<u8>>,
    pub extra: Value,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LlmConfigRow {
    pub fn to_public(&self) -> LlmConfigPublic {
        LlmConfigPublic {
            id: self.id,
            project_id: self.project_id,
            provider: self.provider.clone(),
            name: self.name.clone(),
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            has_api_key: self.api_key_ciphertext.is_some(),
            extra: self.extra.clone(),
            is_default: self.is_default,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateLlmConfig {
    pub provider: String,
    pub name: String,
    pub base_url: Option<String>,
    #[serde(default)]
    pub model: String,
    pub api_key: Option<String>,
    #[serde(default = "default_extra")]
    pub extra: Value,
    #[serde(default)]
    pub is_default: bool,
    /// When true, store as a global config (`project_id IS NULL`) available to all projects.
    #[serde(default)]
    pub global: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateLlmConfig {
    pub name: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    /// Set to empty string to clear the stored key.
    pub api_key: Option<String>,
    pub extra: Option<Value>,
    pub is_default: Option<bool>,
}

fn default_extra() -> Value {
    Value::Object(Default::default())
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema, Default)]
pub struct LlmContextSelection {
    /// Free-text requirements (merged with resolved requirement_ids).
    #[serde(default)]
    pub requirements_text: String,
    #[serde(default)]
    pub requirement_ids: Vec<Uuid>,
    /// Existing cases to include as examples / coverage context.
    #[serde(default)]
    pub case_ids: Vec<Uuid>,
    /// Linked automation repo whose indexed files may be included.
    pub repo_id: Option<Uuid>,
    /// Restrict repo files to these exact paths (when non-empty, include/exclude ignored).
    #[serde(default)]
    pub file_paths: Vec<String>,
    /// Path include filters (exact path or prefix ending with `/`).
    #[serde(default)]
    pub include_paths: Vec<String>,
    /// Path exclude filters (exact path or prefix ending with `/`).
    #[serde(default)]
    pub exclude_paths: Vec<String>,
    /// Optional BM25 query when selecting repo files without explicit paths.
    #[serde(default)]
    pub repo_query: Option<String>,
    /// Uploaded project documents (text/markdown MVP).
    #[serde(default)]
    pub document_ids: Vec<Uuid>,
    /// Soft token budget for assembly / preview (default 8000).
    pub token_budget: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GenerateCasesRequest {
    /// Free-text requirements (used when requirement_ids is empty).
    #[serde(default)]
    pub requirements_text: String,
    #[serde(default)]
    pub requirement_ids: Vec<Uuid>,
    /// Existing cases to include as context (#245).
    #[serde(default)]
    pub case_ids: Vec<Uuid>,
    /// Linked automation repo for indexed file context (#245).
    pub repo_id: Option<Uuid>,
    #[serde(default)]
    pub file_paths: Vec<String>,
    #[serde(default)]
    pub include_paths: Vec<String>,
    #[serde(default)]
    pub exclude_paths: Vec<String>,
    #[serde(default)]
    pub repo_query: Option<String>,
    /// Uploaded project document ids (#245).
    #[serde(default)]
    pub document_ids: Vec<Uuid>,
    /// Soft token budget when assembling context (default 8000).
    pub token_budget: Option<i64>,
    #[serde(default = "default_count")]
    pub count: u32,
    pub suite_id: Option<Uuid>,
    /// When true, persist generated drafts as cases (still reviewable).
    #[serde(default)]
    pub persist: bool,
    /// When true with persist, skip drafts that are highly similar to an existing
    /// case/draft (same threshold as review Similar / `duplicate_warning`).
    #[serde(default)]
    pub skip_similar: bool,
    pub config_id: Option<Uuid>,
}

impl GenerateCasesRequest {
    pub fn context_selection(&self) -> LlmContextSelection {
        LlmContextSelection {
            requirements_text: self.requirements_text.clone(),
            requirement_ids: self.requirement_ids.clone(),
            case_ids: self.case_ids.clone(),
            repo_id: self.repo_id,
            file_paths: self.file_paths.clone(),
            include_paths: self.include_paths.clone(),
            exclude_paths: self.exclude_paths.clone(),
            repo_query: self.repo_query.clone(),
            document_ids: self.document_ids.clone(),
            token_budget: self.token_budget,
        }
    }
}

fn default_count() -> u32 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LlmContextItemKind {
    RequirementsText,
    Requirement,
    Case,
    RepoFile,
    Document,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LlmContextPreviewItem {
    pub kind: LlmContextItemKind,
    /// Requirement / case / document UUID when applicable.
    pub id: Option<Uuid>,
    /// Repo file path or document/requirement/case label.
    pub path: Option<String>,
    pub title: Option<String>,
    pub approx_tokens: i64,
    pub selected: bool,
    /// True when content was truncated to fit caps / budget.
    #[serde(default)]
    pub truncated: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LlmContextPreviewResponse {
    pub items: Vec<LlmContextPreviewItem>,
    pub total_approx_tokens: i64,
    pub selected_approx_tokens: i64,
    pub token_budget: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct LlmContextPreset {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    #[schema(value_type = Object)]
    pub payload: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateLlmContextPreset {
    pub name: String,
    /// Stored selection (same shape as context-preview / generate-cases context fields).
    #[schema(value_type = Object)]
    pub payload: Value,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateLlmContextPreset {
    pub name: Option<String>,
    #[schema(value_type = Object)]
    pub payload: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct ProjectDocument {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub content_type: String,
    /// Omitted from list responses when empty; always present on create/get.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content: String,
    pub size_bytes: i32,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateProjectDocument {
    pub name: String,
    /// `text/plain` or `text/markdown` (aliases accepted).
    #[serde(default = "default_doc_content_type")]
    pub content_type: String,
    pub content: String,
}

fn default_doc_content_type() -> String {
    "text/plain".into()
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct GeneratedCaseDraft {
    pub key: String,
    pub title: String,
    pub description: String,
    pub precondition: String,
    pub priority: String,
    pub steps: Vec<crate::models::CreateStep>,
}

/// Near-duplicate hit found while generating cases (#624).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct GenerateSimilarWarning {
    pub draft_title: String,
    pub neighbor_case_id: Uuid,
    pub neighbor_key: String,
    pub neighbor_title: String,
    /// Combined similarity in `[0, 1]` (higher = closer).
    pub score: f64,
    /// True when this draft was not persisted because `skip_similar` was set.
    pub skipped: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenerateCasesResponse {
    pub provider: String,
    pub model: String,
    pub drafts: Vec<GeneratedCaseDraft>,
    pub persisted: Vec<crate::models::TestCaseDetail>,
    /// Drafts that matched an existing case/draft above the duplicate threshold.
    #[serde(default)]
    pub similar_warnings: Vec<GenerateSimilarWarning>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GenerateCodeRequest {
    pub case_ids: Vec<Uuid>,
    #[serde(default = "default_framework")]
    pub framework: String,
    pub config_id: Option<Uuid>,
    /// When the project has multiple automation repos, select which to index.
    pub repo_id: Option<Uuid>,
}

fn default_framework() -> String {
    "playwright".into()
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenerateCodeResponse {
    pub provider: String,
    pub model: String,
    pub framework: String,
    pub code: String,
    /// Repo files included in the LLM prompt (empty when no automation repo).
    #[serde(default)]
    pub context_files: Vec<crate::models::ContextFileRef>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AskTestsRequest {
    pub question: String,
    #[serde(default)]
    pub case_ids: Vec<Uuid>,
    pub config_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AskTestsResponse {
    pub provider: String,
    pub model: String,
    pub answer: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DiffPreviewRequest {
    pub repo_id: Uuid,
    /// Compare base (e.g. `main`). Ignored when `pull_number` is set (uses PR target).
    #[serde(default)]
    pub base_ref: Option<String>,
    /// Compare head (branch or SHA). Ignored when `pull_number` is set (uses PR head).
    #[serde(default)]
    pub head_ref: Option<String>,
    /// Open PR/MR number (GitHub/Gitea/Forgejo) or MR iid (GitLab).
    pub pull_number: Option<i64>,
    #[serde(default)]
    pub include_paths: Vec<String>,
    #[serde(default)]
    pub exclude_paths: Vec<String>,
    /// Soft token budget for the preview selection (default 8000).
    pub token_budget: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DiffPreviewResponse {
    pub base_ref: String,
    pub head_ref: String,
    pub base_sha: Option<String>,
    pub head_sha: Option<String>,
    pub pull_number: Option<i64>,
    pub pull_url: Option<String>,
    pub files: Vec<crate::services::automation_repo_diff::DiffFileEntry>,
    pub selected_files: Vec<crate::services::automation_repo_diff::DiffFileEntry>,
    pub total_approx_tokens: i64,
    pub selected_approx_tokens: i64,
    pub token_budget: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GenerateCasesFromDiffRequest {
    pub repo_id: Uuid,
    #[serde(default)]
    pub base_ref: Option<String>,
    #[serde(default)]
    pub head_ref: Option<String>,
    pub pull_number: Option<i64>,
    #[serde(default)]
    pub include_paths: Vec<String>,
    #[serde(default)]
    pub exclude_paths: Vec<String>,
    pub token_budget: Option<i64>,
    #[serde(default = "default_count")]
    pub count: u32,
    pub suite_id: Option<Uuid>,
    #[serde(default = "default_persist_true")]
    pub persist: bool,
    pub config_id: Option<Uuid>,
    /// Extra free-text guidance appended after the diff.
    #[serde(default)]
    pub extra_instructions: String,
}

fn default_persist_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct CaseGenerationSource {
    pub case_id: Uuid,
    pub source: String,
    pub repo_id: Option<Uuid>,
    /// Git host for the diff path (`github` / `gitlab` / …). Not the LLM vendor.
    pub provider: String,
    pub pull_number: Option<i32>,
    pub pull_url: Option<String>,
    pub base_ref: String,
    pub head_ref: String,
    pub commit_sha: Option<String>,
    pub included_paths: Vec<String>,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub meta: serde_json::Value,
    /// LLM vendor id (`mock`, `openai`, `openrouter`, …).
    #[serde(default)]
    pub llm_provider: String,
    /// Model id that produced the case.
    #[serde(default)]
    pub llm_model: String,
    /// Optional FK to the project/global `llm_configs` row used at generation time.
    pub llm_config_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// Draft case awaiting AI review (`GET …/llm/review-queue`).
#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewQueueItem {
    pub case: crate::models::TestCase,
    pub steps: Vec<crate::models::TestStep>,
    pub generation: CaseGenerationSource,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ReviewQueueQuery {
    /// Filter by generation source: `requirements` | `diff` | `chat` | `other`.
    pub source: Option<String>,
    /// Filter by exact `llm_model`.
    pub model: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Structured field-level comparison for similar-case review.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CaseFieldDiff {
    pub field: String,
    pub left: String,
    pub right: String,
    pub changed: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SimilarCaseNeighbor {
    pub case: crate::models::TestCase,
    /// Combined FTS / trigram similarity in `[0, 1]` (higher = closer).
    pub score: f64,
    /// True when score suggests a likely duplicate (≥ 0.85 or exact title match).
    pub duplicate_warning: bool,
    pub field_diffs: Vec<CaseFieldDiff>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SimilarCasesResponse {
    pub case_id: Uuid,
    pub neighbors: Vec<SimilarCaseNeighbor>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReviewQueueBulkItem {
    pub case_id: Uuid,
    /// Optional title patch applied before accept.
    pub title: Option<String>,
    pub description: Option<String>,
    pub precondition: Option<String>,
    pub priority: Option<String>,
    pub steps: Option<Vec<crate::models::CreateStep>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReviewQueueBulkRequest {
    /// `accept` sets status `ready` (after optional per-item patches).
    /// `reject` **deletes** the draft case (clear “discard from queue” semantics;
    /// use normal case APIs to deprecate already-accepted cases).
    pub action: String,
    pub items: Vec<ReviewQueueBulkItem>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewQueueBulkResponse {
    pub action: String,
    pub affected: i64,
    pub case_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenerateCasesFromDiffResponse {
    pub provider: String,
    pub model: String,
    pub drafts: Vec<GeneratedCaseDraft>,
    pub persisted: Vec<crate::models::TestCaseDetail>,
    pub generation: Option<CaseGenerationSource>,
    pub selected_files: Vec<crate::services::automation_repo_diff::DiffFileEntry>,
    pub selected_approx_tokens: i64,
    pub head_sha: Option<String>,
    pub base_ref: String,
    pub head_ref: String,
    pub pull_number: Option<i64>,
    pub pull_url: Option<String>,
}
