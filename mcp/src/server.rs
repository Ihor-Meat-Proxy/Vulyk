use rmcp::{
    handler::server::wrapper::Parameters, model::*, schemars, tool, tool_router,
    ErrorData as McpError,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::client::VulykClient;

#[derive(Clone)]
pub struct VulykMcp {
    client: VulykClient,
}

impl VulykMcp {
    pub fn new(client: VulykClient) -> Self {
        Self { client }
    }

    fn ok_json(value: Value) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![ContentBlock::text(
            value.to_string(),
        )]))
    }

    fn map_err(err: anyhow::Error) -> McpError {
        McpError::internal_error(err.to_string(), None)
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EmptyArgs {}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ProjectScoped {
    /// Project UUID.
    pub project_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetProjectArgs {
    /// Project UUID.
    pub project_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchCasesArgs {
    /// Project UUID.
    pub project_id: String,
    /// Free-text search over case title/key.
    #[serde(default)]
    pub q: Option<String>,
    /// Suite/folder UUID to scope results.
    #[serde(default)]
    pub suite_id: Option<String>,
    /// When true with suite_id, only cases directly in that folder.
    #[serde(default)]
    pub direct_only: Option<bool>,
    /// When true, only cases with no suite_id.
    #[serde(default)]
    pub unfiled_only: Option<bool>,
    /// Filter by tag name.
    #[serde(default)]
    pub tag: Option<String>,
    /// Case status filter (e.g. Active, Draft).
    #[serde(default)]
    pub status: Option<String>,
    /// Case priority filter (e.g. Critical, High, Medium, Low).
    #[serde(default)]
    pub priority: Option<String>,
    /// Sort key (API-defined; e.g. key, title, updated_at).
    #[serde(default)]
    pub sort: Option<String>,
    /// Max rows to return.
    #[serde(default)]
    pub limit: Option<i64>,
    /// Pagination offset.
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetCaseArgs {
    /// Project UUID.
    pub project_id: String,
    /// Test case UUID or display key.
    pub case_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateCaseArgs {
    /// Project UUID.
    pub project_id: String,
    /// Case title.
    pub title: String,
    /// Ignored — keys are allocated as PREFIX-N by the API.
    #[serde(default)]
    pub key: Option<String>,
    /// Suite/folder UUID to place the case in.
    #[serde(default)]
    pub suite_id: Option<String>,
    /// Longer case description / objective.
    #[serde(default)]
    pub description: Option<String>,
    /// Preconditions text.
    #[serde(default)]
    pub precondition: Option<String>,
    /// Priority (e.g. Critical, High, Medium, Low).
    #[serde(default)]
    pub priority: Option<String>,
    /// Steps payload as accepted by the cases API (JSON array/object).
    #[serde(default)]
    pub steps: Option<Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateCaseArgs {
    /// Project UUID.
    pub project_id: String,
    /// Test case UUID or display key.
    pub case_id: String,
    /// New title when set.
    #[serde(default)]
    pub title: Option<String>,
    /// New description when set.
    #[serde(default)]
    pub description: Option<String>,
    /// New precondition when set.
    #[serde(default)]
    pub precondition: Option<String>,
    /// New priority when set.
    #[serde(default)]
    pub priority: Option<String>,
    /// New case status when set (e.g. Active, Draft, Deprecated).
    #[serde(default)]
    pub status: Option<String>,
    /// Replacement steps payload when set.
    #[serde(default)]
    pub steps: Option<Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListRunsArgs {
    /// Project UUID.
    pub project_id: String,
    /// Run status filter (e.g. not_started, in_progress, completed).
    #[serde(default)]
    pub status: Option<String>,
    /// Max rows to return.
    #[serde(default)]
    pub limit: Option<i64>,
    /// Pagination offset.
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateRunArgs {
    /// Project UUID.
    pub project_id: String,
    /// Run display name.
    pub name: String,
    /// Optional run description.
    #[serde(default)]
    pub description: Option<String>,
    /// Initial status when not starting immediately.
    #[serde(default)]
    pub status: Option<String>,
    /// Provenance label (e.g. manual, ci, mcp).
    #[serde(default)]
    pub source: Option<String>,
    /// External system reference string.
    #[serde(default)]
    pub external_ref: Option<String>,
    /// Free-form metadata object stored on the run.
    #[serde(default)]
    pub meta: Option<Value>,
    /// Plan UUID to pull cases from.
    #[serde(default)]
    pub plan_id: Option<String>,
    /// Suite UUIDs whose cases to include.
    #[serde(default)]
    pub suite_ids: Option<Vec<String>>,
    /// Explicit case UUIDs/keys to include.
    #[serde(default)]
    pub case_ids: Option<Vec<String>>,
    /// Include cases matching these case statuses.
    #[serde(default)]
    pub case_statuses: Option<Vec<String>>,
    /// Include cases that have any of these tag names.
    #[serde(default)]
    pub tag_names: Option<Vec<String>>,
    /// When true, include every project case if no other selectors are set.
    #[serde(default)]
    pub include_all_cases: Option<bool>,
    /// Start the run immediately (status=in_progress) when creating with items.
    #[serde(default)]
    pub start: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RunIdArgs {
    /// Project UUID.
    pub project_id: String,
    /// Run UUID, unique slug, or display ID (e.g. `VQA-R-12`).
    pub run_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct IngestResultsArgs {
    /// Project UUID.
    pub project_id: String,
    /// Run UUID, slug, or display ID.
    pub run_id: String,
    /// Results payload as accepted by the ingest API.
    pub results: Value,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct AskTestsArgs {
    /// Project UUID.
    pub project_id: String,
    /// Natural-language question about the project's tests.
    pub question: String,
    /// Optional case UUIDs/keys to ground the answer.
    #[serde(default)]
    pub case_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListCaseResultsArgs {
    /// Test case UUID or display key.
    pub case_id: String,
    /// Optional project scope (uses project-scoped URL when set).
    #[serde(default)]
    pub project_id: Option<String>,
    /// Limit results to one run (UUID/slug/display ID).
    #[serde(default)]
    pub run_id: Option<String>,
    /// Filter: Untested | Passed | Failed | Blocked | Skipped | Retest
    #[serde(default)]
    pub status: Option<String>,
    /// Filter by executor user UUID.
    #[serde(default)]
    pub user_id: Option<String>,
    /// Max rows to return.
    #[serde(default)]
    pub limit: Option<i64>,
    /// Pagination offset.
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateRunArgs {
    /// Project UUID.
    pub project_id: String,
    /// Run UUID, slug, or display ID.
    pub run_id: String,
    /// New run name when set.
    #[serde(default)]
    pub name: Option<String>,
    /// New run status when set.
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DispatchCiArgs {
    /// CI config UUID (from list_ci_configs / project CI settings).
    pub ci_config_id: String,
    /// Provider-specific workflow inputs object.
    #[serde(default)]
    pub inputs: Option<Value>,
    /// Optional Vulyk run to attach; created automatically when omitted.
    #[serde(default)]
    pub run_id: Option<String>,
    /// Name for an auto-created run when run_id is omitted.
    #[serde(default)]
    pub run_name: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetDispatchArgs {
    /// CI dispatch UUID.
    pub dispatch_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GenerateCasesArgs {
    /// Project UUID.
    pub project_id: String,
    /// Free-text requirements (used when requirement_ids is empty).
    #[serde(default)]
    pub requirements_text: Option<String>,
    /// Existing requirement UUIDs to generate from.
    #[serde(default)]
    pub requirement_ids: Option<Vec<String>>,
    /// Target number of cases to generate.
    #[serde(default)]
    pub count: Option<u32>,
    /// Suite/folder UUID for persisted cases.
    #[serde(default)]
    pub suite_id: Option<String>,
    /// When true, persist generated drafts as cases.
    #[serde(default)]
    pub persist: Option<bool>,
    /// LLM/config UUID override.
    #[serde(default)]
    pub config_id: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GenerateCodeArgs {
    /// Project UUID.
    pub project_id: String,
    /// Case UUIDs/keys to generate automation for.
    pub case_ids: Vec<String>,
    /// `playwright` or `pytest` (default playwright).
    #[serde(default)]
    pub framework: Option<String>,
    /// LLM/config UUID override.
    #[serde(default)]
    pub config_id: Option<String>,
    /// When the project has multiple automation repos, select which to index.
    #[serde(default)]
    pub repo_id: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ChatArgs {
    /// Project UUID.
    pub project_id: String,
    /// User chat message.
    pub message: String,
    /// Prior chat turns as accepted by the chat API.
    #[serde(default)]
    pub history: Option<Value>,
    /// LLM/config UUID override.
    #[serde(default)]
    pub config_id: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ChatConfirmArgs {
    /// Project UUID.
    pub project_id: String,
    /// Full ChatConfirmRequest body (proposal + placement options).
    pub body: Value,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListRequirementsArgs {
    /// Project UUID.
    pub project_id: String,
    /// Free-text search over requirement title/key.
    #[serde(default)]
    pub q: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetRequirementArgs {
    /// Project UUID.
    pub project_id: String,
    /// Requirement UUID or display key.
    pub requirement_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateRequirementArgs {
    /// Project UUID.
    pub project_id: String,
    /// Requirement title.
    pub title: String,
    /// Longer requirement body.
    #[serde(default)]
    pub description: Option<String>,
    /// Acceptance criteria text.
    #[serde(default)]
    pub acceptance_criteria: Option<String>,
    /// Requirements folder UUID.
    #[serde(default)]
    pub folder_id: Option<String>,
    /// Provenance label (e.g. manual, import).
    #[serde(default)]
    pub source: Option<String>,
    /// External tracker key when linked.
    #[serde(default)]
    pub external_key: Option<String>,
    /// External tracker URL when linked.
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct LinkRequirementArgs {
    /// Project UUID.
    pub project_id: String,
    /// Test case UUID or display key.
    pub case_id: String,
    /// Requirement UUID or display key.
    pub requirement_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateCampaignArgs {
    /// Project UUID.
    pub project_id: String,
    /// Campaign name.
    pub name: String,
    /// Optional campaign description.
    #[serde(default)]
    pub description: Option<String>,
    /// Parent campaign UUID when nesting.
    #[serde(default)]
    pub parent_id: Option<String>,
    /// Sort order among siblings.
    #[serde(default)]
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetCampaignArgs {
    /// Project UUID.
    pub project_id: String,
    /// Campaign UUID or display_id (PREFIX-C-n).
    pub campaign_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListIterationsArgs {
    /// Project UUID.
    pub project_id: String,
    /// Limit to one campaign UUID/display_id.
    #[serde(default)]
    pub campaign_id: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetIterationArgs {
    /// Project UUID.
    pub project_id: String,
    /// Iteration UUID or display_id (PREFIX-IT-n).
    pub iteration_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateIterationArgs {
    /// Project UUID.
    pub project_id: String,
    /// Parent campaign UUID or display_id.
    pub campaign_id: String,
    /// Iteration name.
    pub name: String,
    /// External reference string.
    #[serde(default)]
    pub reference: Option<String>,
    /// Optional iteration description.
    #[serde(default)]
    pub description: Option<String>,
    /// Iteration status.
    #[serde(default)]
    pub status: Option<String>,
    /// Iteration mode.
    #[serde(default)]
    pub mode: Option<String>,
    /// Cadence label when scheduled.
    #[serde(default)]
    pub cadence: Option<String>,
    /// Case UUIDs/keys to include.
    #[serde(default)]
    pub case_ids: Option<Vec<String>>,
    /// Suite UUIDs whose cases to include.
    #[serde(default)]
    pub suite_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RepoIdArgs {
    /// Automation repository UUID.
    pub repo_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateAutomationRepoArgs {
    /// Display name for the automation repo.
    pub name: String,
    /// Git provider key (e.g. github, gitlab).
    pub provider: String,
    /// Clone/remote URL.
    pub remote_url: String,
    /// Default branch to track.
    #[serde(default)]
    pub branch: Option<String>,
    /// Subdirectory inside the repo to index.
    #[serde(default)]
    pub subpath: Option<String>,
    /// Read token for private remotes.
    #[serde(default)]
    pub token: Option<String>,
    /// Token used to trigger CI workflows.
    #[serde(default)]
    pub actions_token: Option<String>,
    /// Workflow file path for CI dispatch.
    #[serde(default)]
    pub ci_workflow_file: Option<String>,
    /// Git ref for the workflow file.
    #[serde(default)]
    pub ci_workflow_ref: Option<String>,
    /// How often to poll the remote (minutes).
    #[serde(default)]
    pub poll_interval_minutes: Option<i32>,
    /// Vulyk project UUIDs to attach this repo to.
    #[serde(default)]
    pub project_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReportRunArgs {
    /// Project UUID.
    pub project_id: String,
    /// Run UUID, slug, or display ID.
    pub run_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReportTrendsArgs {
    /// Project UUID.
    pub project_id: String,
    /// Max trend points / runs to include.
    #[serde(default)]
    pub limit: Option<i64>,
}

#[tool_router(server_handler)]
impl VulykMcp {
    #[tool(description = "List all Vulyk projects visible to the API token")]
    async fn list_projects(
        &self,
        Parameters(_args): Parameters<EmptyArgs>,
    ) -> Result<CallToolResult, McpError> {
        let value = self
            .client
            .get("/api/v1/projects")
            .await
            .map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Get a Vulyk project by UUID")]
    async fn get_project(
        &self,
        Parameters(args): Parameters<GetProjectArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Search/list test cases in a project. Filters: q, suite_id, direct_only, unfiled_only, tag, status, priority, sort, limit, offset."
    )]
    async fn search_cases(
        &self,
        Parameters(args): Parameters<SearchCasesArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut path = format!("/api/v1/projects/{}/cases", args.project_id);
        let mut qs = vec![];
        if let Some(q) = args.q {
            qs.push(format!("q={}", urlencoding_lite(&q)));
        }
        if let Some(suite_id) = args.suite_id {
            qs.push(format!("suite_id={suite_id}"));
        }
        if let Some(v) = args.direct_only {
            qs.push(format!("direct_only={v}"));
        }
        if let Some(v) = args.unfiled_only {
            qs.push(format!("unfiled_only={v}"));
        }
        if let Some(tag) = args.tag {
            qs.push(format!("tag={}", urlencoding_lite(&tag)));
        }
        if let Some(status) = args.status {
            qs.push(format!("status={}", urlencoding_lite(&status)));
        }
        if let Some(priority) = args.priority {
            qs.push(format!("priority={}", urlencoding_lite(&priority)));
        }
        if let Some(sort) = args.sort {
            qs.push(format!("sort={}", urlencoding_lite(&sort)));
        }
        if let Some(v) = args.limit {
            qs.push(format!("limit={v}"));
        }
        if let Some(v) = args.offset {
            qs.push(format!("offset={v}"));
        }
        if !qs.is_empty() {
            path.push('?');
            path.push_str(&qs.join("&"));
        }
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Read a test case with steps")]
    async fn get_case(
        &self,
        Parameters(args): Parameters<GetCaseArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/cases/{}",
            args.project_id, args.case_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Create a test case (optionally with steps)")]
    async fn create_case(
        &self,
        Parameters(args): Parameters<CreateCaseArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({
            "title": args.title,
        });
        if let Some(v) = args.suite_id {
            body["suite_id"] = json!(v);
        }
        if let Some(v) = args.description {
            body["description"] = json!(v);
        }
        if let Some(v) = args.precondition {
            body["precondition"] = json!(v);
        }
        if let Some(v) = args.priority {
            body["priority"] = json!(v);
        }
        if let Some(v) = args.steps {
            body["steps"] = v;
        }
        let path = format!("/api/v1/projects/{}/cases", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Update a test case")]
    async fn update_case(
        &self,
        Parameters(args): Parameters<UpdateCaseArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({});
        if let Some(v) = args.title {
            body["title"] = json!(v);
        }
        if let Some(v) = args.description {
            body["description"] = json!(v);
        }
        if let Some(v) = args.precondition {
            body["precondition"] = json!(v);
        }
        if let Some(v) = args.priority {
            body["priority"] = json!(v);
        }
        if let Some(v) = args.status {
            body["status"] = json!(v);
        }
        if let Some(v) = args.steps {
            body["steps"] = v;
        }
        let path = format!(
            "/api/v1/projects/{}/cases/{}",
            args.project_id, args.case_id
        );
        let value = self.client.put(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List suites/folders for a project (with case counts)")]
    async fn list_suites(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/suites", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List test runs for a project. Optional filters: status, limit, offset.")]
    async fn list_runs(
        &self,
        Parameters(args): Parameters<ListRunsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut path = format!("/api/v1/projects/{}/runs", args.project_id);
        let mut qs = vec![];
        if let Some(status) = args.status {
            qs.push(format!("status={}", urlencoding_lite(&status)));
        }
        if let Some(v) = args.limit {
            qs.push(format!("limit={v}"));
        }
        if let Some(v) = args.offset {
            qs.push(format!("offset={v}"));
        }
        if !qs.is_empty() {
            path.push('?');
            path.push_str(&qs.join("&"));
        }
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Get a test run by UUID, unique slug, or display ID (e.g. PREFIX-R-12). Returns run detail with progress and items."
    )]
    async fn get_run(
        &self,
        Parameters(args): Parameters<RunIdArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/runs/{}", args.project_id, args.run_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Create a test run. Accepts name plus optional description, status, suite_ids, case_ids, tag_names, include_all_cases, start, etc."
    )]
    async fn create_run(
        &self,
        Parameters(args): Parameters<CreateRunArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({ "name": args.name });
        if let Some(v) = args.description {
            body["description"] = json!(v);
        }
        if let Some(v) = args.status {
            body["status"] = json!(v);
        }
        if let Some(v) = args.source {
            body["source"] = json!(v);
        }
        if let Some(v) = args.external_ref {
            body["external_ref"] = json!(v);
        }
        if let Some(v) = args.meta {
            body["meta"] = v;
        }
        if let Some(v) = args.plan_id {
            body["plan_id"] = json!(v);
        }
        if let Some(v) = args.suite_ids {
            body["suite_ids"] = json!(v);
        }
        if let Some(v) = args.case_ids {
            body["case_ids"] = json!(v);
        }
        if let Some(v) = args.case_statuses {
            body["case_statuses"] = json!(v);
        }
        if let Some(v) = args.tag_names {
            body["tag_names"] = json!(v);
        }
        if let Some(v) = args.include_all_cases {
            body["include_all_cases"] = json!(v);
        }
        if let Some(v) = args.start {
            body["start"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/runs", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Update a test run name/status")]
    async fn update_run(
        &self,
        Parameters(args): Parameters<UpdateRunArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({});
        if let Some(v) = args.name {
            body["name"] = json!(v);
        }
        if let Some(v) = args.status {
            body["status"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/runs/{}", args.project_id, args.run_id);
        let value = self.client.put(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Mark a Vulyk test run as running (status only). Does NOT start CI — use dispatch_ci to trigger Jenkins/Forgejo/Gitea/Woodpecker/GitHub/GitLab pipelines."
    )]
    async fn trigger_run(
        &self,
        Parameters(args): Parameters<RunIdArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/runs/{}/trigger",
            args.project_id, args.run_id
        );
        let value = self
            .client
            .post(&path, json!({}))
            .await
            .map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List CI configs for a project (needed before dispatch_ci)")]
    async fn list_ci_configs(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/ci-configs", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Dispatch a CI pipeline for a config (GitHub, GitLab, Jenkins, Forgejo/Gitea, Woodpecker). Returns a CiDispatch including external_url (build/pipeline link) when the provider supplies one."
    )]
    async fn dispatch_ci(
        &self,
        Parameters(args): Parameters<DispatchCiArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({
            "inputs": args.inputs.unwrap_or(json!({})),
        });
        if let Some(v) = args.run_id {
            body["run_id"] = json!(v);
        }
        if let Some(v) = args.run_name {
            body["run_name"] = json!(v);
        }
        let path = format!("/api/v1/ci-configs/{}/dispatch", args.ci_config_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Get a CI dispatch by id. Response includes status, external_id, and external_url (build/pipeline link) for native providers."
    )]
    async fn get_dispatch(
        &self,
        Parameters(args): Parameters<GetDispatchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/ci-dispatches/{}", args.dispatch_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Generate test case drafts via LLM (POST …/llm/generate-cases). Provide requirements_text and/or requirement_ids; optional count, suite_id, persist, config_id."
    )]
    async fn generate_cases(
        &self,
        Parameters(args): Parameters<GenerateCasesArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({});
        if let Some(v) = args.requirements_text {
            body["requirements_text"] = json!(v);
        }
        if let Some(v) = args.requirement_ids {
            body["requirement_ids"] = json!(v);
        }
        if let Some(v) = args.count {
            body["count"] = json!(v);
        }
        if let Some(v) = args.suite_id {
            body["suite_id"] = json!(v);
        }
        if let Some(v) = args.persist {
            body["persist"] = json!(v);
        }
        if let Some(v) = args.config_id {
            body["config_id"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/llm/generate-cases", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Ingest bulk results into a run")]
    async fn ingest_results(
        &self,
        Parameters(args): Parameters<IngestResultsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/runs/{}/results",
            args.project_id, args.run_id
        );
        let value = self
            .client
            .post(&path, json!({ "results": args.results }))
            .await
            .map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List results for a run")]
    async fn list_results(
        &self,
        Parameters(args): Parameters<RunIdArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/runs/{}/results",
            args.project_id, args.run_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "List append-only result history for a test case across runs (filter by run, status, user; paginated). Statuses: Untested, Passed, Failed, Blocked, Skipped, Retest."
    )]
    async fn list_case_results(
        &self,
        Parameters(args): Parameters<ListCaseResultsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut path = if let Some(project_id) = args.project_id {
            format!(
                "/api/v1/projects/{}/cases/{}/results",
                project_id, args.case_id
            )
        } else {
            format!("/api/v1/cases/{}/results", args.case_id)
        };
        let mut qs = vec![];
        if let Some(v) = args.run_id {
            qs.push(format!("run_id={v}"));
        }
        if let Some(v) = args.status {
            qs.push(format!("status={}", urlencoding_lite(&v)));
        }
        if let Some(v) = args.user_id {
            qs.push(format!("user_id={v}"));
        }
        if let Some(v) = args.limit {
            qs.push(format!("limit={v}"));
        }
        if let Some(v) = args.offset {
            qs.push(format!("offset={v}"));
        }
        if !qs.is_empty() {
            path.push('?');
            path.push_str(&qs.join("&"));
        }
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Ask a natural-language question about the project's tests (LLM)")]
    async fn ask_tests(
        &self,
        Parameters(args): Parameters<AskTestsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({ "question": args.question });
        if let Some(ids) = args.case_ids {
            body["case_ids"] = json!(ids);
        }
        let path = format!("/api/v1/projects/{}/llm/ask", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Generate automation code (playwright or pytest) for case_ids via LLM. Optional repo_id when multiple automation repos are linked."
    )]
    async fn generate_code(
        &self,
        Parameters(args): Parameters<GenerateCodeArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({ "case_ids": args.case_ids });
        if let Some(v) = args.framework {
            body["framework"] = json!(v);
        }
        if let Some(v) = args.config_id {
            body["config_id"] = json!(v);
        }
        if let Some(v) = args.repo_id {
            body["repo_id"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/llm/generate-code", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "LLM chat propose: answer, clarify, or propose cases/requirements (POST …/llm/chat). Confirm with chat_confirm."
    )]
    async fn chat(
        &self,
        Parameters(args): Parameters<ChatArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({ "message": args.message });
        if let Some(v) = args.history {
            body["history"] = v;
        }
        if let Some(v) = args.config_id {
            body["config_id"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/llm/chat", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Confirm an LLM chat proposal (create proposed cases/requirements)")]
    async fn chat_confirm(
        &self,
        Parameters(args): Parameters<ChatConfirmArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/llm/chat/confirm", args.project_id);
        let value = self
            .client
            .post(&path, args.body)
            .await
            .map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List requirements for a project (optional title search q)")]
    async fn list_requirements(
        &self,
        Parameters(args): Parameters<ListRequirementsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut path = format!("/api/v1/projects/{}/requirements", args.project_id);
        if let Some(q) = args.q {
            path.push_str(&format!("?q={}", urlencoding_lite(&q)));
        }
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Get a requirement by id")]
    async fn get_requirement(
        &self,
        Parameters(args): Parameters<GetRequirementArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/requirements/{}",
            args.project_id, args.requirement_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Create a requirement")]
    async fn create_requirement(
        &self,
        Parameters(args): Parameters<CreateRequirementArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({ "title": args.title });
        if let Some(v) = args.description {
            body["description"] = json!(v);
        }
        if let Some(v) = args.acceptance_criteria {
            body["acceptance_criteria"] = json!(v);
        }
        if let Some(v) = args.folder_id {
            body["folder_id"] = json!(v);
        }
        if let Some(v) = args.source {
            body["source"] = json!(v);
        }
        if let Some(v) = args.external_key {
            body["external_key"] = json!(v);
        }
        if let Some(v) = args.url {
            body["url"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/requirements", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Link a case to a requirement")]
    async fn link_requirement(
        &self,
        Parameters(args): Parameters<LinkRequirementArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/requirements:link", args.project_id);
        let value = self
            .client
            .post(
                &path,
                json!({
                    "case_id": args.case_id,
                    "requirement_id": args.requirement_id,
                }),
            )
            .await
            .map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List campaigns for a project (display_id PREFIX-C-n never reused)")]
    async fn list_campaigns(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/campaigns", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Get a campaign by UUID or display_id (PREFIX-C-n)")]
    async fn get_campaign(
        &self,
        Parameters(args): Parameters<GetCampaignArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/campaigns/{}",
            args.project_id, args.campaign_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Create a campaign (gets never-reused PREFIX-C-n display_id)")]
    async fn create_campaign(
        &self,
        Parameters(args): Parameters<CreateCampaignArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({ "name": args.name });
        if let Some(v) = args.description {
            body["description"] = json!(v);
        }
        if let Some(v) = args.parent_id {
            body["parent_id"] = json!(v);
        }
        if let Some(v) = args.sort_order {
            body["sort_order"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/campaigns", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "List iterations for a project (optional campaign_id filter). Display ids are PREFIX-IT-n and never reused."
    )]
    async fn list_iterations(
        &self,
        Parameters(args): Parameters<ListIterationsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut path = format!("/api/v1/projects/{}/iterations", args.project_id);
        if let Some(cid) = args.campaign_id {
            path.push_str(&format!("?campaign_id={cid}"));
        }
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Get an iteration by UUID or display_id (PREFIX-IT-n)")]
    async fn get_iteration(
        &self,
        Parameters(args): Parameters<GetIterationArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/iterations/{}",
            args.project_id, args.iteration_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Create an iteration under a campaign (gets never-reused PREFIX-IT-n)")]
    async fn create_iteration(
        &self,
        Parameters(args): Parameters<CreateIterationArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({
            "campaign_id": args.campaign_id,
            "name": args.name,
        });
        if let Some(v) = args.reference {
            body["reference"] = json!(v);
        }
        if let Some(v) = args.description {
            body["description"] = json!(v);
        }
        if let Some(v) = args.status {
            body["status"] = json!(v);
        }
        if let Some(v) = args.mode {
            body["mode"] = json!(v);
        }
        if let Some(v) = args.cadence {
            body["cadence"] = json!(v);
        }
        if let Some(v) = args.case_ids {
            body["case_ids"] = json!(v);
        }
        if let Some(v) = args.suite_ids {
            body["suite_ids"] = json!(v);
        }
        let path = format!("/api/v1/projects/{}/iterations", args.project_id);
        let value = self.client.post(&path, body).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "List automation/source repositories linked to a project")]
    async fn list_repos(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/automation-repos", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Get an automation/source repository by id")]
    async fn get_repo(
        &self,
        Parameters(args): Parameters<RepoIdArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/automation-repos/{}", args.repo_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(
        description = "Create an automation/source repository and optionally link project_ids (multi-repo per project)."
    )]
    async fn create_repo(
        &self,
        Parameters(args): Parameters<CreateAutomationRepoArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut body = json!({
            "name": args.name,
            "provider": args.provider,
            "remote_url": args.remote_url,
        });
        if let Some(v) = args.branch {
            body["branch"] = json!(v);
        }
        if let Some(v) = args.subpath {
            body["subpath"] = json!(v);
        }
        if let Some(v) = args.token {
            body["token"] = json!(v);
        }
        if let Some(v) = args.actions_token {
            body["actions_token"] = json!(v);
        }
        if let Some(v) = args.ci_workflow_file {
            body["ci_workflow_file"] = json!(v);
        }
        if let Some(v) = args.ci_workflow_ref {
            body["ci_workflow_ref"] = json!(v);
        }
        if let Some(v) = args.poll_interval_minutes {
            body["poll_interval_minutes"] = json!(v);
        }
        if let Some(v) = args.project_ids {
            body["project_ids"] = json!(v);
        }
        let value = self
            .client
            .post("/api/v1/automation-repos", body)
            .await
            .map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Project reports dashboard (pass/fail overview)")]
    async fn report_dashboard(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/reports/dashboard", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Run summary report (by run UUID, slug, or display id)")]
    async fn report_run_summary(
        &self,
        Parameters(args): Parameters<ReportRunArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/reports/runs/{}/summary",
            args.project_id, args.run_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Full run report detail")]
    async fn report_run_detail(
        &self,
        Parameters(args): Parameters<ReportRunArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!(
            "/api/v1/projects/{}/reports/runs/{}",
            args.project_id, args.run_id
        );
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Trend report across recent runs")]
    async fn report_trends(
        &self,
        Parameters(args): Parameters<ReportTrendsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut path = format!("/api/v1/projects/{}/reports/trends", args.project_id);
        if let Some(v) = args.limit {
            path.push_str(&format!("?limit={v}"));
        }
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Requirement/case coverage report")]
    async fn report_coverage(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/reports/coverage", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }

    #[tool(description = "Flaky-test report for a project")]
    async fn report_flaky(
        &self,
        Parameters(args): Parameters<ProjectScoped>,
    ) -> Result<CallToolResult, McpError> {
        let path = format!("/api/v1/projects/{}/reports/flaky", args.project_id);
        let value = self.client.get(&path).await.map_err(Self::map_err)?;
        Self::ok_json(value)
    }
}

fn urlencoding_lite(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tool_success_tests {
    use std::net::SocketAddr;
    use std::time::Duration;

    use axum::{body::Bytes, http::StatusCode, routing::any, Router};
    use rmcp::handler::server::wrapper::Parameters;
    use serde::de::DeserializeOwned;
    use serde_json::{json, Value};

    use super::*;
    use crate::client::VulykClient;

    const ID: &str = "00000000-0000-4000-8000-000000000001";

    fn args<T: DeserializeOwned>(value: Value) -> Parameters<T> {
        Parameters(serde_json::from_value(value).expect("tool args JSON"))
    }

    async fn mock_ok_api() -> String {
        let app = Router::new().fallback(any(|_req: axum::extract::Request| async move {
            (StatusCode::OK, Bytes::from("{}"))
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr: SocketAddr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve");
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn every_mcp_tool_succeeds_against_ok_mock() {
        let base = mock_ok_api().await;
        let mcp = VulykMcp::new(VulykClient::from_parts(base, "test-token".into()));
        let mut failures = Vec::new();
        macro_rules! hit {
            ($name:literal, $fut:expr) => {{
                if let Err(err) = $fut.await {
                    failures.push(format!("{}: {err}", $name));
                }
            }};
        }

        hit!("list_projects", mcp.list_projects(args(json!({}))));
        hit!(
            "get_project",
            mcp.get_project(args(json!({ "project_id": ID })))
        );
        hit!(
            "search_cases",
            mcp.search_cases(args(json!({ "project_id": ID })))
        );
        hit!(
            "get_case",
            mcp.get_case(args(json!({ "project_id": ID, "case_id": ID })))
        );
        hit!(
            "create_case",
            mcp.create_case(args(json!({ "project_id": ID, "title": "t" })))
        );
        hit!(
            "update_case",
            mcp.update_case(args(json!({ "project_id": ID, "case_id": ID })))
        );
        hit!(
            "list_suites",
            mcp.list_suites(args(json!({ "project_id": ID })))
        );
        hit!(
            "list_runs",
            mcp.list_runs(args(json!({ "project_id": ID })))
        );
        hit!(
            "get_run",
            mcp.get_run(args(json!({ "project_id": ID, "run_id": ID })))
        );
        hit!(
            "create_run",
            mcp.create_run(args(json!({ "project_id": ID, "name": "r" })))
        );
        hit!(
            "update_run",
            mcp.update_run(args(json!({ "project_id": ID, "run_id": ID })))
        );
        hit!(
            "trigger_run",
            mcp.trigger_run(args(json!({ "project_id": ID, "run_id": ID })))
        );
        hit!(
            "list_ci_configs",
            mcp.list_ci_configs(args(json!({ "project_id": ID })))
        );
        hit!(
            "dispatch_ci",
            mcp.dispatch_ci(args(json!({ "ci_config_id": ID })))
        );
        hit!(
            "get_dispatch",
            mcp.get_dispatch(args(json!({ "dispatch_id": ID })))
        );
        hit!(
            "generate_cases",
            mcp.generate_cases(args(json!({ "project_id": ID })))
        );
        hit!(
            "ingest_results",
            mcp.ingest_results(args(json!({
                "project_id": ID,
                "run_id": ID,
                "results": []
            })))
        );
        hit!(
            "list_results",
            mcp.list_results(args(json!({ "project_id": ID, "run_id": ID })))
        );
        hit!(
            "list_case_results",
            mcp.list_case_results(args(json!({ "case_id": ID, "project_id": ID })))
        );
        hit!(
            "ask_tests",
            mcp.ask_tests(args(json!({ "project_id": ID, "question": "q" })))
        );
        hit!(
            "generate_code",
            mcp.generate_code(args(json!({ "project_id": ID, "case_ids": [ID] })))
        );
        hit!(
            "chat",
            mcp.chat(args(json!({ "project_id": ID, "message": "m" })))
        );
        hit!(
            "chat_confirm",
            mcp.chat_confirm(args(json!({ "project_id": ID, "body": {} })))
        );
        hit!(
            "list_requirements",
            mcp.list_requirements(args(json!({ "project_id": ID })))
        );
        hit!(
            "get_requirement",
            mcp.get_requirement(args(json!({ "project_id": ID, "requirement_id": ID })))
        );
        hit!(
            "create_requirement",
            mcp.create_requirement(args(json!({ "project_id": ID, "title": "t" })))
        );
        hit!(
            "link_requirement",
            mcp.link_requirement(args(json!({
                "project_id": ID,
                "requirement_id": ID,
                "case_id": ID
            })))
        );
        hit!(
            "list_campaigns",
            mcp.list_campaigns(args(json!({ "project_id": ID })))
        );
        hit!(
            "get_campaign",
            mcp.get_campaign(args(json!({ "project_id": ID, "campaign_id": ID })))
        );
        hit!(
            "create_campaign",
            mcp.create_campaign(args(json!({ "project_id": ID, "name": "c" })))
        );
        hit!(
            "list_iterations",
            mcp.list_iterations(args(json!({ "project_id": ID })))
        );
        hit!(
            "get_iteration",
            mcp.get_iteration(args(json!({ "project_id": ID, "iteration_id": ID })))
        );
        hit!(
            "create_iteration",
            mcp.create_iteration(args(
                json!({ "project_id": ID, "name": "i", "campaign_id": ID })
            ))
        );
        hit!(
            "list_repos",
            mcp.list_repos(args(json!({ "project_id": ID })))
        );
        hit!("get_repo", mcp.get_repo(args(json!({ "repo_id": ID }))));
        hit!(
            "create_repo",
            mcp.create_repo(args(json!({
                "name": "repo",
                "provider": "github",
                "remote_url": "https://example.com/r.git"
            })))
        );
        hit!(
            "report_dashboard",
            mcp.report_dashboard(args(json!({ "project_id": ID })))
        );
        hit!(
            "report_run_summary",
            mcp.report_run_summary(args(json!({ "project_id": ID, "run_id": ID })))
        );
        hit!(
            "report_run_detail",
            mcp.report_run_detail(args(json!({ "project_id": ID, "run_id": ID })))
        );
        hit!(
            "report_trends",
            mcp.report_trends(args(json!({ "project_id": ID })))
        );
        hit!(
            "report_coverage",
            mcp.report_coverage(args(json!({ "project_id": ID })))
        );
        hit!(
            "report_flaky",
            mcp.report_flaky(args(json!({ "project_id": ID })))
        );

        assert!(
            failures.is_empty(),
            "MCP tool success failures:\n{}",
            failures.join("\n")
        );
    }
}

/// Negative / adversarial tool-arg coverage (Part of #368).
///
/// Auth failures are covered in `mcp/tests/client_unit.rs`. This module covers
/// missing required fields, wrong JSON types at the shared serde boundary, and
/// that sample tools map mock API 4xx into `Err` without panicking (no real
/// network).
#[cfg(test)]
mod tool_negative_tests {
    use std::net::SocketAddr;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use axum::{body::Bytes, http::StatusCode, routing::any, Router};
    use rmcp::handler::server::wrapper::Parameters;
    use serde::de::DeserializeOwned;
    use serde_json::{json, Value};

    use super::*;
    use crate::client::VulykClient;

    fn try_args<T: DeserializeOwned>(value: Value) -> Result<Parameters<T>, String> {
        serde_json::from_value(value)
            .map(Parameters)
            .map_err(|err| err.to_string())
    }

    fn assert_rejects<T: DeserializeOwned>(label: &str, value: Value) {
        match try_args::<T>(value) {
            Ok(_) => panic!("{label}: expected serde rejection, got Ok"),
            Err(err) => assert!(!err.is_empty(), "{label}: empty serde error"),
        }
    }

    /// Shared arg structs reject missing required fields before any HTTP call.
    #[test]
    fn missing_required_tool_args_fail_to_deserialize() {
        assert_rejects::<GetProjectArgs>("get_project missing project_id", json!({}));
        assert_rejects::<GetCaseArgs>("get_case missing case_id", json!({ "project_id": "p" }));
        assert_rejects::<CreateCaseArgs>("create_case missing title", json!({ "project_id": "p" }));
        assert_rejects::<CreateCaseArgs>("create_case missing project_id", json!({ "title": "t" }));
        assert_rejects::<CreateRunArgs>("create_run missing name", json!({ "project_id": "p" }));
        assert_rejects::<RunIdArgs>("get_run missing run_id", json!({ "project_id": "p" }));
        assert_rejects::<IngestResultsArgs>(
            "ingest_results missing results",
            json!({ "project_id": "p", "run_id": "r" }),
        );
        assert_rejects::<AskTestsArgs>("ask_tests missing question", json!({ "project_id": "p" }));
        assert_rejects::<GenerateCodeArgs>(
            "generate_code missing case_ids",
            json!({ "project_id": "p" }),
        );
        assert_rejects::<ChatArgs>("chat missing message", json!({ "project_id": "p" }));
        assert_rejects::<ChatConfirmArgs>(
            "chat_confirm missing body",
            json!({ "project_id": "p" }),
        );
        assert_rejects::<LinkRequirementArgs>(
            "link_requirement missing case_id",
            json!({ "project_id": "p", "requirement_id": "r" }),
        );
        assert_rejects::<CreateIterationArgs>(
            "create_iteration missing campaign_id",
            json!({ "project_id": "p", "name": "i" }),
        );
        assert_rejects::<CreateAutomationRepoArgs>(
            "create_repo missing remote_url",
            json!({ "name": "r", "provider": "github" }),
        );
        assert_rejects::<DispatchCiArgs>("dispatch_ci missing ci_config_id", json!({}));
        assert_rejects::<GetDispatchArgs>("get_dispatch missing dispatch_id", json!({}));
        assert_rejects::<ReportRunArgs>(
            "report_run_summary missing run_id",
            json!({ "project_id": "p" }),
        );
    }

    /// Wrong JSON types at the Parameters serde boundary (shared across tools).
    #[test]
    fn wrong_type_tool_args_fail_to_deserialize() {
        // UUID/string fields must be strings, not numbers/objects/arrays.
        assert_rejects::<GetProjectArgs>("project_id number", json!({ "project_id": 12345 }));
        assert_rejects::<GetProjectArgs>(
            "project_id object",
            json!({ "project_id": { "id": "x" } }),
        );
        assert_rejects::<GetCaseArgs>(
            "case_id array",
            json!({ "project_id": "p", "case_id": ["c"] }),
        );
        assert_rejects::<CreateCaseArgs>(
            "title boolean",
            json!({ "project_id": "p", "title": true }),
        );

        // Numeric optionals reject strings / objects.
        assert_rejects::<SearchCasesArgs>(
            "limit string",
            json!({ "project_id": "p", "limit": "ten" }),
        );
        assert_rejects::<SearchCasesArgs>(
            "offset object",
            json!({ "project_id": "p", "offset": { "n": 1 } }),
        );
        assert_rejects::<SearchCasesArgs>(
            "direct_only string",
            json!({ "project_id": "p", "direct_only": "yes" }),
        );

        // Arrays must be arrays of strings, not a bare string / number array.
        assert_rejects::<GenerateCodeArgs>(
            "case_ids string",
            json!({ "project_id": "p", "case_ids": "not-an-array" }),
        );
        assert_rejects::<GenerateCodeArgs>(
            "case_ids number elems",
            json!({ "project_id": "p", "case_ids": [1, 2] }),
        );
        assert_rejects::<AskTestsArgs>(
            "case_ids object",
            json!({ "project_id": "p", "question": "q", "case_ids": { "id": "c" } }),
        );

        // Nested Value fields still require the right container shape where typed.
        assert_rejects::<GenerateCasesArgs>(
            "count string",
            json!({ "project_id": "p", "count": "five" }),
        );
        assert_rejects::<CreateCampaignArgs>(
            "sort_order string",
            json!({ "project_id": "p", "name": "c", "sort_order": "first" }),
        );
        assert_rejects::<CreateAutomationRepoArgs>(
            "poll_interval_minutes string",
            json!({
                "name": "r",
                "provider": "github",
                "remote_url": "https://example.com/r.git",
                "poll_interval_minutes": "often"
            }),
        );
        assert_rejects::<IngestResultsArgs>(
            "results must be present as Value but project_id wrong type",
            json!({ "project_id": false, "run_id": "r", "results": [] }),
        );
    }

    async fn mock_api_with_status(status: StatusCode, hits: Arc<AtomicUsize>) -> String {
        let app = Router::new().fallback(any(move |_req: axum::extract::Request| {
            let hits = hits.clone();
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                (status, Bytes::from(r#"{"error":"bad request"}"#))
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr: SocketAddr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve");
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        format!("http://{addr}")
    }

    /// Sample tools with required fields: API 4xx → Err, never panic; traffic
    /// stays on the local mock (no real Vulyk / LLM network).
    #[tokio::test]
    async fn sample_tools_return_err_on_mock_client_error_without_panic() {
        let hits = Arc::new(AtomicUsize::new(0));
        let base = mock_api_with_status(StatusCode::BAD_REQUEST, hits.clone()).await;
        let mcp = VulykMcp::new(VulykClient::from_parts(base, "test-token".into()));
        let id = "00000000-0000-4000-8000-000000000001";

        let mut failures = Vec::new();
        macro_rules! hit_err {
            ($name:literal, $fut:expr) => {{
                match $fut.await {
                    Ok(_) => failures.push(format!("{}: expected Err, got Ok", $name)),
                    Err(_) => {}
                }
            }};
        }

        hit_err!(
            "get_project",
            mcp.get_project(Parameters(GetProjectArgs {
                project_id: id.into(),
            }))
        );
        hit_err!(
            "create_case",
            mcp.create_case(Parameters(CreateCaseArgs {
                project_id: id.into(),
                title: "neg".into(),
                key: None,
                suite_id: None,
                description: None,
                precondition: None,
                priority: None,
                steps: None,
            }))
        );
        hit_err!(
            "search_cases",
            mcp.search_cases(Parameters(SearchCasesArgs {
                project_id: id.into(),
                q: Some("' OR '1'='1".into()),
                suite_id: None,
                direct_only: None,
                unfiled_only: None,
                tag: None,
                status: None,
                priority: None,
                sort: None,
                limit: Some(-1),
                offset: Some(0),
            }))
        );
        hit_err!(
            "generate_code",
            mcp.generate_code(Parameters(GenerateCodeArgs {
                project_id: id.into(),
                case_ids: vec![id.into()],
                framework: Some("playwright".into()),
                config_id: None,
                repo_id: None,
            }))
        );
        hit_err!(
            "ingest_results",
            mcp.ingest_results(Parameters(IngestResultsArgs {
                project_id: id.into(),
                run_id: id.into(),
                results: json!([{ "status": "not-a-real-status" }]),
            }))
        );
        hit_err!(
            "dispatch_ci",
            mcp.dispatch_ci(Parameters(DispatchCiArgs {
                ci_config_id: id.into(),
                inputs: Some(json!({ "branch": 123 })),
                run_id: None,
                run_name: None,
            }))
        );
        hit_err!(
            "chat",
            mcp.chat(Parameters(ChatArgs {
                project_id: id.into(),
                message: "<script>alert(1)</script>".into(),
                history: None,
                config_id: None,
            }))
        );

        assert!(
            failures.is_empty(),
            "MCP negative tool failures:\n{}",
            failures.join("\n")
        );
        assert!(
            hits.load(Ordering::SeqCst) >= 7,
            "expected local mock to receive tool HTTP calls, got {}",
            hits.load(Ordering::SeqCst)
        );
    }

    /// Deserialization failures must happen before any HTTP; prove with a mock
    /// that would record hits if tools were invoked.
    #[tokio::test]
    async fn rejected_args_never_reach_http_mock() {
        let hits = Arc::new(AtomicUsize::new(0));
        let base = mock_api_with_status(StatusCode::OK, hits.clone()).await;
        // Client exists only to show we are not calling through it for bad args.
        let _mcp = VulykMcp::new(VulykClient::from_parts(base, "test-token".into()));

        assert!(try_args::<CreateCaseArgs>(json!({ "project_id": "p" })).is_err());
        assert!(try_args::<GenerateCodeArgs>(json!({
            "project_id": "p",
            "case_ids": "oops"
        }))
        .is_err());
        assert!(try_args::<SearchCasesArgs>(json!({
            "project_id": "p",
            "limit": "nope"
        }))
        .is_err());

        // Give the mock a moment; hits must stay zero (no tool call issued).
        tokio::time::sleep(Duration::from_millis(30)).await;
        assert_eq!(
            hits.load(Ordering::SeqCst),
            0,
            "serde-rejected args must not trigger HTTP"
        );
    }

    /// Empty strings satisfy serde `String` (unlike missing/wrong-type) but are
    /// not valid UUIDs; tools must return Err from the HTTP layer without panic.
    #[tokio::test]
    async fn empty_string_ids_deserialize_then_err_on_http() {
        let empty_project = try_args::<GetProjectArgs>(json!({ "project_id": "" }))
            .expect("empty project_id is still a string for serde");
        assert_eq!(empty_project.0.project_id, "");

        let empty_case = try_args::<GetCaseArgs>(json!({
            "project_id": "",
            "case_id": ""
        }))
        .expect("empty case ids deserialize");
        assert_eq!(empty_case.0.case_id, "");

        let whitespace = try_args::<RunIdArgs>(json!({
            "project_id": "   ",
            "run_id": "   "
        }))
        .expect("whitespace ids deserialize");
        assert_eq!(whitespace.0.run_id, "   ");

        let hits = Arc::new(AtomicUsize::new(0));
        let base = mock_api_with_status(StatusCode::BAD_REQUEST, hits.clone()).await;
        let mcp = VulykMcp::new(VulykClient::from_parts(base, "test-token".into()));

        assert!(
            mcp.get_project(empty_project).await.is_err(),
            "empty project_id must Err via HTTP"
        );
        assert!(
            mcp.get_case(empty_case).await.is_err(),
            "empty case_id must Err via HTTP"
        );
        assert!(
            mcp.get_run(whitespace).await.is_err(),
            "whitespace run_id must Err via HTTP"
        );
        assert!(
            hits.load(Ordering::SeqCst) >= 3,
            "empty/whitespace ids must still reach the local mock"
        );
    }
}
