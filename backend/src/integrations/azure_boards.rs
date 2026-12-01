//! Azure Boards work items ALM adapter (#247).

use async_trait::async_trait;
use base64::Engine;
use serde_json::{json, Value};

use super::types::{
    DefectDraft, IntegrationConfig, RemoteIssue, RemoteRequirement, RequirementLink,
};
use super::AlmIntegration;
use crate::error::{AppError, AppResult};

pub struct AzureBoardsAdapter;

#[async_trait]
impl AlmIntegration for AzureBoardsAdapter {
    fn id(&self) -> &'static str {
        "azure_boards"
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
            return parse_fixture_issue(fixture, cfg);
        }

        let org = cfg
            .str_config("organization")
            .or_else(|| cfg.str_config("org"))
            .ok_or_else(|| {
                AppError::BadRequest("azure_boards config.organization required".into())
            })?;
        let project = cfg
            .str_config("project")
            .ok_or_else(|| AppError::BadRequest("azure_boards config.project required".into()))?;
        let pat = cfg
            .str_secret("pat")
            .or_else(|| cfg.str_secret("token"))
            .ok_or_else(|| AppError::BadRequest("azure_boards secrets.pat required".into()))?;
        let work_item_type = cfg
            .str_config("work_item_type")
            .unwrap_or_else(|| "Bug".into());
        let api_base = cfg.str_config("api_base").unwrap_or_else(|| {
            if cfg.base_url.trim().is_empty() {
                "https://dev.azure.com".into()
            } else {
                cfg.base_url.trim_end_matches('/').to_string()
            }
        });

        let description = format!(
            "{}\n\nSteps to reproduce:\n{}\n\nCase: {}\nResult: {}",
            defect.description,
            defect.steps_to_reproduce,
            defect.case_key.as_deref().unwrap_or("-"),
            defect.result_status.as_deref().unwrap_or("failed")
        );
        let patch = json!([
            { "op": "add", "path": "/fields/System.Title", "value": defect.title },
            { "op": "add", "path": "/fields/System.Description", "value": description },
        ]);

        let type_enc = work_item_type.replace(' ', "%20");
        let url = format!(
            "{}/{org}/{project}/_apis/wit/workitems/${type_enc}?api-version=7.1",
            api_base.trim_end_matches('/')
        );
        let basic = base64::engine::general_purpose::STANDARD.encode(format!(":{pat}"));
        let client = reqwest::Client::new();
        let res = client
            .post(&url)
            .header("Authorization", format!("Basic {basic}"))
            .header("Content-Type", "application/json-patch+json")
            .json(&patch)
            .send()
            .await
            .map_err(|e| AppError::BadRequest(format!("azure_boards request failed: {e}")))?;
        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "azure_boards HTTP {status}: {text}"
            )));
        }
        let body: Value = res
            .json()
            .await
            .map_err(|e| AppError::BadRequest(format!("azure_boards JSON: {e}")))?;
        issue_to_remote(&body, &org, &project, &api_base)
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
            let title = v
                .pointer("/fields/System.Title")
                .and_then(|t| t.as_str())
                .or_else(|| v.get("title").and_then(|t| t.as_str()))?
                .to_string();
            if !query.is_empty() && !title.to_lowercase().contains(&query.to_lowercase()) {
                return None;
            }
            let id = v
                .get("id")
                .and_then(|n| n.as_i64())
                .map(|n| n.to_string())
                .unwrap_or_else(|| "1".into());
            Some(RemoteRequirement {
                external_id: id.clone(),
                external_key: format!("AB-{id}"),
                title,
                description: v
                    .pointer("/fields/System.Description")
                    .and_then(|d| d.as_str())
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

fn parse_fixture_issue(fixture: &Value, cfg: &IntegrationConfig) -> AppResult<RemoteIssue> {
    let id = fixture.get("id").and_then(|v| v.as_i64()).unwrap_or(1);
    let org = cfg
        .str_config("organization")
        .unwrap_or_else(|| "org".into());
    let project = cfg.str_config("project").unwrap_or_else(|| "proj".into());
    let url = fixture
        .get("url")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://dev.azure.com/{org}/{project}/_workitems/edit/{id}"));
    Ok(RemoteIssue {
        external_id: id.to_string(),
        external_key: format!("AB-{id}"),
        url,
        raw: fixture.clone(),
    })
}

fn issue_to_remote(
    body: &Value,
    org: &str,
    project: &str,
    api_base: &str,
) -> AppResult<RemoteIssue> {
    let id = body
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| AppError::BadRequest("azure_boards response missing id".into()))?;
    let url = body
        .get("_links")
        .and_then(|l| l.get("html"))
        .and_then(|h| h.get("href"))
        .and_then(|u| u.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let host = if api_base.contains("dev.azure.com") {
                "https://dev.azure.com"
            } else {
                api_base.trim_end_matches('/')
            };
            format!("{host}/{org}/{project}/_workitems/edit/{id}")
        });
    Ok(RemoteIssue {
        external_id: id.to_string(),
        external_key: format!("AB-{id}"),
        url,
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
                "organization": "acme",
                "project": "app",
                "fixture_defect": { "id": 88 }
            }),
            secrets: json!({}),
        };
        let remote = AzureBoardsAdapter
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
        assert_eq!(remote.external_key, "AB-88");
        assert!(remote.url.contains("/edit/88"));
    }
}
