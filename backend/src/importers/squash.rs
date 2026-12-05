//! Squash TM importer — real XLS/XLSX export/import workbook layout.

use std::collections::HashMap;
use std::io::Cursor;

use async_trait::async_trait;
use calamine::{Data, Reader};
use serde_json::{json, Value};

use super::html_to_md::{html_to_markdown, split_squash_path};
use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::limits::{enforce_case_count, enforce_cell_chars, enforce_row_count, enforce_zip_bomb};
use crate::models::{ImportCaseDraft, ImportPreview, ImportReport, ImportStepDraft};

pub struct SquashImporter;

#[async_trait]
impl Importer for SquashImporter {
    fn id(&self) -> &'static str {
        "squash"
    }

    fn name(&self) -> &str {
        "Squash TM"
    }

    fn supported_formats(&self) -> &[&str] {
        &["xls", "xlsx"]
    }

    fn accepted_extensions(&self) -> &[&str] {
        &["xls", "xlsx", "xlsm"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let (cases, warnings) = match input.format.as_str() {
            "xls" | "xlsx" | "xlsm" => parse_workbook(&input.bytes)?,
            other => {
                return Err(AppError::BadRequest(format!(
                    "squash unsupported format: {other} (expected xls or xlsx)"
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

fn parse_workbook(bytes: &[u8]) -> AppResult<(Vec<ImportCaseDraft>, Vec<String>)> {
    if bytes.is_empty() {
        return Err(AppError::BadRequest("squash workbook is empty".into()));
    }
    if bytes.len() >= 2 && &bytes[..2] == b"PK" {
        enforce_zip_bomb(bytes)?;
    }

    let cursor = Cursor::new(bytes);
    let mut workbook = calamine::open_workbook_auto_from_rs(cursor)
        .map_err(|e| AppError::BadRequest(format!("squash workbook: {e}")))?;

    let sheet_names = workbook.sheet_names().to_vec();
    let test_cases_name = find_sheet(&sheet_names, "TEST_CASES")
        .ok_or_else(|| AppError::BadRequest("squash workbook missing TEST_CASES sheet".into()))?;
    let steps_name = find_sheet(&sheet_names, "STEPS");

    let tc_range = workbook
        .worksheet_range(&test_cases_name)
        .map_err(|e| AppError::BadRequest(format!("squash TEST_CASES: {e}")))?;
    let mut rows = tc_range.rows();
    let header = rows
        .next()
        .ok_or_else(|| AppError::BadRequest("squash TEST_CASES has no header row".into()))?;
    let (headers, cuf_headers) = header_map(header);

    let mut warnings = Vec::new();
    if find_sheet(&sheet_names, "PARAMETERS").is_some() {
        // Presence alone is enough; detailed rows handled below if non-empty.
    }
    for optional in ["PARAMETERS", "DATASETS", "LINK_REQ_TC"] {
        if let Some(name) = find_sheet(&sheet_names, optional) {
            if let Ok(range) = workbook.worksheet_range(&name) {
                let data_rows = range.rows().count().saturating_sub(1);
                if data_rows > 0 {
                    warnings.push(format!(
                        "{optional} sheet has {data_rows} row(s); not imported yet"
                    ));
                }
            }
        }
    }

    let mut steps_by_owner: HashMap<String, Vec<(i64, ImportStepDraft, bool)>> = HashMap::new();
    if let Some(name) = steps_name {
        if let Ok(range) = workbook.worksheet_range(&name) {
            let mut srows = range.rows();
            if let Some(sheader) = srows.next() {
                let (sh, _) = header_map(sheader);
                for (idx, row) in srows.enumerate() {
                    enforce_row_count(idx + 1)?;
                    if row_blank(row) {
                        continue;
                    }
                    let owner_id = cell_string(row, &sh, "TC_OWNER_ID");
                    if owner_id.is_empty() {
                        continue;
                    }
                    let step_num = cell_int(row, &sh, "TC_STEP_NUM").unwrap_or(0);
                    let is_call = cell_int(row, &sh, "TC_STEP_IS_CALL_STEP").unwrap_or(0) == 1;
                    let action_raw = cell_string(row, &sh, "TC_STEP_ACTION");
                    let expected_raw = cell_string(row, &sh, "TC_STEP_EXPECTED_RESULT");
                    enforce_cell_chars(&action_raw)?;
                    enforce_cell_chars(&expected_raw)?;
                    let action = html_to_markdown(&action_raw);
                    let expected = if is_call {
                        String::new()
                    } else {
                        html_to_markdown(&expected_raw)
                    };
                    steps_by_owner.entry(owner_id).or_default().push((
                        step_num,
                        ImportStepDraft {
                            action,
                            expected_result: expected,
                            data: cell_string(row, &sh, "TC_STEP_CALL_DATASET"),
                        },
                        is_call,
                    ));
                }
            }
        }
    }

    let mut cases = Vec::new();
    for (idx, row) in rows.enumerate() {
        enforce_row_count(idx + 1)?;
        if row_blank(row) {
            continue;
        }
        // ACTION (C/U) is optional Squash import-template column — ignore when present.
        let _ = cell_string(row, &headers, "ACTION");

        let tc_path = cell_string(row, &headers, "TC_PATH");
        let tc_name = cell_string(row, &headers, "TC_NAME");
        let title = if tc_name.is_empty() {
            split_squash_path(&tc_path)
                .last()
                .cloned()
                .unwrap_or_else(|| "Untitled".into())
        } else {
            tc_name
        };
        enforce_cell_chars(&title)?;

        let mut path_parts = split_squash_path(&tc_path);
        if path_parts.len() > 1 {
            // Drop project segment + case name → folder path.
            path_parts.pop(); // case name
            if !path_parts.is_empty() {
                path_parts.remove(0); // project
            }
        } else {
            path_parts.clear();
        }

        let tc_id = cell_string(row, &headers, "TC_ID");
        let tc_uuid = cell_string(row, &headers, "TC_UUID");
        let tc_ref = cell_string(row, &headers, "TC_REFERENCE");
        let external_id = first_nonempty([&tc_uuid, &tc_id, &tc_ref]);

        let description = html_to_markdown(&cell_string(row, &headers, "TC_DESCRIPTION"));
        let precondition = html_to_markdown(&cell_string(row, &headers, "TC_PRE_REQUISITE"));
        enforce_cell_chars(&description)?;
        enforce_cell_chars(&precondition)?;

        let priority = map_weight(&cell_string(row, &headers, "TC_WEIGHT"));
        let status = map_status(&cell_string(row, &headers, "TC_STATUS"));

        let mut custom_fields = HashMap::new();
        for header in &cuf_headers {
            let code = header
                .strip_prefix("TC_CUF_")
                .or_else(|| header.strip_prefix("tc_cuf_"))
                .unwrap_or(header);
            let val = cell_string(row, &headers, header);
            if !val.is_empty() {
                custom_fields.insert(code.to_string(), Value::String(val));
            }
        }
        // Pass-through nature/type codes as custom fields / tags when present.
        for (key, col) in [
            ("nature", "TC_NATURE"),
            ("type", "TC_TYPE"),
            ("kind", "TC_KIND"),
        ] {
            let val = cell_string(row, &headers, col);
            if !val.is_empty() {
                custom_fields
                    .entry(key.into())
                    .or_insert(Value::String(val));
            }
        }

        let mut steps = Vec::new();
        if let Some(list) = steps_by_owner.get_mut(&tc_id) {
            list.sort_by_key(|(n, _, _)| *n);
            for (_, step, is_call) in list.drain(..) {
                if is_call {
                    warnings.push(format!(
                        "case '{title}': call-step imported as plain action (called case not expanded)"
                    ));
                }
                if steps.len() >= crate::limits::MAX_STEPS_PER_CASE {
                    return Err(AppError::BadRequest(format!(
                        "case '{title}': more than {} steps",
                        crate::limits::MAX_STEPS_PER_CASE
                    )));
                }
                steps.push(step);
            }
        }

        let suite_name = path_parts.last().cloned();
        cases.push(ImportCaseDraft {
            key: if tc_ref.is_empty() {
                None
            } else {
                Some(tc_ref)
            },
            title,
            description,
            precondition,
            priority,
            status,
            suite_name,
            suite_path: path_parts,
            steps,
            external_id,
            automation_id: None,
            tags: Vec::new(),
            source_fields: json!({
                "tc_id": tc_id,
                "tc_uuid": tc_uuid,
                "tc_path": tc_path,
            }),
            custom_fields,
        });
    }

    if cases.is_empty() {
        return Err(AppError::BadRequest(
            "squash TEST_CASES contained no data rows".into(),
        ));
    }
    Ok((cases, warnings))
}

fn find_sheet(names: &[String], wanted: &str) -> Option<String> {
    let wanted_l = wanted.to_ascii_lowercase();
    names
        .iter()
        .find(|n| n.eq_ignore_ascii_case(&wanted_l))
        .cloned()
}

fn header_map(row: &[Data]) -> (HashMap<String, usize>, Vec<String>) {
    let mut map = HashMap::new();
    let mut cuf = Vec::new();
    for (i, cell) in row.iter().enumerate() {
        let name = data_to_string(cell).trim().to_string();
        if name.is_empty() {
            continue;
        }
        map.insert(name.to_ascii_uppercase(), i);
        // Keep original casing for lookup of mixed-case CUF headers.
        map.insert(name.clone(), i);
        if name.to_ascii_uppercase().starts_with("TC_CUF_") {
            cuf.push(name);
        }
    }
    (map, cuf)
}

fn cell_string(row: &[Data], headers: &HashMap<String, usize>, name: &str) -> String {
    let idx = headers
        .get(&name.to_ascii_uppercase())
        .or_else(|| headers.get(name))
        .copied();
    let Some(i) = idx else {
        return String::new();
    };
    row.get(i).map(data_to_string).unwrap_or_default()
}

fn cell_int(row: &[Data], headers: &HashMap<String, usize>, name: &str) -> Option<i64> {
    let s = cell_string(row, headers, name);
    if s.is_empty() {
        return None;
    }
    if let Ok(i) = s.parse::<i64>() {
        return Some(i);
    }
    s.parse::<f64>().ok().map(|f| f as i64)
}

fn data_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if f.fract() == 0.0 && *f >= i64::MIN as f64 && *f <= i64::MAX as f64 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#{e:?}"),
    }
}

fn row_blank(row: &[Data]) -> bool {
    row.iter()
        .all(|c| matches!(c, Data::Empty) || data_to_string(c).trim().is_empty())
}

fn first_nonempty(vals: [&str; 3]) -> Option<String> {
    vals.iter()
        .find(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
}

fn map_weight(code: &str) -> String {
    match code.trim().to_ascii_uppercase().as_str() {
        "VERY_HIGH" => "critical".into(),
        "HIGH" => "high".into(),
        "MEDIUM" => "medium".into(),
        "LOW" => "low".into(),
        "" => "medium".into(),
        other => other.to_ascii_lowercase(),
    }
}

fn map_status(code: &str) -> String {
    match code.trim().to_ascii_uppercase().as_str() {
        "APPROVED" => "ready".into(),
        "WORK_IN_PROGRESS" | "UNDER_REVIEW" | "TO_BE_UPDATED" => "draft".into(),
        "OBSOLETE" => "deprecated".into(),
        "" => "draft".into(),
        other => other.to_ascii_lowercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FieldMapping;

    #[tokio::test]
    async fn previews_synthetic_xlsx() {
        let bytes = include_bytes!(
            "../../tests/fixtures/importers/squash/synthetic/squash-export-synthetic.xlsx"
        );
        let preview = SquashImporter
            .preview(ImportInput {
                format: "xlsx".into(),
                bytes: bytes.to_vec(),
                filename: Some("squash-export-synthetic.xlsx".into()),
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 6);
        let login = preview
            .cases
            .iter()
            .find(|c| c.title == "Login with slash path")
            .expect("Login with slash path");
        assert_eq!(
            login.suite_path,
            vec!["Folder A".to_string(), "Sub/WithSlash".to_string()]
        );
        assert!(!login.steps.is_empty());
        assert!(login.external_id.as_ref().is_some_and(|s| s.contains('-')));
        assert_eq!(login.priority, "critical");
        assert_eq!(login.status, "ready");
        assert!(login.custom_fields.contains_key("EXEC_TYPE"));
        assert!(
            login.description.contains("**")
                || login.description.contains("login")
                || !login.description.is_empty()
        );

        let empty = preview
            .cases
            .iter()
            .find(|c| c.title.starts_with("Empty case"))
            .expect("empty steps case");
        assert!(empty.steps.is_empty());
        assert_eq!(empty.priority, "high");
        assert_eq!(empty.status, "draft");

        assert!(preview.warnings.iter().any(|w| w.contains("call-step")));
        assert!(preview.warnings.iter().any(|w| w.contains("PARAMETERS")));
        assert!(preview.warnings.iter().any(|w| w.contains("LINK_REQ_TC")));

        let obsolete = preview
            .cases
            .iter()
            .find(|c| c.title == "Obsolete smoke")
            .expect("obsolete");
        assert_eq!(obsolete.status, "deprecated");
    }

    #[tokio::test]
    async fn rejects_missing_test_cases_sheet() {
        let bytes = include_bytes!(
            "../../tests/fixtures/importers/squash/synthetic/missing-test-cases-sheet.xlsx"
        );
        let err = SquashImporter
            .preview(ImportInput {
                format: "xlsx".into(),
                bytes: bytes.to_vec(),
                filename: Some("missing.xlsx".into()),
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect_err("missing sheet");
        assert!(matches!(err, AppError::BadRequest(_)));
    }

    #[tokio::test]
    async fn rejects_empty_test_cases() {
        let bytes =
            include_bytes!("../../tests/fixtures/importers/squash/synthetic/empty-test-cases.xlsx");
        let err = SquashImporter
            .preview(ImportInput {
                format: "xlsx".into(),
                bytes: bytes.to_vec(),
                filename: None,
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect_err("empty");
        assert!(matches!(err, AppError::BadRequest(_)));
    }

    #[tokio::test]
    async fn rejects_corrupt_xlsx() {
        let bytes = include_bytes!("../../tests/fixtures/importers/squash/synthetic/corrupt.xlsx");
        let err = SquashImporter
            .preview(ImportInput {
                format: "xlsx".into(),
                bytes: bytes.to_vec(),
                filename: Some("corrupt.xlsx".into()),
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect_err("corrupt");
        assert!(matches!(err, AppError::BadRequest(_)));
    }
}
