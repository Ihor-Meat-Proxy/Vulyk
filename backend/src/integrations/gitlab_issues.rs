//! GitLab Issues ALM adapter (#247).
//!
//! Kind `gitlab_issues` (distinct from CI provider `gitlab`).

use async_trait::async_trait;
use serde_json::{json, Value};

use super::types::{
    DefectDraft, IntegrationConfig, RemoteIssue, RemoteRequirement, RequirementLink,
};
use super::AlmIntegration;
use crate::error::{AppError, AppResult};

pub struct GitlabIssuesAdapter;

#[async_trait]
impl AlmIntegration for GitlabIssuesAdapter {
    fn id(&self) -> &'static str {
        "gitlab_issues"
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

        let project = cfg
            .str_config("project_id")
            .or_else(|| cfg.str_config("project"))
            .ok_or_else(|| {
                AppError::BadRequest("gitlab_issues config.project_id required".into())
            })?;
        let token = cfg
            .str_secret("token")
            .or_else(|| cfg.str_secret("api_token"))
            .ok_or_else(|| {
                AppError::BadRequest("gitlab_issues secrets.token (PAT) required".into())
            })?;
        let api_base = cfg.str_config("api_base").unwrap_or_else(|| {
            let base = cfg.base_url.trim_end_matches('/');
            if base.is_empty() {
                "https://gitlab.com/api/v4".into()
            } else if base.ends_with("/api/v4") {
                base.to_string()
            } else {
                format!("{base}/api/v4")
            }
        });

        let description = format!(
            "{}\n\n### Steps to reproduce\n{}\n\nCase: {}\nResult: {}",
            defect.description,
            defect.steps_to_reproduce,
            defect.case_key.as_deref().unwrap_or("-"),
            defect.result_status.as_deref().unwrap_or("failed")
        );
        let mut payload = json!({
            "title": defect.title,
            "description": description,
        });
        if let Some(labels) = cfg.config.get("labels").and_then(|v| v.as_array()) {
            let names: Vec<&str> = labels.iter().filter_map(|v| v.as_str()).collect();
            if !names.is_empty() {
                payload["labels"] = json!(names.join(","));
            }
        }

        let project_enc = urlencoding_path(&project);
        let url = format!(
            "{}/projects/{project_enc}/issues",
            api_base.trim_end_matches('/')
        );
        let client = reqwest::Client::new();
        let res = client
            .post(&url)
            .header("PRIVATE-TOKEN", token)
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::BadRequest(format!("gitlab_issues request failed: {e}")))?;
        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "gitlab_issues HTTP {status}: {text}"
            )));
        }
        let body: Value = res
            .json()
            .await
            .map_err(|e| AppError::BadRequest(format!("gitlab_issues JSON: {e}")))?;
        issue_to_remote(&body)
    }
}

fn urlencoding_path(s: &str) -> String {
    // GitLab accepts URL-encoded path (group%2Fproject) or numeric id.
    s.split('/')
        .map(|part| {
            let mut out = String::new();
            for b in part.bytes() {
                match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        out.push(b as char);
                    }
                    _ => out.push_str(&format!("%{b:02X}")),
                }
            }
            out
        })
        .collect::<Vec<_>>()
        .join("%2F")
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
            let iid = v
                .get("iid")
                .or_else(|| v.get("id"))
                .and_then(|n| n.as_i64())
                .unwrap_or(1);
            Some(RemoteRequirement {
                external_id: iid.to_string(),
                external_key: format!("#{iid}"),
                title,
                description: v
                    .get("description")
                    .and_then(|b| b.as_str())
                    .unwrap_or("")
                    .to_string(),
                url: v
                    .get("web_url")
                    .and_then(|u| u.as_str())
                    .unwrap_or("")
                    .to_string(),
                raw: v,
            })
        })
        .collect())
}

fn parse_fixture_issue(fixture: &Value) -> AppResult<RemoteIssue> {
    let iid = fixture
        .get("iid")
        .and_then(|v| v.as_i64())
        .or_else(|| fixture.get("id").and_then(|v| v.as_i64()))
        .unwrap_or(1);
    let web_url = fixture
        .get("web_url")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://gitlab.com/example/repo/-/issues/{iid}"));
    Ok(RemoteIssue {
        external_id: iid.to_string(),
        external_key: format!("#{iid}"),
        url: web_url,
        raw: fixture.clone(),
    })
}

fn issue_to_remote(body: &Value) -> AppResult<RemoteIssue> {
    let iid = body
        .get("iid")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| AppError::BadRequest("gitlab_issues response missing iid".into()))?;
    let web_url = body
        .get("web_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok(RemoteIssue {
        external_id: iid.to_string(),
        external_key: format!("#{iid}"),
        url: web_url,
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
                "project_id": "acme/app",
                "fixture_defect": {
                    "iid": 12,
                    "web_url": "https://gitlab.com/acme/app/-/issues/12"
                }
            }),
            secrets: json!({}),
        };
        let remote = GitlabIssuesAdapter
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
        assert_eq!(remote.external_key, "#12");
        assert!(remote.url.contains("/issues/12"));
    }
}
