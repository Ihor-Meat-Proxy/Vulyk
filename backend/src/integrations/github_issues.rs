//! GitHub Issues ALM adapter (#247).
//!
//! Kind `github_issues` (distinct from CI provider `github`). Uses Issues REST API
//! or `config.fixture_defect` for tests.

use async_trait::async_trait;
use serde_json::{json, Value};

use super::types::{
    DefectDraft, IntegrationConfig, RemoteIssue, RemoteRequirement, RequirementLink,
};
use super::AlmIntegration;
use crate::error::{AppError, AppResult};

pub struct GithubIssuesAdapter;

#[async_trait]
impl AlmIntegration for GithubIssuesAdapter {
    fn id(&self) -> &'static str {
        "github_issues"
    }

    async fn list_requirements(
        &self,
        cfg: &IntegrationConfig,
        query: &str,
    ) -> AppResult<Vec<RemoteRequirement>> {
        if let Some(fixture) = cfg.config.get("fixture_requirements") {
            let items = fixture
                .as_array()
                .cloned()
                .unwrap_or_else(|| vec![fixture.clone()]);
            return Ok(items
                .into_iter()
                .filter_map(|v| {
                    let title = v.get("title")?.as_str()?.to_string();
                    if !query.is_empty() && !title.to_lowercase().contains(&query.to_lowercase()) {
                        return None;
                    }
                    let number = v
                        .get("number")
                        .and_then(|n| n.as_i64())
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "1".into());
                    Some(RemoteRequirement {
                        external_id: number.clone(),
                        external_key: format!("#{number}"),
                        title,
                        description: v
                            .get("body")
                            .and_then(|b| b.as_str())
                            .unwrap_or("")
                            .to_string(),
                        url: v
                            .get("html_url")
                            .and_then(|u| u.as_str())
                            .unwrap_or("")
                            .to_string(),
                        raw: v,
                    })
                })
                .collect());
        }
        // Requirements import for GitHub Issues is optional in v1; empty search is fine.
        let _ = (cfg, query);
        Ok(Vec::new())
    }

    async fn link_requirement(
        &self,
        _cfg: &IntegrationConfig,
        _link: &RequirementLink,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn create_defect(
        &self,
        cfg: &IntegrationConfig,
        defect: DefectDraft,
    ) -> AppResult<RemoteIssue> {
        if let Some(fixture) = cfg.config.get("fixture_defect") {
            return parse_fixture_issue(fixture);
        }

        let owner = cfg
            .str_config("owner")
            .ok_or_else(|| AppError::BadRequest("github_issues config.owner required".into()))?;
        let repo = cfg
            .str_config("repo")
            .ok_or_else(|| AppError::BadRequest("github_issues config.repo required".into()))?;
        let token = cfg
            .str_secret("token")
            .or_else(|| cfg.str_secret("api_token"))
            .ok_or_else(|| {
                AppError::BadRequest("github_issues secrets.token (PAT) required".into())
            })?;

        let api_base = cfg.str_config("api_base").unwrap_or_else(|| {
            if cfg.base_url.trim().is_empty() {
                "https://api.github.com".into()
            } else {
                cfg.base_url.trim_end_matches('/').to_string()
            }
        });

        let body = format!(
            "{}\n\n### Steps to reproduce\n{}\n\nCase: {}\nResult: {}",
            defect.description,
            defect.steps_to_reproduce,
            defect.case_key.as_deref().unwrap_or("-"),
            defect.result_status.as_deref().unwrap_or("failed")
        );
        let mut payload = json!({
            "title": defect.title,
            "body": body,
        });
        if let Some(labels) = cfg.config.get("labels").and_then(|v| v.as_array()) {
            let names: Vec<String> = labels
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            if !names.is_empty() {
                payload["labels"] = json!(names);
            }
        }

        let url = format!(
            "{}/repos/{owner}/{repo}/issues",
            api_base.trim_end_matches('/')
        );
        let client = reqwest::Client::new();
        let res = client
            .post(&url)
            .header("Authorization", format!("Bearer {token}"))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "vulyk-alm")
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::BadRequest(format!("github_issues request failed: {e}")))?;
        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "github_issues HTTP {status}: {text}"
            )));
        }
        let body: Value = res
            .json()
            .await
            .map_err(|e| AppError::BadRequest(format!("github_issues JSON: {e}")))?;
        issue_to_remote(&body)
    }
}

fn parse_fixture_issue(fixture: &Value) -> AppResult<RemoteIssue> {
    let number = fixture
        .get("number")
        .and_then(|v| v.as_i64())
        .or_else(|| fixture.get("id").and_then(|v| v.as_i64()))
        .unwrap_or(1);
    let html_url = fixture
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/example/repo/issues/{number}"));
    Ok(RemoteIssue {
        external_id: number.to_string(),
        external_key: format!("#{number}"),
        url: html_url,
        raw: fixture.clone(),
    })
}

fn issue_to_remote(body: &Value) -> AppResult<RemoteIssue> {
    let number = body
        .get("number")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| AppError::BadRequest("github_issues response missing number".into()))?;
    let html_url = body
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok(RemoteIssue {
        external_id: number.to_string(),
        external_key: format!("#{number}"),
        url: html_url,
        raw: body.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fixture_defect_create() {
        let cfg = IntegrationConfig {
            base_url: String::new(),
            config: json!({
                "owner": "acme",
                "repo": "app",
                "fixture_defect": { "number": 42, "html_url": "https://github.com/acme/app/issues/42" }
            }),
            secrets: json!({}),
        };
        let remote = GithubIssuesAdapter
            .create_defect(
                &cfg,
                DefectDraft {
                    title: "Bug".into(),
                    description: String::new(),
                    steps_to_reproduce: String::new(),
                    case_key: Some("VQA-1".into()),
                    result_status: Some("failed".into()),
                },
            )
            .await
            .expect("fixture");
        assert_eq!(remote.external_key, "#42");
        assert!(remote.url.contains("/issues/42"));
    }
}
