//! Linear issues ALM adapter (#247).

use async_trait::async_trait;
use serde_json::{json, Value};

use super::types::{
    DefectDraft, IntegrationConfig, RemoteIssue, RemoteRequirement, RequirementLink,
};
use super::AlmIntegration;
use crate::error::{AppError, AppResult};

pub struct LinearAdapter;

#[async_trait]
impl AlmIntegration for LinearAdapter {
    fn id(&self) -> &'static str {
        "linear"
    }

    async fn list_requirements(
        &self,
        cfg: &IntegrationConfig,
        query: &str,
    ) -> AppResult<Vec<RemoteRequirement>> {
        if let Some(fixture) = cfg.config.get("fixture_requirements") {
            return parse_fixture_requirements(fixture, query);
        }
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

        let api_key = cfg
            .str_secret("api_key")
            .or_else(|| cfg.str_secret("token"))
            .ok_or_else(|| AppError::BadRequest("linear secrets.api_key required".into()))?;
        let team_id = cfg
            .str_config("team_id")
            .ok_or_else(|| AppError::BadRequest("linear config.team_id required".into()))?;
        let api_url = cfg.str_config("api_url").unwrap_or_else(|| {
            if cfg.base_url.trim().is_empty() {
                "https://api.linear.app/graphql".into()
            } else {
                cfg.base_url.trim_end_matches('/').to_string()
            }
        });

        let description = format!(
            "{}\n\n### Steps to reproduce\n{}\n\nCase: {}\nResult: {}",
            defect.description,
            defect.steps_to_reproduce,
            defect.case_key.as_deref().unwrap_or("-"),
            defect.result_status.as_deref().unwrap_or("failed")
        );
        let mutation = r#"
            mutation IssueCreate($input: IssueCreateInput!) {
              issueCreate(input: $input) {
                success
                issue { id identifier url title }
              }
            }
        "#;
        let payload = json!({
            "query": mutation,
            "variables": {
                "input": {
                    "teamId": team_id,
                    "title": defect.title,
                    "description": description,
                }
            }
        });

        let client = reqwest::Client::new();
        let res = client
            .post(&api_url)
            .header("Authorization", api_key)
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::BadRequest(format!("linear request failed: {e}")))?;
        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "linear HTTP {status}: {text}"
            )));
        }
        let body: Value = res
            .json()
            .await
            .map_err(|e| AppError::BadRequest(format!("linear JSON: {e}")))?;
        if let Some(errors) = body.get("errors").and_then(|e| e.as_array()) {
            if !errors.is_empty() {
                return Err(AppError::BadRequest(format!("linear GraphQL: {errors:?}")));
            }
        }
        let issue = body
            .pointer("/data/issueCreate/issue")
            .ok_or_else(|| AppError::BadRequest("linear response missing issue".into()))?;
        issue_to_remote(issue)
    }
}

fn parse_fixture_requirements(fixture: &Value, query: &str) -> AppResult<Vec<RemoteRequirement>> {
    let items = fixture
        .as_array()
        .cloned()
        .unwrap_or_else(|| vec![fixture.clone()]);
    Ok(items
        .into_iter()
        .filter_map(|v| {
            let title = v.get("title")?.as_str()?.to_string();
            if !query.is_empty() && !title.to_lowercase().contains(&query.to_lowercase()) {
                return None;
            }
            let identifier = v
                .get("identifier")
                .and_then(|s| s.as_str())
                .unwrap_or("LIN-1")
                .to_string();
            let id = v
                .get("id")
                .and_then(|s| s.as_str())
                .unwrap_or(identifier.as_str())
                .to_string();
            Some(RemoteRequirement {
                external_id: id,
                external_key: identifier,
                title,
                description: v
                    .get("description")
                    .and_then(|b| b.as_str())
                    .unwrap_or("")
                    .to_string(),
                url: v
                    .get("url")
                    .and_then(|u| u.as_str())
                    .unwrap_or("")
                    .to_string(),
                raw: v,
            })
        })
        .collect())
}

fn parse_fixture_issue(fixture: &Value) -> AppResult<RemoteIssue> {
    let identifier = fixture
        .get("identifier")
        .and_then(|v| v.as_str())
        .unwrap_or("LIN-1")
        .to_string();
    let id = fixture
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or(identifier.as_str())
        .to_string();
    let url = fixture
        .get("url")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://linear.app/issue/{identifier}"));
    Ok(RemoteIssue {
        external_id: id,
        external_key: identifier,
        url,
        raw: fixture.clone(),
    })
}

fn issue_to_remote(issue: &Value) -> AppResult<RemoteIssue> {
    let identifier = issue
        .get("identifier")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("linear response missing identifier".into()))?
        .to_string();
    let id = issue
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or(identifier.as_str())
        .to_string();
    let url = issue
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok(RemoteIssue {
        external_id: id,
        external_key: identifier,
        url,
        raw: issue.clone(),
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
                "team_id": "team-1",
                "fixture_defect": {
                    "id": "issue-uuid",
                    "identifier": "ENG-42",
                    "url": "https://linear.app/acme/issue/ENG-42"
                }
            }),
            secrets: json!({}),
        };
        let remote = LinearAdapter
            .create_defect(
                &cfg,
                DefectDraft {
                    title: "Bug".into(),
                    description: String::new(),
                    steps_to_reproduce: String::new(),
                    case_key: None,
                    result_status: None,
                },
            )
            .await
            .expect("fixture");
        assert_eq!(remote.external_key, "ENG-42");
        assert!(remote.url.contains("ENG-42"));
    }
}
