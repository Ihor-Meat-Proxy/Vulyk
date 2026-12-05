use async_trait::async_trait;

use crate::error::AppResult;
use crate::llm::{LlmProvider, LlmRequest, LlmResponse};

/// Deterministic provider for unit/integration tests — never calls the network.
#[derive(Debug, Default, Clone)]
pub struct MockProvider;

#[async_trait]
impl LlmProvider for MockProvider {
    fn id(&self) -> &'static str {
        "mock"
    }

    async fn complete(&self, req: LlmRequest) -> AppResult<LlmResponse> {
        let text = if req.user.contains("FRAMEWORK:") || req.system.contains("automation") {
            mock_automation(&req.user)
        } else if req.system.contains("Q&A") || req.user.to_lowercase().starts_with("question:") {
            mock_qa(&req.user)
        } else {
            mock_cases(&req.user)
        };
        Ok(LlmResponse {
            text,
            provider: "mock".into(),
            model: "mock-1".into(),
        })
    }
}

fn mock_cases(user: &str) -> String {
    let title_hint = user.lines().next().unwrap_or("Generated requirement");
    serde_json::json!([
        {
            "key_suffix": "GEN-1",
            "title": format!("Verify: {title_hint}"),
            "description": "Mock-generated case from requirements.",
            "precondition": "System is available.",
            "priority": "medium",
            "steps": [
                {
                    "action": "Open the feature under test",
                    "expected_result": "UI loads without error"
                },
                {
                    "action": "Perform the primary action from the requirement",
                    "expected_result": "Outcome matches the requirement"
                }
            ]
        }
    ])
    .to_string()
}

fn mock_automation(user: &str) -> String {
    if user.to_lowercase().contains("pytest") {
        r#"import pytest

def test_generated_case(page_or_client):
    """Mock pytest generated from Vulyk case."""
    assert True
"#
        .into()
    } else {
        r#"import { test, expect } from '@playwright/test';

test('generated case', async ({ page }) => {
  // Mock Playwright generated from Vulyk case
  await page.goto('/');
  await expect(page).toHaveTitle(/.+/);
});
"#
        .into()
    }
}

fn mock_qa(user: &str) -> String {
    // Prefer citing case keys from the catalogue block when present.
    let mut cites = Vec::new();
    for line in user.lines() {
        let trimmed = line.trim().trim_start_matches('-').trim();
        let Some((key, rest)) = trimmed.split_once('|') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() || key.contains(' ') {
            continue;
        }
        let title = rest.split('|').next().unwrap_or("").trim();
        if title.is_empty() {
            cites.push(format!("[{key}](/cases/{key})"));
        } else {
            cites.push(format!("[{key} — {title}](/cases/{key})"));
        }
        if cites.len() >= 5 {
            break;
        }
    }
    let q = user
        .lines()
        .find(|l| l.to_lowercase().starts_with("question:"))
        .map(|l| l.trim())
        .unwrap_or_else(|| user.lines().next().unwrap_or(user));
    if cites.is_empty() {
        format!(
            "Based on the project tests on file, here is a mock answer to: {}",
            q.chars().take(200).collect::<String>()
        )
    } else {
        format!(
            "Mock answer for {}. Related cases: {}.",
            q.chars().take(120).collect::<String>(),
            cites.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mock_qa_cites_case_keys_as_links() {
        let provider = MockProvider;
        let resp = provider
            .complete(LlmRequest {
                system: "You are a Q&A assistant over a project's test cases.".into(),
                user: "Question: Which cases cover login?\n\nProject test catalogue:\n- VQA-1 | Login happy path | high | ready\n- VQA-2 | Login locked | medium | ready\n".into(),
                max_tokens: 256,
            })
            .await
            .unwrap();
        assert!(resp.text.contains("[VQA-1 — Login happy path](/cases/VQA-1)"));
        assert!(resp.text.contains("[VQA-2 — Login locked](/cases/VQA-2)"));
        assert!(!resp.text.contains("parent=null"));
    }
}
