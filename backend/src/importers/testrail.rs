//! TestRail importer — CSV export columns + API/JSON paste; XML kept as best-effort.

use async_trait::async_trait;
use serde_json::{json, Map, Value};

use super::mapping::{draft_from_row, normalize_priority, DraftDefaults};
use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::limits::{enforce_case_count, enforce_cell_chars, enforce_row_count};
use crate::models::{FieldMapping, ImportCaseDraft, ImportPreview, ImportReport, ImportStepDraft};

pub struct TestRailImporter;

#[async_trait]
impl Importer for TestRailImporter {
    fn id(&self) -> &'static str {
        "testrail"
    }

    fn name(&self) -> &str {
        "TestRail"
    }

    fn supported_formats(&self) -> &[&str] {
        &["csv", "xml", "json", "api"]
    }

    fn accepted_extensions(&self) -> &[&str] {
        &["csv", "xml", "json"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let (cases, warnings) = match input.format.as_str() {
            "csv" => (parse_csv(input.text()?, &input.field_mapping)?, Vec::new()),
            "json" | "api" => (
                parse_json(input.text()?, &input.field_mapping)?,
                vec!["json/api paste uses TestRail API-shaped objects, not the CSV export".into()],
            ),
            "xml" => (
                parse_xml(input.text()?)?,
                vec!["testrail xml is best-effort; prefer CSV export".into()],
            ),
            other => {
                return Err(AppError::BadRequest(format!(
                    "testrail unsupported format: {other}"
                )))
            }
        };
        enforce_case_count(cases.len())?;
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
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(content.as_bytes());
    let headers = reader
        .headers()
        .map_err(|e| AppError::BadRequest(format!("testrail csv headers: {e}")))?
        .clone();
    let mut out = Vec::new();
    for (idx, record) in reader.records().enumerate() {
        enforce_row_count(idx + 1)?;
        let record =
            record.map_err(|e| AppError::BadRequest(format!("testrail csv row {idx}: {e}")))?;
        let mut map = Map::new();
        for (i, header) in headers.iter().enumerate() {
            let val = record.get(i).unwrap_or("");
            enforce_cell_chars(val)?;
            map.insert(header.to_string(), Value::String(val.to_string()));
        }
        let row = Value::Object(map);
        let mut draft = draft_from_row(
            &row,
            mapping,
            DraftDefaults {
                external_id: get_str(&row, &["id", "ID", "case_id"]).map(|s| s.to_string()),
                ..Default::default()
            },
        );
        if draft.key.is_none() {
            if let Some(id) = get_str(&row, &["id", "ID", "case_id"]) {
                draft.key = Some(format!("TR-{id}"));
            }
        }
        draft.priority = normalize_priority(&map_priority_id(&draft.priority));
        if let Some(section) = get_str(&row, &["section", "Section", "suite"]) {
            let path = split_section_path(section);
            draft.suite_name = path.last().cloned();
            draft.suite_path = path;
        }
        if draft.steps.is_empty() {
            draft.steps = steps_from_text(
                get_str(&row, &["custom_steps", "Steps", "steps"]).unwrap_or(""),
                get_str(&row, &["custom_expected", "Expected Result", "expected"]).unwrap_or(""),
            );
        }
        if draft.precondition.is_empty() {
            if let Some(p) = get_str(&row, &["custom_preconds", "Preconditions", "preconds"]) {
                draft.precondition = p.to_string();
            }
        }
        out.push(draft);
    }
    if out.is_empty() {
        return Err(AppError::BadRequest("testrail csv: no data rows".into()));
    }
    Ok(out)
}

fn parse_json(content: &str, mapping: &FieldMapping) -> AppResult<Vec<ImportCaseDraft>> {
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::BadRequest(format!("testrail json: {e}")))?;
    let cases = value
        .get("cases")
        .or_else(|| value.as_array().map(|_| &value))
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::BadRequest("testrail: expected cases array".into()))?;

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
                    .map(|v| format!("TR-{}", v.to_string().trim_matches('"')));
            }
            if draft.steps.is_empty() {
                if let Some(separated) = c.get("custom_steps_separated").and_then(|v| v.as_array())
                {
                    draft.steps = separated
                        .iter()
                        .map(|s| ImportStepDraft {
                            action: s
                                .get("content")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            expected_result: s
                                .get("expected")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            data: String::new(),
                        })
                        .collect();
                }
            }
            draft.priority = normalize_priority(&draft.priority);
            if let Some(section) = c.get("section").and_then(|v| v.as_str()) {
                let path = split_section_path(section);
                draft.suite_name = path.last().cloned();
                draft.suite_path = path;
            }
            draft
        })
        .collect())
}

fn parse_xml(content: &str) -> AppResult<Vec<ImportCaseDraft>> {
    let mut cases = Vec::new();
    for chunk in content.split("<case").skip(1) {
        let id = attr(chunk, "id").map(str::to_string);
        let title = tag_text(chunk, "title").unwrap_or_else(|| "Untitled".into());
        let section = tag_text(chunk, "section").unwrap_or_default();
        let path = split_section_path(&section);
        cases.push(ImportCaseDraft {
            key: id.clone().map(|i| format!("TR-{i}")),
            title,
            description: tag_text(chunk, "custom_steps").unwrap_or_default(),
            precondition: tag_text(chunk, "custom_preconds").unwrap_or_default(),
            priority: "medium".into(),
            status: "draft".into(),
            suite_name: path.last().cloned(),
            suite_path: path,
            steps: Vec::new(),
            external_id: id,
            automation_id: None,
            tags: Vec::new(),
            source_fields: json!({}),
            custom_fields: Default::default(),
        });
    }
    if cases.is_empty() {
        return Err(AppError::BadRequest("testrail xml: no case nodes".into()));
    }
    Ok(cases)
}

fn split_section_path(section: &str) -> Vec<String> {
    section
        .split(['/', '>'])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn map_priority_id(raw: &str) -> String {
    match raw.trim() {
        "1" => "low".into(),
        "2" => "medium".into(),
        "3" => "high".into(),
        "4" => "critical".into(),
        other => other.to_string(),
    }
}

fn steps_from_text(steps: &str, expected: &str) -> Vec<ImportStepDraft> {
    let actions: Vec<&str> = steps
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if actions.is_empty() {
        return Vec::new();
    }
    let expecteds: Vec<&str> = expected
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    actions
        .into_iter()
        .enumerate()
        .map(|(i, action)| ImportStepDraft {
            action: action.to_string(),
            expected_result: expecteds.get(i).unwrap_or(&"").to_string(),
            data: String::new(),
        })
        .collect()
}

fn get_str<'a>(row: &'a Value, keys: &[&str]) -> Option<&'a str> {
    for k in keys {
        if let Some(s) = row
            .get(*k)
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        {
            return Some(s);
        }
    }
    None
}

fn attr<'a>(chunk: &'a str, name: &str) -> Option<&'a str> {
    let pattern = format!("{name}=\"");
    let start = chunk.find(&pattern)? + pattern.len();
    let end = chunk[start..].find('"')? + start;
    Some(&chunk[start..end])
}

fn tag_text(chunk: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = chunk.find(&open)? + open.len();
    let end = chunk[start..].find(&close)? + start;
    Some(chunk[start..end].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importers::default_mapping_for;

    #[tokio::test]
    async fn previews_testrail_csv_with_section_path() {
        let csv = include_str!("../../tests/fixtures/importers/testrail.csv");
        let preview = TestRailImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: csv.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("testrail"),
                options: json!({}),
            })
            .await
            .expect("csv");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].title, "Export report");
        assert_eq!(
            preview.cases[0].suite_path,
            vec!["Reports".to_string(), "Exports".to_string()]
        );
        assert_eq!(preview.cases[0].priority, "high");
        assert_eq!(preview.cases[0].steps.len(), 2);
        assert_eq!(preview.cases[0].steps[0].action, "Open reports");
        assert_eq!(preview.cases[0].steps[0].expected_result, "List visible");
    }

    #[tokio::test]
    async fn previews_testrail_json() {
        let json = include_str!("../../tests/fixtures/importers/testrail.json");
        let preview = TestRailImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: json.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("testrail"),
                options: json!({}),
            })
            .await
            .expect("json");
        assert_eq!(preview.cases[0].title, "Verify cart totals");
        assert!(!preview.warnings.is_empty());
    }
}
