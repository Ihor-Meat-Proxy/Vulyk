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

pub struct XrayImporter;

#[async_trait]
impl Importer for XrayImporter {
    fn id(&self) -> &'static str {
        "xray"
    }

    fn name(&self) -> &str {
        "Jira Xray"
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
                vec!["Xray JSON paste is API-shaped; prefer CSV export from Xray.".into()],
            ),
            other => {
                return Err(AppError::BadRequest(format!(
                    "xray unsupported format: {other}"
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
                external_id: get_str_field(&row, &["Issue Key", "Key", "key"]).map(str::to_string),
                ..Default::default()
            },
        );
        if draft.title == "Untitled case" {
            if let Some(s) = get_str_field(&row, &["Summary", "summary", "Name", "title"]) {
                draft.title = s.to_string();
            }
        }
        if draft.key.is_none() {
            draft.key = get_str_field(&row, &["Issue Key", "Key", "key"]).map(str::to_string);
        }
        draft.priority = normalize_priority(&draft.priority);
        if let Some(folder) = get_str_field(&row, &["Folder", "Labels", "labels", "Path"]) {
            let path = split_folder_path(folder);
            draft.suite_name = path.last().cloned();
            draft.suite_path = path;
        }
        let actions = get_str_field(&row, &["Action", "Steps", "steps", "Test Step"]);
        let expected = get_str_field(&row, &["Expected Result", "Result", "expected", "Expected"]);
        if actions.is_some() || expected.is_some() {
            draft.steps = steps_from_multiline(actions.unwrap_or(""), expected.unwrap_or(""));
            if let Some(data) = get_str_field(&row, &["Data", "Test Data", "data"]) {
                for step in &mut draft.steps {
                    if step.data.is_empty() {
                        step.data = data.to_string();
                    }
                }
            }
        }
        out.push(draft);
    }
    Ok(out)
}

fn parse_json(
    content: &str,
    mapping: &crate::models::FieldMapping,
) -> AppResult<Vec<ImportCaseDraft>> {
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::BadRequest(format!("xray json: {e}")))?;
    let tests = value
        .get("tests")
        .or_else(|| value.as_array().map(|_| &value))
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::BadRequest("xray json: expected tests array".into()))?;

    let mut out = Vec::new();
    for test in tests {
        let mut row = test.clone();
        if let Some(obj) = row.as_object_mut() {
            if let Some(fields) = obj.get("fields").cloned() {
                if let Some(summary) = fields.get("summary") {
                    obj.insert("summary".into(), summary.clone());
                }
                if let Some(desc) = fields.get("description") {
                    obj.insert("description".into(), desc.clone());
                }
            }
            if let Some(key) = obj.get("key").cloned() {
                obj.insert("key".into(), key);
            }
            if obj.get("steps").is_none() {
                if let Some(steps) = test.pointer("/testScript/steps") {
                    obj.insert("steps".into(), steps.clone());
                }
            }
        }
        let mut draft = draft_from_row(
            &row,
            mapping,
            DraftDefaults {
                external_id: test.get("key").and_then(|v| v.as_str()).map(str::to_string),
                ..Default::default()
            },
        );
        if draft.steps.is_empty() {
            if let Some(steps) = test.pointer("/testScript/steps").and_then(|v| v.as_array()) {
                draft.steps = steps
                    .iter()
                    .map(|s| ImportStepDraft {
                        action: s
                            .get("action")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        expected_result: s
                            .get("result")
                            .or_else(|| s.get("expectedResult"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        data: s
                            .get("data")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                    })
                    .collect();
            }
        }
        draft.priority = normalize_priority(&draft.priority);
        out.push(draft);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importers::default_mapping_for;

    #[tokio::test]
    async fn previews_xray_csv() {
        let content = include_str!("../../tests/fixtures/importers/xray.csv");
        let preview = XrayImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: content.as_bytes().to_vec(),
                filename: Some("xray.csv".into()),
                field_mapping: default_mapping_for("xray"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].key.as_deref(), Some("CALC-1"));
        assert_eq!(preview.cases[0].suite_path, vec!["Math", "Calc"]);
        assert_eq!(preview.cases[0].steps.len(), 3);
    }

    #[tokio::test]
    async fn previews_xray_json() {
        let content = include_str!("../../tests/fixtures/importers/xray.json");
        let preview = XrayImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("xray"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 1);
        assert_eq!(preview.cases[0].key.as_deref(), Some("CALC-1"));
        assert!(!preview.cases[0].steps.is_empty());
        assert!(preview.warnings.iter().any(|w| w.contains("prefer CSV")));
    }
}
