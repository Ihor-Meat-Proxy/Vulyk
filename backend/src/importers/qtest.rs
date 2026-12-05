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

pub struct QtestImporter;

#[async_trait]
impl Importer for QtestImporter {
    fn id(&self) -> &'static str {
        "qtest"
    }

    fn name(&self) -> &str {
        "qTest"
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
                vec!["qTest JSON paste is API-shaped; prefer CSV export from qTest.".into()],
            ),
            other => {
                return Err(AppError::BadRequest(format!(
                    "qtest: unsupported format '{other}' (use csv or json)"
                )))
            }
        };
        enforce_case_count(cases.len())?;
        if cases.iter().any(|c| c.suite_path.len() > 1) {
            warnings.push("Nested modules mapped to suite_path.".into());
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
                external_id: get_str_field(&row, &["pid", "PID", "Id", "id"]).map(str::to_string),
                ..Default::default()
            },
        );
        if let Some(id) = get_str_field(&row, &["pid", "PID", "Id", "id"]) {
            draft.key = Some(format!("QT-{id}"));
            draft.external_id = Some(id.to_string());
        }
        draft.priority = normalize_priority(&draft.priority);
        if let Some(module) =
            get_str_field(&row, &["module", "Module", "Module Path", "path", "folder"])
        {
            let path = split_folder_path(module);
            draft.suite_name = path.last().cloned();
            draft.suite_path = path;
        }
        let actions = get_str_field(
            &row,
            &[
                "test_step",
                "Test Step Description",
                "Step Description",
                "steps",
                "Action",
            ],
        );
        let expected = get_str_field(
            &row,
            &[
                "expected_result",
                "Expected Result",
                "Expected Outcome",
                "expected",
            ],
        );
        if actions.is_some() || expected.is_some() {
            draft.steps = steps_from_multiline(actions.unwrap_or(""), expected.unwrap_or(""));
        }
        if draft.precondition.is_empty() {
            if let Some(p) = get_str_field(&row, &["precondition", "Precondition", "Preconditions"])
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
        .map_err(|e| AppError::BadRequest(format!("qtest json: {e}")))?;
    let cases = value
        .get("items")
        .or_else(|| value.get("test_cases"))
        .or_else(|| value.as_array().map(|_| &value))
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::BadRequest("qtest: expected items array".into()))?;

    Ok(cases
        .iter()
        .map(|c| {
            let mut draft = draft_from_row(
                c,
                mapping,
                DraftDefaults {
                    external_id: c
                        .get("pid")
                        .or_else(|| c.get("id"))
                        .map(|v| v.to_string().trim_matches('"').to_string()),
                    ..Default::default()
                },
            );
            if draft.key.is_none() {
                draft.key = c
                    .get("pid")
                    .map(|v| format!("QT-{}", v.to_string().trim_matches('"')));
            }
            if draft.steps.is_empty() {
                if let Some(steps) = c
                    .get("test_steps")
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
                                .get("expected")
                                .or_else(|| s.get("expected_result"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            data: String::new(),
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
    async fn previews_qtest_csv() {
        let content = include_str!("../../tests/fixtures/importers/qtest.csv");
        let preview = QtestImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: content.as_bytes().to_vec(),
                filename: Some("qtest.csv".into()),
                field_mapping: default_mapping_for("qtest"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].key.as_deref(), Some("QT-TC-1"));
        assert_eq!(preview.cases[0].suite_path, vec!["Auth", "Login"]);
        assert_eq!(preview.cases[0].steps.len(), 2);
    }

    #[tokio::test]
    async fn previews_qtest_json_paste() {
        let content = include_str!("../../tests/fixtures/importers/qtest.json");
        let preview = QtestImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("qtest"),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 1);
        assert!(preview.warnings.iter().any(|w| w.contains("prefer CSV")));
    }
}
