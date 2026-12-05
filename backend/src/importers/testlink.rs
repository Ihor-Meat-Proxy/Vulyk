//! TestLink XML export — nested `<testsuite>` → `suite_path`, HTML CDATA → Markdown.

use async_trait::async_trait;
use quick_xml::events::Event;
use quick_xml::Reader;
use serde_json::json;

use super::html_to_md::html_to_markdown;
use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::limits::{enforce_case_count, enforce_cell_chars, enforce_row_count};
use crate::models::{ImportCaseDraft, ImportPreview, ImportReport, ImportStepDraft};

pub struct TestLinkImporter;

#[async_trait]
impl Importer for TestLinkImporter {
    fn id(&self) -> &'static str {
        "testlink"
    }

    fn name(&self) -> &str {
        "TestLink"
    }

    fn supported_formats(&self) -> &[&str] {
        &["xml"]
    }

    fn accepted_extensions(&self) -> &[&str] {
        &["xml"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let cases = parse_xml(input.text()?)?;
        enforce_case_count(cases.len())?;
        Ok(ImportPreview {
            importer_id: self.id().into(),
            format: "xml".into(),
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

fn parse_xml(content: &str) -> AppResult<Vec<ImportCaseDraft>> {
    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(true);

    let mut suite_stack: Vec<String> = Vec::new();
    let mut cases = Vec::new();
    let mut buf = Vec::new();

    let mut in_testcase = false;
    let mut tc_title = String::new();
    let mut tc_external_id: Option<String> = None;
    let mut tc_path: Vec<String> = Vec::new();
    let mut tc_summary = String::new();
    let mut tc_precond = String::new();
    let mut tc_steps: Vec<ImportStepDraft> = Vec::new();
    let mut in_steps = false;
    let mut step_action = String::new();
    let mut step_expected = String::new();
    let mut in_step = false;
    let mut text_target: Option<&'static str> = None;
    let mut case_idx = 0usize;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                "testsuite" => {
                    let mut suite_name = "Suite".to_string();
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == "name" {
                            suite_name = attr.value.to_string();
                        }
                    }
                    suite_stack.push(suite_name);
                }
                "testcase" => {
                    in_testcase = true;
                    case_idx += 1;
                    enforce_row_count(case_idx)?;
                    tc_title = "Untitled".into();
                    tc_external_id = None;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            "name" => tc_title = attr.value.to_string(),
                            "internalid" | "id" => {
                                tc_external_id = Some(attr.value.to_string());
                            }
                            _ => {}
                        }
                    }
                    tc_path = suite_stack.clone();
                    tc_summary.clear();
                    tc_precond.clear();
                    tc_steps.clear();
                    in_steps = false;
                    in_step = false;
                }
                "summary" if in_testcase => text_target = Some("summary"),
                "preconditions" if in_testcase => text_target = Some("preconditions"),
                "steps" if in_testcase => in_steps = true,
                "step" if in_steps => {
                    in_step = true;
                    step_action.clear();
                    step_expected.clear();
                }
                "actions" if in_step => text_target = Some("actions"),
                "expectedresults" if in_step => text_target = Some("expected"),
                _ => {}
            },
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                "testsuite" => {
                    suite_stack.pop();
                }
                "testcase" if in_testcase => {
                    enforce_cell_chars(&tc_title)?;
                    let description = html_to_markdown(&tc_summary);
                    let precondition = html_to_markdown(&tc_precond);
                    enforce_cell_chars(&description)?;
                    enforce_cell_chars(&precondition)?;
                    let suite_name = tc_path.last().cloned();
                    cases.push(ImportCaseDraft {
                        key: tc_external_id.clone(),
                        title: tc_title.clone(),
                        description,
                        precondition,
                        priority: "medium".into(),
                        status: "draft".into(),
                        suite_name,
                        suite_path: tc_path.clone(),
                        steps: std::mem::take(&mut tc_steps),
                        external_id: tc_external_id.take(),
                        automation_id: None,
                        tags: Vec::new(),
                        source_fields: json!({ "name": tc_title }),
                        custom_fields: Default::default(),
                    });
                    in_testcase = false;
                }
                "summary" | "preconditions" | "actions" | "expectedresults" => {
                    text_target = None;
                }
                "step" if in_step => {
                    let action = html_to_markdown(&step_action);
                    let expected = html_to_markdown(&step_expected);
                    if !action.is_empty() {
                        tc_steps.push(ImportStepDraft {
                            action,
                            expected_result: expected,
                            data: String::new(),
                        });
                    }
                    in_step = false;
                }
                "steps" => in_steps = false,
                _ => {}
            },
            Ok(Event::Text(t)) => {
                if let Some(target) = text_target {
                    let decoded = t.as_ref();
                    let text = quick_xml::escape::unescape(decoded)
                        .map(|u| u.into_owned())
                        .unwrap_or_else(|_| decoded.to_string());
                    append_text(
                        target,
                        &text,
                        &mut tc_summary,
                        &mut tc_precond,
                        &mut step_action,
                        &mut step_expected,
                    );
                }
            }
            Ok(Event::CData(t)) => {
                if let Some(target) = text_target {
                    append_text(
                        target,
                        t.as_ref(),
                        &mut tc_summary,
                        &mut tc_precond,
                        &mut step_action,
                        &mut step_expected,
                    );
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(AppError::BadRequest(format!("testlink xml: {e}")));
            }
            _ => {}
        }
        buf.clear();
    }

    if cases.is_empty() {
        return Err(AppError::BadRequest(
            "testlink xml: no testcase nodes".into(),
        ));
    }
    Ok(cases)
}

fn append_text(
    target: &str,
    text: &str,
    summary: &mut String,
    precond: &mut String,
    action: &mut String,
    expected: &mut String,
) {
    match target {
        "summary" => summary.push_str(text),
        "preconditions" => precond.push_str(text),
        "actions" => action.push_str(text),
        "expected" => expected.push_str(text),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FieldMapping;

    #[tokio::test]
    async fn previews_nested_testlink_xml() {
        let content = include_str!("../../tests/fixtures/importers/testlink.xml");
        let preview = TestLinkImporter
            .preview(ImportInput {
                format: "xml".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 2);
        assert_eq!(preview.cases[0].title, "User login");
        assert_eq!(preview.cases[0].suite_path, vec!["Smoke", "Auth"]);
        assert_eq!(preview.cases[0].steps.len(), 2);
        assert!(preview.cases[0].description.contains("Login with"));
        assert!(preview.cases[0].description.contains("valid"));
        assert!(!preview.cases[0].description.contains("<p>"));
        assert!(preview.cases[0].precondition.contains("User exists"));
        assert_eq!(preview.cases[1].title, "Logout");
        assert_eq!(preview.cases[1].suite_path, vec!["Smoke", "Auth"]);
    }

    #[tokio::test]
    async fn rejects_empty_testlink() {
        let err = TestLinkImporter
            .preview(ImportInput {
                format: "xml".into(),
                bytes: b"<testsuite name=\"Empty\"></testsuite>".to_vec(),
                filename: None,
                field_mapping: FieldMapping::default(),
                options: json!({}),
            })
            .await
            .expect_err("empty");
        assert!(err.to_string().contains("no testcase"));
    }
}
