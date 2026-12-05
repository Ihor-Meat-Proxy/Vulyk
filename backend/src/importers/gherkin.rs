//! Gherkin `.feature` → case drafts (#243).
//!
//! Lean mapping: Feature → suite_name, Background → precondition,
//! Scenario steps → action lines with keyword prefix (Given/When/Then/And/But).

use async_trait::async_trait;
use serde_json::json;

use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::models::{ImportCaseDraft, ImportPreview, ImportReport, ImportStepDraft};

pub struct GherkinImporter;

#[async_trait]
impl Importer for GherkinImporter {
    fn id(&self) -> &'static str {
        "gherkin"
    }

    fn name(&self) -> &str {
        "Gherkin / Cucumber feature"
    }

    fn supported_formats(&self) -> &[&str] {
        &["feature", "gherkin"]
    }

    fn accepted_extensions(&self) -> &[&str] {
        &["feature"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let (cases, warnings) = parse_feature(input.text()?)?;
        Ok(ImportPreview {
            importer_id: self.id().into(),
            format: input.format.clone(),
            total: cases.len(),
            cases,
            warnings,
            field_mapping: input.field_mapping,
        })
    }

    async fn run(&self, ctx: ImportContext, input: ImportInput) -> AppResult<ImportReport> {
        let preview = self.preview(input).await?;
        persist_cases(&ctx.pool, ctx.project_id, self.id(), &preview.cases).await
    }
}

fn parse_feature(content: &str) -> AppResult<(Vec<ImportCaseDraft>, Vec<String>)> {
    let mut warnings = Vec::new();
    let mut feature_name = String::new();
    let mut background: Vec<String> = Vec::new();
    let mut in_background = false;
    let mut current: Option<ScenarioBuilder> = None;
    let mut pending_tags: Vec<String> = Vec::new();
    let mut cases = Vec::new();

    for (lineno, raw) in content.lines().enumerate() {
        let line_no = lineno + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(rest) = strip_keyword(trimmed, "Feature:") {
            feature_name = rest.trim().to_string();
            in_background = false;
            pending_tags.clear();
            continue;
        }
        if strip_keyword(trimmed, "Background:").is_some() {
            flush_scenario(&mut current, &feature_name, &background, &mut cases);
            in_background = true;
            pending_tags.clear();
            continue;
        }
        if let Some(rest) = strip_keyword(trimmed, "Scenario Outline:")
            .or_else(|| strip_keyword(trimmed, "Scenario Outline :"))
            .or_else(|| strip_keyword(trimmed, "Scenario:"))
        {
            flush_scenario(&mut current, &feature_name, &background, &mut cases);
            in_background = false;
            current = Some(ScenarioBuilder {
                title: rest.trim().to_string(),
                steps: Vec::new(),
                tags: std::mem::take(&mut pending_tags),
                examples_note: None,
            });
            continue;
        }
        if strip_keyword(trimmed, "Examples:").is_some() {
            if let Some(sc) = current.as_mut() {
                sc.examples_note = Some(
                    "Scenario Outline Examples omitted; expand manually or use datasets.".into(),
                );
                warnings.push(format!(
                    "line {line_no}: Examples table skipped for scenario '{}'",
                    sc.title
                ));
            }
            in_background = false;
            continue;
        }
        if trimmed.starts_with('|') {
            // table row under Examples or step — skip for MVP
            continue;
        }
        if trimmed.starts_with('@') {
            pending_tags.extend(
                trimmed
                    .split_whitespace()
                    .filter(|t| t.starts_with('@'))
                    .map(|t| t.to_string()),
            );
            continue;
        }
        if let Some(step) = parse_step_line(trimmed) {
            if in_background {
                background.push(step);
            } else if let Some(sc) = current.as_mut() {
                sc.steps.push(ImportStepDraft {
                    action: step,
                    expected_result: String::new(),
                    data: String::new(),
                });
            }
            continue;
        }
        // Rule: / other headers ignored
        if strip_keyword(trimmed, "Rule:").is_some() {
            continue;
        }
    }
    flush_scenario(&mut current, &feature_name, &background, &mut cases);

    if cases.is_empty() {
        return Err(AppError::BadRequest(
            "feature file contained no scenarios".into(),
        ));
    }
    Ok((cases, warnings))
}

struct ScenarioBuilder {
    title: String,
    steps: Vec<ImportStepDraft>,
    tags: Vec<String>,
    examples_note: Option<String>,
}

fn flush_scenario(
    current: &mut Option<ScenarioBuilder>,
    feature_name: &str,
    background: &[String],
    cases: &mut Vec<ImportCaseDraft>,
) {
    let Some(sc) = current.take() else {
        return;
    };
    let precondition = background.join("\n");
    let mut description = String::new();
    if let Some(note) = sc.examples_note {
        description = note;
    }
    if !sc.tags.is_empty() {
        if !description.is_empty() {
            description.push('\n');
        }
        description.push_str(&format!("tags: {}", sc.tags.join(" ")));
    }
    let suite_path = if feature_name.is_empty() {
        Vec::new()
    } else {
        vec![feature_name.to_string()]
    };
    cases.push(ImportCaseDraft {
        key: None,
        title: sc.title,
        description,
        precondition,
        priority: "medium".into(),
        status: "ready".into(),
        suite_name: suite_path.last().cloned(),
        suite_path,
        steps: sc.steps,
        external_id: None,
        automation_id: None,
        tags: sc.tags.clone(),
        source_fields: json!({ "importer": "gherkin", "tags": sc.tags }),
        custom_fields: Default::default(),
    });
}

fn strip_keyword<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    if line.len() >= keyword.len() && line[..keyword.len()].eq_ignore_ascii_case(keyword) {
        Some(&line[keyword.len()..])
    } else {
        None
    }
}

fn parse_step_line(line: &str) -> Option<String> {
    for kw in ["Given ", "When ", "Then ", "And ", "But ", "* "] {
        if line.len() >= kw.len() && line[..kw.len()].eq_ignore_ascii_case(kw) {
            return Some(format!("{}{}", &line[..kw.len()], line[kw.len()..].trim()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FieldMapping;

    #[tokio::test]
    async fn previews_feature_file() {
        let content = r#"
Feature: Login
  Background:
    Given the app is running

  @smoke
  Scenario: Happy path
    When I log in as admin
    Then I see the dashboard

  Scenario Outline: Locked out
    When I log in as <user>
    Then I see an error

    Examples:
      | user |
      | bad  |
"#;
        let preview = GherkinImporter
            .preview(ImportInput {
                format: "feature".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].suite_name.as_deref(), Some("Login"));
        assert_eq!(preview.cases[0].suite_path, vec!["Login".to_string()]);
        assert!(preview.cases[0]
            .precondition
            .contains("Given the app is running"));
        assert_eq!(preview.cases[0].steps.len(), 2);
        assert!(preview.cases[0].steps[0].action.starts_with("When "));
        assert!(!preview.warnings.is_empty());
    }

    #[tokio::test]
    async fn previews_fixture_feature_file() {
        let content = include_str!("../../tests/fixtures/importers/login.feature");
        let preview = GherkinImporter
            .preview(ImportInput {
                format: "feature".into(),
                bytes: content.as_bytes().to_vec(),
                filename: Some("login.feature".into()),
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert!(preview.total >= 1);
        assert_eq!(preview.cases[0].suite_path, vec!["Login".to_string()]);
    }
}
