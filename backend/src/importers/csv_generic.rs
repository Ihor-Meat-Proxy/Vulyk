use async_trait::async_trait;
use serde_json::{Map, Value};

use super::mapping::{draft_from_row, DraftDefaults};
use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::limits::{self, enforce_case_count, enforce_cell_chars, enforce_row_count};
use crate::models::{ImportPreview, ImportReport};

pub struct GenericCsvImporter;

#[async_trait]
impl Importer for GenericCsvImporter {
    fn id(&self) -> &'static str {
        "csv"
    }

    fn name(&self) -> &str {
        "Generic CSV"
    }

    fn supported_formats(&self) -> &[&str] {
        &["csv"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let cases = parse_csv(input.text()?, &input.field_mapping)?;
        enforce_case_count(cases.len())?;
        Ok(ImportPreview {
            importer_id: self.id().into(),
            format: "csv".into(),
            total: cases.len(),
            cases,
            warnings: Vec::new(),
            field_mapping: input.field_mapping,
        })
    }

    async fn run(&self, ctx: ImportContext, input: ImportInput) -> AppResult<ImportReport> {
        let preview = self.preview(input).await?;
        persist_cases(&ctx.pool, ctx.project_id, self.id(), &preview.cases).await
    }
}

/// Parse CSV into JSON objects keyed by header (shared by vendor CSV importers).
pub(crate) fn read_csv_objects(content: &str) -> AppResult<Vec<Value>> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(content.as_bytes());
    let headers = reader
        .headers()
        .map_err(|e| AppError::BadRequest(format!("csv headers: {e}")))?
        .clone();
    let mut out = Vec::new();
    for (idx, record) in reader.records().enumerate() {
        enforce_row_count(idx + 1)?;
        let record = record.map_err(|e| AppError::BadRequest(format!("csv row {idx}: {e}")))?;
        let mut map = Map::new();
        for (i, header) in headers.iter().enumerate() {
            let val = record.get(i).unwrap_or("");
            enforce_cell_chars(val)?;
            let key = header.to_string();
            let lower = key.to_lowercase();
            let cell = Value::String(val.to_string());
            map.insert(key, cell.clone());
            // Alias Title Case vendor headers to lowercase for default mappings.
            map.entry(lower).or_insert(cell);
        }
        out.push(Value::Object(map));
    }
    if out.is_empty() {
        return Err(AppError::BadRequest("csv contained no data rows".into()));
    }
    Ok(out)
}

fn parse_csv(
    content: &str,
    mapping: &crate::models::FieldMapping,
) -> AppResult<Vec<crate::models::ImportCaseDraft>> {
    let mut out = Vec::new();
    for (idx, row) in read_csv_objects(content)?.into_iter().enumerate() {
        out.push(draft_from_row(&row, mapping, DraftDefaults::default()));
        if out
            .last()
            .map(|c| c.steps.len() > limits::MAX_STEPS_PER_CASE)
            .unwrap_or(false)
        {
            return Err(AppError::BadRequest(format!(
                "csv row {idx}: more than {} steps",
                limits::MAX_STEPS_PER_CASE
            )));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FieldMapping;

    #[tokio::test]
    async fn previews_generic_csv() {
        let content = include_str!("../../tests/fixtures/importers/generic.csv");
        let preview = GenericCsvImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: FieldMapping::default(),
                options: serde_json::json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].title, "Open login page");
        assert_eq!(preview.cases[0].steps.len(), 2);
    }
}
