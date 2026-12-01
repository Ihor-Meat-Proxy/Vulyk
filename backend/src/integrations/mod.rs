//! External system adapters: ALM (W6/#247) + CI providers (W5).
//!
//! ALM clients talk to OpenProject / Jira / GitHub Issues (and later GitLab /
//! Linear / Azure Boards) over HTTP. This repository never opens PRs, issues,
//! or commits against those upstreams from agent workflows.
//!
//! CI adapters dispatch GitHub/Forgejo/Gitea Actions, GitLab, Jenkins, Woodpecker
//! and verify webhooks where applicable.

pub mod ci;
pub mod forgejo;
pub mod github;
pub mod github_issues;
pub mod gitlab;
pub mod jenkins;
pub mod jira_cloud;
pub mod jira_dc;
pub mod openproject;
pub mod types;
pub mod woodpecker;

use async_trait::async_trait;

pub use types::*;

use crate::error::{AppError, AppResult};

#[async_trait]
pub trait AlmIntegration: Send + Sync {
    fn id(&self) -> &'static str;
    async fn list_requirements(
        &self,
        cfg: &IntegrationConfig,
        query: &str,
    ) -> AppResult<Vec<RemoteRequirement>>;
    async fn link_requirement(
        &self,
        cfg: &IntegrationConfig,
        link: &RequirementLink,
    ) -> AppResult<()>;
    async fn create_defect(
        &self,
        cfg: &IntegrationConfig,
        defect: DefectDraft,
    ) -> AppResult<RemoteIssue>;
}

pub fn adapter_for(kind: &str) -> AppResult<&'static dyn AlmIntegration> {
    match kind {
        "openproject" => Ok(&openproject::OpenProjectAdapter),
        "jira_cloud" => Ok(&jira_cloud::JiraCloudAdapter),
        "jira_dc" => Ok(&jira_dc::JiraDcAdapter),
        "github_issues" => Ok(&github_issues::GithubIssuesAdapter),
        // Reserved kinds (CHECK allows; adapters land in follow-ups).
        "gitlab_issues" | "linear" | "azure_boards" => Err(AppError::BadRequest(format!(
            "integration kind '{kind}' is not implemented yet"
        ))),
        other => Err(AppError::BadRequest(format!(
            "unknown integration kind: {other}"
        ))),
    }
}

/// Kinds accepted by `POST …/integrations` (adapters with create/search support).
/// DB CHECK also reserves `gitlab_issues` / `linear` / `azure_boards` for follow-ups.
pub fn known_kinds() -> &'static [&'static str] {
    &["openproject", "jira_cloud", "jira_dc", "github_issues"]
}
