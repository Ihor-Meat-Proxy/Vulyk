use async_trait::async_trait;
use serde_json::Value;

use super::csv_generic::read_csv_objects;
use super::mapping::{
    draft_from_row, get_str_field, normalize_priority, split_folder_path, steps_from_multiline,
    DraftDefaults,
};
use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::limits::enforce_case_count;
use crate::models::{FieldMapping, ImportCaseDraft, ImportPreview, ImportReport, ImportStepDraft};

pub struct ZephyrImporter;

#[async_trait]
impl Importer for ZephyrImporter {
    fn id(&self) -> &'static str {
        "zephyr"
    }

    fn name(&self) -> &str {
        "Zephyr Scale / Squad"
    }

    fn supported_formats(&self) -> &[&str] {
        &["csv", "json"]
    }

    fn accepted_extensions(&self) -> &[&str] {
        &["csv", "json"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let (cases, mut warnings) = match input.format.as_str() {
            "csv" => (parse_csv(input.text()?, &input.field_mapping)?, Vec::new()),
            "json" => (
                parse_json(input.text()?, &input.field_mapping)?,
                vec![
                    "Zephyr JSON paste is API-shaped; prefer CSV export from Zephyr Scale.".into(),
                ],
            ),
            other => {
                return Err(AppError::BadRequest(format!(
                    "zephyr: unsupported format '{other}' (use csv or json)"
                )))
            }
        };
        enforce_case_count(cases.len())?;
        if cases.iter().any(|c| c.suite_path.len() > 1) {
            warnings.push("Nested folders mapped to suite_path.".into());
        }
        Ok(ImportPreview {
            importer_id: self.id().into(),
            format: input.format,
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

fn parse_csv(content: &str, mapping: &FieldMapping) -> AppResult<Vec<ImportCaseDraft>> {
    let mut out = Vec::new();
    for row in read_csv_objects(content)? {
        let mut draft = draft_from_row(
            &row,
            mapping,
            DraftDefaults {
                external_id: get_str_field(&row, &["Key", "key", "Issue Key"]).map(str::to_string),
                ..Default::default()
            },
        );
        if draft.key.is_none() {
            draft.key = get_str_field(&row, &["Key", "key", "Issue Key"]).map(str::to_string);
        }
        draft.priority = normalize_priority(&draft.priority);
        if let Some(folder) = get_str_field(&row, &["Folder", "folder", "Labels", "Path"]) {
            let path = split_folder_path(folder);
            draft.suite_name = path.last().cloned();
            draft.suite_path = path;
        }
        let actions = get_str_field(
            &row,
            &[
                "Step",
                "Test Script (Step-by-Step) - Step",
                "Test Script (Step Description)",
                "steps",
            ],
        );
        let expected = get_str_field(
            &row,
            &[
                "Expected Result",
                "Test Script (Step-by-Step) - Expected Result",
                "Test Script (Expected Result)",
                "expected",
            ],
        );
        if actions.is_some() || expected.is_some() {
            draft.steps = steps_from_multiline(actions.unwrap_or(""), expected.unwrap_or(""));
            if let Some(data) = get_str_field(
                &row,
                &[
                    "Test Data",
                    "Test Script (Step-by-Step) - Test Data",
                    "data",
                ],
            ) {
                for step in &mut draft.steps {
                    if step.data.is_empty() {
                        step.data = data.to_string();
                    }
                }
            }
        }
        if draft.precondition.is_empty() {
            if let Some(p) = get_str_field(&row, &["Precondition", "Preconditions", "precondition"])
            {
                draft.precondition = p.to_string();
            }
        }
        if draft.description.is_empty() {
            if let Some(o) = get_str_field(&row, &["Objective", "Description", "objective"]) {
                draft.description = o.to_string();
            }
        }
        out.push(draft);
    }
    Ok(out)
}

fn parse_json(content: &str, mapping: &FieldMapping) -> AppResult<Vec<ImportCaseDraft>> {
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::BadRequest(format!("zephyr json: {e}")))?;
    let cases = value
        .get("testCases")
        .or_else(|| value.get("cases"))
        .or_else(|| value.as_array().map(|_| &value))
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::BadRequest("zephyr: expected testCases array".into()))?;

    Ok(cases
        .iter()
        .map(|c| {
            let mut draft = draft_from_row(
                c,
                mapping,
                DraftDefaults {
                    external_id: c
                        .get("key")
                        .or_else(|| c.get("id"))
                        .map(|v| v.to_string().trim_matches('"').to_string()),
                    ..Default::default()
                },
            );
            if draft.key.is_none() {
                draft.key = c
                    .get("key")
                    .map(|v| v.as_str().unwrap_or(&v.to_string()).to_string());
            }
            if draft.steps.is_empty() {
                if let Some(steps) = c
                    .pointer("/testScript/steps")
                    .or_else(|| c.get("steps"))
                    .and_then(|v| v.as_array())
                {
                    draft.steps = steps
                        .iter()
                        .map(|s| ImportStepDraft {
                            action: s
                                .get("description")
                                .or_else(|| s.get("action"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            expected_result: s
                                .get("expectedResult")
                                .or_else(|| s.get("expected"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            data: s
                                .get("testData")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                        })
                        .collect();
                }
            }
            draft.priority = normalize_priority(&draft.priority);
            draft
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importers::default_mapping_for;

    #[tokio::test]
    async fn previews_zephyr_csv() {
        let content = include_str!("../../tests/fixtures/importers/zephyr.csv");
        let preview = ZephyrImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: content.as_bytes().to_vec(),
                filename: Some("zephyr.csv".into()),
                field_mapping: default_mapping_for("zephyr"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].key.as_deref(), Some("PROJ-T1"));
        assert_eq!(preview.cases[0].suite_path, vec!["Auth", "Login"]);
        assert_eq!(preview.cases[0].steps.len(), 2);
        assert!(preview.cases[0].steps[0].action.contains("Open /login"));
        assert!(preview.cases[0].steps[0]
            .expected_result
            .contains("Login form visible"));
    }

    #[tokio::test]
    async fn previews_zephyr_json_paste() {
        let content = include_str!("../../tests/fixtures/importers/zephyr.json");
        let preview = ZephyrImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("zephyr"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 1);
        assert!(preview.warnings.iter().any(|w| w.contains("prefer CSV")));
    }

    #[tokio::test]
    async fn rejects_empty_csv() {
        let err = ZephyrImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: b"Key,Name\n".to_vec(),
                filename: Some("empty.csv".into()),
                field_mapping: default_mapping_for("zephyr"),
                options: serde_json::json!({}),
            })
            .await
            .expect_err("empty csv");
        assert!(err.to_string().contains("no data"));
    }

    #[tokio::test]
    async fn rejects_unsupported_format() {
        let err = ZephyrImporter
            .preview(ImportInput {
                format: "xml".into(),
                bytes: b"<x/>".to_vec(),
                filename: None,
                field_mapping: default_mapping_for("zephyr"),
                options: serde_json::json!({}),
            })
            .await
            .expect_err("xml");
        assert!(err.to_string().contains("unsupported"));
    }
}
