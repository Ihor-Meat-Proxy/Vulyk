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

pub struct QaseImporter;

#[async_trait]
impl Importer for QaseImporter {
    fn id(&self) -> &'static str {
        "qase"
    }

    fn name(&self) -> &str {
        "Qase"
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
                vec!["Qase JSON paste is API-shaped; prefer CSV export from Qase.".into()],
            ),
            other => {
                return Err(AppError::BadRequest(format!(
                    "qase: unsupported format '{other}' (use csv or json)"
                )))
            }
        };
        enforce_case_count(cases.len())?;
        if cases.iter().any(|c| c.suite_path.len() > 1) {
            warnings.push("Nested suites mapped to suite_path.".into());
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
                external_id: get_str_field(&row, &["ID", "Id", "id", "Case ID"])
                    .map(str::to_string),
                ..Default::default()
            },
        );
        if let Some(id) = get_str_field(&row, &["ID", "Id", "id", "Case ID"]) {
            draft.key = Some(format!("QASE-{id}"));
            draft.external_id = Some(id.to_string());
        }
        draft.priority = normalize_priority(&draft.priority);
        if let Some(suite) = get_str_field(&row, &["Suite", "suite", "Suite path", "Folder"]) {
            let path = split_folder_path(suite);
            draft.suite_name = path.last().cloned();
            draft.suite_path = path;
        }
        let actions = get_str_field(
            &row,
            &["Steps Actions", "Steps", "Action", "steps", "Steps action"],
        );
        let expected = get_str_field(
            &row,
            &[
                "Steps Expected Result",
                "Expected result",
                "Expected Result",
                "expected",
            ],
        );
        if actions.is_some() || expected.is_some() {
            draft.steps = steps_from_multiline(actions.unwrap_or(""), expected.unwrap_or(""));
        }
        if draft.precondition.is_empty() {
            if let Some(p) =
                get_str_field(&row, &["Preconditions", "Precondition", "preconditions"])
            {
                draft.precondition = p.to_string();
            }
        }
        out.push(draft);
    }
    Ok(out)
}

fn parse_json(content: &str, mapping: &FieldMapping) -> AppResult<Vec<ImportCaseDraft>> {
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::BadRequest(format!("qase json: {e}")))?;
    let cases = value
        .pointer("/result/entities")
        .or_else(|| value.get("cases"))
        .or_else(|| value.get("entities"))
        .or_else(|| value.as_array().map(|_| &value))
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::BadRequest("qase: expected cases array".into()))?;

    Ok(cases
        .iter()
        .map(|c| {
            let mut draft = draft_from_row(
                c,
                mapping,
                DraftDefaults {
                    external_id: c
                        .get("id")
                        .map(|v| v.to_string().trim_matches('"').to_string()),
                    ..Default::default()
                },
            );
            if draft.key.is_none() {
                draft.key = c
                    .get("id")
                    .map(|v| format!("QASE-{}", v.to_string().trim_matches('"')));
            }
            if draft.steps.is_empty() {
                if let Some(steps) = c.get("steps").and_then(|v| v.as_array()) {
                    draft.steps = steps
                        .iter()
                        .map(|s| ImportStepDraft {
                            action: s
                                .get("action")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            expected_result: s
                                .get("expected_result")
                                .or_else(|| s.get("expected"))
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
            draft
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importers::default_mapping_for;

    #[tokio::test]
    async fn previews_qase_csv() {
        let content = include_str!("../../tests/fixtures/importers/qase.csv");
        let preview = QaseImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: content.as_bytes().to_vec(),
                filename: Some("qase.csv".into()),
                field_mapping: default_mapping_for("qase"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].key.as_deref(), Some("QASE-1"));
        assert_eq!(preview.cases[0].suite_path, vec!["Auth", "Login"]);
        assert_eq!(preview.cases[0].steps.len(), 2);
    }

    #[tokio::test]
    async fn previews_qase_json_paste() {
        let content = include_str!("../../tests/fixtures/importers/qase.json");
        let preview = QaseImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("qase"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 1);
        assert!(preview.warnings.iter().any(|w| w.contains("prefer CSV")));
    }
}
