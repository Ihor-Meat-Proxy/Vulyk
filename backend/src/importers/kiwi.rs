//! Kiwi TCMS importer — real JSON-RPC / dumpdata / UI CSV·XLSX exports (Kiwi 17.3 shapes).

use std::collections::HashMap;

use async_trait::async_trait;
use calamine::{Data, Reader};
use serde_json::{json, Map, Value};

use super::csv_generic::read_csv_objects;
use super::mapping::{normalize_priority, steps_from_multiline};
use super::persist::persist_cases;
use super::{ImportContext, ImportInput, Importer};
use crate::error::{AppError, AppResult};
use crate::limits::{enforce_case_count, enforce_cell_chars, enforce_row_count, enforce_zip_bomb};
use crate::models::{FieldMapping, ImportCaseDraft, ImportPreview, ImportReport, ImportStepDraft};

pub struct KiwiImporter;

#[async_trait]
impl Importer for KiwiImporter {
    fn id(&self) -> &'static str {
        "kiwi"
    }

    fn name(&self) -> &str {
        "Kiwi TCMS"
    }

    fn supported_formats(&self) -> &[&str] {
        &["json", "csv", "xlsx"]
    }

    fn accepted_extensions(&self) -> &[&str] {
        &["json", "csv", "xlsx", "xls"]
    }

    async fn preview(&self, input: ImportInput) -> AppResult<ImportPreview> {
        let format = input.format.as_str();
        let (cases, warnings) = match format {
            "json" => parse_json(input.text()?, &input.field_mapping)?,
            "csv" => (
                parse_csv_table(input.text()?)?,
                vec![
                    "Kiwi UI CSV export has no steps, requirement, notes, script, or plans.".into(),
                ],
            ),
            "xlsx" | "xls" => (
                parse_xlsx(&input.bytes)?,
                vec![
                    "Kiwi UI XLSX export has no steps, requirement, notes, script, or plans."
                        .into(),
                ],
            ),
            other => {
                return Err(AppError::BadRequest(format!(
                    "kiwi: unsupported format '{other}' (use json, csv, or xlsx)"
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

fn parse_json(
    content: &str,
    mapping: &FieldMapping,
) -> AppResult<(Vec<ImportCaseDraft>, Vec<String>)> {
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::BadRequest(format!("kiwi json: {e}")))?;

    if let Some(rows) = value.as_array() {
        if rows
            .first()
            .and_then(|r| r.get("model"))
            .and_then(|m| m.as_str())
            .is_some_and(|m| m.contains('.'))
        {
            return Ok((parse_dumpdata(rows, mapping)?, Vec::new()));
        }
        return Ok((
            rows.iter()
                .map(|c| case_from_rpc(c, None, mapping))
                .collect(),
            Vec::new(),
        ));
    }

    if value.get("jsonrpc").is_some() || value.get("result").and_then(|v| v.as_array()).is_some() {
        let result = value
            .get("result")
            .and_then(|v| v.as_array())
            .ok_or_else(|| AppError::BadRequest("kiwi jsonrpc: expected result array".into()))?;
        return Ok((
            result
                .iter()
                .map(|c| case_from_rpc(c, None, mapping))
                .collect(),
            Vec::new(),
        ));
    }

    if let Some(cases) = value.get("test_cases").and_then(|v| v.as_array()) {
        let plans = value.get("test_plans").cloned().unwrap_or(Value::Null);
        let plan_index = index_plans(&plans);
        return Ok((
            cases
                .iter()
                .map(|c| case_from_rpc(c, Some(&plan_index), mapping))
                .collect(),
            Vec::new(),
        ));
    }

    if let Some(cases) = value
        .get("testcases")
        .or_else(|| value.get("cases"))
        .and_then(|v| v.as_array())
    {
        return Ok((
            cases
                .iter()
                .map(|c| case_from_rpc(c, None, mapping))
                .collect(),
            Vec::new(),
        ));
    }

    Err(AppError::BadRequest(
        "kiwi: expected TestCase.filter array, JSON-RPC envelope, assembled bundle, or dumpdata"
            .into(),
    ))
}

struct PlanIndex {
    by_id: HashMap<i64, (String, Option<i64>)>,
}

fn index_plans(plans: &Value) -> PlanIndex {
    let mut by_id = HashMap::new();
    if let Some(arr) = plans.as_array() {
        for p in arr {
            let id = p
                .get("id")
                .or_else(|| p.get("pk"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if id == 0 {
                continue;
            }
            let name = p
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Plan")
                .to_string();
            let parent = p
                .get("parent")
                .or_else(|| p.get("parent_id"))
                .and_then(|v| if v.is_null() { None } else { v.as_i64() });
            by_id.insert(id, (name, parent));
        }
    }
    PlanIndex { by_id }
}

fn plan_path(index: &PlanIndex, plan_id: i64) -> Vec<String> {
    let mut chain = Vec::new();
    let mut cur = Some(plan_id);
    for _ in 0..32 {
        let Some(id) = cur else { break };
        let Some((name, parent)) = index.by_id.get(&id) else {
            break;
        };
        chain.push(name.clone());
        cur = *parent;
    }
    chain.reverse();
    chain
}

fn deepest_plan_path(index: &PlanIndex, plan_ids: &[i64]) -> Vec<String> {
    let mut best = Vec::new();
    for id in plan_ids {
        let path = plan_path(index, *id);
        if path.len() > best.len() {
            best = path;
        }
    }
    best
}

fn case_from_rpc(c: &Value, plans: Option<&PlanIndex>, _mapping: &FieldMapping) -> ImportCaseDraft {
    let id = c
        .get("id")
        .or_else(|| c.get("pk"))
        .map(|v| v.to_string().trim_matches('"').to_string())
        .unwrap_or_default();
    let summary = c
        .get("summary")
        .and_then(|v| v.as_str())
        .map(html_unescape)
        .unwrap_or_else(|| "Untitled case".into());
    let text = c.get("text").and_then(|v| v.as_str()).unwrap_or("");
    let parsed = parse_kiwi_text(text);

    let priority_raw = c
        .get("priority__value")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .or_else(|| {
            c.get("priority")
                .map(|v| v.to_string().trim_matches('"').to_string())
        })
        .unwrap_or_default();
    let status_raw = c
        .get("case_status__name")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .or_else(|| {
            c.get("case_status")
                .map(|v| v.to_string().trim_matches('"').to_string())
        })
        .unwrap_or_default();

    let mut suite_path = Vec::new();
    let mut suite_name = None;
    if let Some(idx) = plans {
        let plan_ids: Vec<i64> = c
            .get("plans")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| {
                        p.as_i64().or_else(|| {
                            p.get("id").or_else(|| p.get("pk")).and_then(|v| v.as_i64())
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        suite_path = deepest_plan_path(idx, &plan_ids);
        suite_name = suite_path.last().cloned();
    }
    if suite_path.is_empty() {
        if let Some(cat) = c
            .get("category__name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty() && *s != "--default--")
        {
            suite_name = Some(cat.to_string());
            suite_path = vec![cat.to_string()];
        }
    }

    let tags = extract_string_list(c.get("tags"));
    let components = extract_string_list(c.get("components"));

    let script = c.get("script").and_then(|v| v.as_str()).unwrap_or("");
    let is_automated = c
        .get("is_automated")
        .and_then(|v| v.as_bool())
        .unwrap_or(!script.is_empty());
    let automation_id = if is_automated && !script.trim().is_empty() {
        Some(script.trim().to_string())
    } else {
        None
    };

    let mut description = parsed.description;
    if let Some(req) = c
        .get("requirement")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        append_meta(&mut description, "Requirement", req);
    }
    if let Some(notes) = c
        .get("notes")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        append_meta(&mut description, "Notes", notes);
    }
    if !components.is_empty() {
        append_meta(&mut description, "Components", &components.join(", "));
    }
    for key in ["setup_duration", "testing_duration", "expected_duration"] {
        if let Some(raw) = c.get(key) {
            if let Some(s) = format_duration(raw) {
                append_meta(&mut description, key, &s);
            }
        }
    }

    let mut custom_fields = HashMap::new();
    if let Some(req) = c.get("requirement").cloned().filter(|v| !v.is_null()) {
        if !matches!(&req, Value::String(s) if s.is_empty()) {
            custom_fields.insert("requirement".into(), req);
        }
    }
    if !components.is_empty() {
        custom_fields.insert("components".into(), json!(components));
    }
    if let Some(args) = c.get("arguments").cloned().filter(|v| match v {
        Value::String(s) => !s.is_empty(),
        Value::Null => false,
        _ => true,
    }) {
        custom_fields.insert("arguments".into(), args);
    }
    if let Some(link) = c.get("extra_link").cloned().filter(|v| !v.is_null()) {
        custom_fields.insert("extra_link".into(), link);
    }

    let tc_key = if id.is_empty() {
        None
    } else {
        Some(format!("TC-{id}"))
    };

    ImportCaseDraft {
        key: tc_key.clone(),
        title: summary,
        description,
        precondition: parsed.precondition,
        priority: normalize_kiwi_priority(&priority_raw),
        status: normalize_kiwi_status(&status_raw),
        suite_name,
        suite_path,
        steps: parsed.steps,
        external_id: tc_key,
        automation_id,
        tags,
        source_fields: c.clone(),
        custom_fields,
    }
}

fn extract_string_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|x| match x {
                Value::String(s) => Some(s.trim().to_string()),
                Value::Object(o) => o
                    .get("name")
                    .and_then(|n| n.as_str())
                    .map(|s| s.trim().to_string()),
                _ => None,
            })
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::String(s)) => s
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

fn append_meta(description: &mut String, label: &str, value: &str) {
    if !description.is_empty() {
        description.push_str("\n\n");
    }
    description.push_str(label);
    description.push_str(": ");
    description.push_str(value.trim());
}

fn format_duration(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => n.as_f64().map(|f| format!("{f}s")),
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

fn normalize_kiwi_priority(raw: &str) -> String {
    let t = raw.trim();
    match t.to_ascii_uppercase().as_str() {
        "P1" | "1" => "critical".into(),
        "P2" | "2" => "high".into(),
        "P3" | "3" => "medium".into(),
        "P4" | "4" | "P5" | "5" => "low".into(),
        other if !other.is_empty() => normalize_priority(t),
        _ => "medium".into(),
    }
}

fn normalize_kiwi_status(raw: &str) -> String {
    match raw.trim().to_ascii_uppercase().as_str() {
        "CONFIRMED" | "2" => "ready".into(),
        "PROPOSED" | "1" | "NEED_UPDATE" | "4" => "draft".into(),
        "DISABLED" | "3" => "deprecated".into(),
        other if !other.is_empty() => other.to_ascii_lowercase(),
        _ => "draft".into(),
    }
}

struct ParsedText {
    precondition: String,
    steps: Vec<ImportStepDraft>,
    description: String,
}

fn parse_kiwi_text(raw: &str) -> ParsedText {
    let text = html_unescape(raw).replace("\r\n", "\n");
    let lower = text.to_ascii_lowercase();

    if lower.contains("**steps to reproduce**") {
        return parse_itemized(&text);
    }
    if lower.contains("**scenario**") || (lower.contains("**given**") && lower.contains("**when**"))
    {
        return parse_gherkin(&text);
    }
    if lower.contains("**setup:**") || lower.contains("**actions:**") {
        return parse_legacy(&text);
    }
    ParsedText {
        precondition: String::new(),
        steps: Vec::new(),
        description: text.trim().to_string(),
    }
}

fn parse_itemized(text: &str) -> ParsedText {
    let (steps_block, expected_block) = split_two_sections(
        text,
        &[
            "**Steps to reproduce**:",
            "**Steps to reproduce:**",
            "**Steps to reproduce**",
        ],
        &[
            "**Expected results**:",
            "**Expected results:**",
            "**Expected results**",
            "**Expected result**:",
            "**Expected result:**",
        ],
    );
    let actions = numbered_lines(&steps_block);
    let expecteds = numbered_lines(&expected_block);
    let steps = if actions.is_empty() && expecteds.is_empty() {
        steps_from_multiline(&steps_block, &expected_block)
    } else {
        pair_steps(&actions, &expecteds)
    };
    ParsedText {
        precondition: String::new(),
        steps,
        description: String::new(),
    }
}

fn parse_gherkin(text: &str) -> ParsedText {
    let mut precondition = String::new();
    let mut whens = Vec::new();
    let mut thens = Vec::new();
    let mut scenario = String::new();
    for line in text.lines() {
        let t = line.trim();
        let lower = t.to_ascii_lowercase();
        if let Some(rest) = strip_md_label(t, &["**Scenario**:", "**Scenario:**", "**Scenario**"]) {
            scenario = rest;
        } else if let Some(rest) = strip_md_label(t, &["**Given**"]) {
            if !precondition.is_empty() {
                precondition.push(' ');
            }
            precondition.push_str(&rest);
        } else if lower.starts_with("**when**") {
            if let Some(rest) = strip_md_label(t, &["**When**"]) {
                whens.push(rest);
            }
        } else if lower.starts_with("**then**") {
            if let Some(rest) = strip_md_label(t, &["**Then**"]) {
                thens.push(rest);
            }
        } else if lower.starts_with("**and**") {
            if let Some(rest) = strip_md_label(t, &["**And**"]) {
                if thens.is_empty() {
                    whens.push(rest);
                } else {
                    thens.push(rest);
                }
            }
        }
    }
    let steps = pair_steps(&whens, &thens);
    let description = if scenario.is_empty() {
        String::new()
    } else {
        format!("Scenario: {scenario}")
    };
    ParsedText {
        precondition,
        steps,
        description,
    }
}

fn parse_legacy(text: &str) -> ParsedText {
    let setup = section_after(
        text,
        &["**Setup:**", "**Setup**:"],
        &[
            "**Actions:**",
            "**Actions**:",
            "**Expected result:**",
            "**Expected result**:",
            "**Breakdown:**",
        ],
    );
    let actions = section_after(
        text,
        &["**Actions:**", "**Actions**:"],
        &[
            "**Expected result:**",
            "**Expected result**:",
            "**Breakdown:**",
            "**Breakdown**:",
        ],
    );
    let expected = section_after(
        text,
        &["**Expected result:**", "**Expected result**:"],
        &["**Breakdown:**", "**Breakdown**:"],
    );
    let breakdown = section_after(text, &["**Breakdown:**", "**Breakdown**:"], &[]);
    let action_lines = numbered_lines(&actions);
    let steps = if action_lines.is_empty() {
        steps_from_multiline(&actions, &expected)
    } else {
        let expecteds = if expected.trim().is_empty() {
            Vec::new()
        } else {
            vec![expected.trim().to_string()]
        };
        pair_steps(&action_lines, &expecteds)
    };
    ParsedText {
        precondition: setup.trim().to_string(),
        steps,
        description: breakdown.trim().to_string(),
    }
}

fn split_two_sections(text: &str, start_labels: &[&str], mid_labels: &[&str]) -> (String, String) {
    let lower = text.to_ascii_lowercase();
    let start = find_label_pos(&lower, start_labels);
    let mid = find_label_pos(&lower, mid_labels);
    match (start, mid) {
        (Some((s_idx, s_len)), Some((m_idx, m_len))) if m_idx > s_idx => (
            text[s_idx + s_len..m_idx].to_string(),
            text[m_idx + m_len..].to_string(),
        ),
        (Some((s_idx, s_len)), None) => (text[s_idx + s_len..].to_string(), String::new()),
        (None, Some((m_idx, m_len))) => (String::new(), text[m_idx + m_len..].to_string()),
        _ => (text.to_string(), String::new()),
    }
}

fn section_after(text: &str, start_labels: &[&str], end_labels: &[&str]) -> String {
    let lower = text.to_ascii_lowercase();
    let Some((s_idx, s_len)) = find_label_pos(&lower, start_labels) else {
        return String::new();
    };
    let rest = &text[s_idx + s_len..];
    let rest_lower = rest.to_ascii_lowercase();
    if end_labels.is_empty() {
        return rest.to_string();
    }
    if let Some((e_idx, _)) = find_label_pos(&rest_lower, end_labels) {
        rest[..e_idx].to_string()
    } else {
        rest.to_string()
    }
}

fn find_label_pos(lower: &str, labels: &[&str]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for label in labels {
        let l = label.to_ascii_lowercase();
        if let Some(idx) = lower.find(&l) {
            if best.map(|(b, _)| idx < b).unwrap_or(true) {
                best = Some((idx, label.len()));
            }
        }
    }
    best
}

fn strip_md_label(line: &str, labels: &[&str]) -> Option<String> {
    let t = line.trim();
    for label in labels {
        if t.len() >= label.len() && t[..label.len()].eq_ignore_ascii_case(label) {
            return Some(
                t[label.len()..]
                    .trim()
                    .trim_start_matches(':')
                    .trim()
                    .to_string(),
            );
        }
    }
    None
}

fn numbered_lines(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in block.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let rest = if let Some(pos) = t.find(". ") {
            let num = &t[..pos];
            if num.chars().all(|c| c.is_ascii_digit()) {
                t[pos + 2..].trim()
            } else {
                t
            }
        } else if let Some(stripped) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            stripped.trim()
        } else {
            t
        };
        if !rest.is_empty() {
            out.push(html_unescape(rest));
        }
    }
    out
}

fn pair_steps(actions: &[String], expecteds: &[String]) -> Vec<ImportStepDraft> {
    if actions.is_empty() && expecteds.is_empty() {
        return Vec::new();
    }
    if actions.is_empty() {
        return expecteds
            .iter()
            .map(|e| ImportStepDraft {
                action: String::new(),
                expected_result: e.clone(),
                data: String::new(),
            })
            .collect();
    }
    let mut steps = Vec::with_capacity(actions.len());
    for (i, action) in actions.iter().enumerate() {
        let expected = if i + 1 == actions.len() && expecteds.len() > actions.len() {
            expecteds[i..].join("\n")
        } else {
            expecteds.get(i).cloned().unwrap_or_default()
        };
        steps.push(ImportStepDraft {
            action: action.clone(),
            expected_result: expected,
            data: String::new(),
        });
    }
    steps
}

fn html_unescape(s: &str) -> String {
    s.replace("&amp;quot;", "\"")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#39;", "'")
}

fn parse_dumpdata(rows: &[Value], mapping: &FieldMapping) -> AppResult<Vec<ImportCaseDraft>> {
    let mut priorities: HashMap<i64, String> = HashMap::new();
    let mut statuses: HashMap<i64, String> = HashMap::new();
    let mut categories: HashMap<i64, String> = HashMap::new();
    let mut tags: HashMap<i64, String> = HashMap::new();
    let mut components: HashMap<i64, String> = HashMap::new();
    let mut plans: HashMap<i64, (String, Option<i64>)> = HashMap::new();
    let mut case_tags: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut case_components: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut case_plans: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut cases = Vec::new();

    for row in rows {
        let model = row.get("model").and_then(|v| v.as_str()).unwrap_or("");
        let pk = row.get("pk").and_then(|v| v.as_i64()).unwrap_or(0);
        let fields = row.get("fields").cloned().unwrap_or(Value::Null);
        match model {
            "management.priority" => {
                if let Some(v) = fields.get("value").and_then(|v| v.as_str()) {
                    priorities.insert(pk, v.to_string());
                }
            }
            "testcases.testcasestatus" => {
                if let Some(v) = fields.get("name").and_then(|v| v.as_str()) {
                    statuses.insert(pk, v.to_string());
                }
            }
            "testcases.category" => {
                if let Some(v) = fields.get("name").and_then(|v| v.as_str()) {
                    categories.insert(pk, v.to_string());
                }
            }
            "management.tag" => {
                if let Some(v) = fields.get("name").and_then(|v| v.as_str()) {
                    tags.insert(pk, v.to_string());
                }
            }
            "management.component" => {
                if let Some(v) = fields.get("name").and_then(|v| v.as_str()) {
                    components.insert(pk, v.to_string());
                }
            }
            "testplans.testplan" => {
                let name = fields
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Plan")
                    .to_string();
                let parent = fields.get("parent").and_then(|v| v.as_i64());
                plans.insert(pk, (name, parent));
            }
            "testcases.testcasetag" => {
                if let (Some(case), Some(tag)) = (
                    fields.get("case").and_then(|v| v.as_i64()),
                    fields.get("tag").and_then(|v| v.as_i64()),
                ) {
                    case_tags.entry(case).or_default().push(tag);
                }
            }
            "testcases.testcasecomponent" => {
                if let (Some(case), Some(comp)) = (
                    fields.get("case").and_then(|v| v.as_i64()),
                    fields.get("component").and_then(|v| v.as_i64()),
                ) {
                    case_components.entry(case).or_default().push(comp);
                }
            }
            "testcases.testcaseplan" => {
                if let (Some(case), Some(plan)) = (
                    fields.get("case").and_then(|v| v.as_i64()),
                    fields.get("plan").and_then(|v| v.as_i64()),
                ) {
                    case_plans.entry(case).or_default().push(plan);
                }
            }
            "testcases.testcase" => cases.push((pk, fields)),
            _ => {}
        }
    }

    if cases.is_empty() {
        return Err(AppError::BadRequest(
            "kiwi dumpdata: no testcases.testcase rows".into(),
        ));
    }

    let plan_index = PlanIndex { by_id: plans };
    let mut out = Vec::with_capacity(cases.len());
    for (pk, fields) in cases {
        let mut obj = Map::new();
        if let Some(m) = fields.as_object() {
            for (k, v) in m {
                obj.insert(k.clone(), v.clone());
            }
        }
        obj.insert("id".into(), json!(pk));
        if let Some(pid) = fields.get("priority").and_then(|v| v.as_i64()) {
            if let Some(v) = priorities.get(&pid) {
                obj.insert("priority__value".into(), json!(v));
            }
        }
        if let Some(sid) = fields.get("case_status").and_then(|v| v.as_i64()) {
            if let Some(v) = statuses.get(&sid) {
                obj.insert("case_status__name".into(), json!(v));
            }
        }
        if let Some(cid) = fields.get("category").and_then(|v| v.as_i64()) {
            if let Some(v) = categories.get(&cid) {
                obj.insert("category__name".into(), json!(v));
            }
        }
        let tag_names: Vec<String> = case_tags
            .get(&pk)
            .into_iter()
            .flatten()
            .filter_map(|tid| tags.get(tid).cloned())
            .collect();
        obj.insert("tags".into(), json!(tag_names));
        let comp_names: Vec<String> = case_components
            .get(&pk)
            .into_iter()
            .flatten()
            .filter_map(|cid| components.get(cid).cloned())
            .collect();
        obj.insert("components".into(), json!(comp_names));
        let plan_ids = case_plans.get(&pk).cloned().unwrap_or_default();
        obj.insert("plans".into(), json!(plan_ids));
        out.push(case_from_rpc(
            &Value::Object(obj),
            Some(&plan_index),
            mapping,
        ));
    }
    Ok(out)
}

fn parse_csv_table(content: &str) -> AppResult<Vec<ImportCaseDraft>> {
    let rows = read_csv_objects(content)?;
    let mut out = Vec::new();
    for (idx, row) in rows.into_iter().enumerate() {
        enforce_row_count(idx + 1)?;
        out.push(case_from_ui_row(&row)?);
    }
    Ok(out)
}

fn parse_xlsx(bytes: &[u8]) -> AppResult<Vec<ImportCaseDraft>> {
    enforce_zip_bomb(bytes)?;
    let mut workbook = calamine::open_workbook_auto_from_rs(std::io::Cursor::new(bytes))
        .map_err(|e| AppError::BadRequest(format!("kiwi xlsx: {e}")))?;
    let sheet = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| AppError::BadRequest("kiwi xlsx: no sheets".into()))?;
    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|e| AppError::BadRequest(format!("kiwi xlsx sheet: {e}")))?;
    let mut rows = range.rows();
    // DataTables XLSX puts a title row above the header row.
    let headers: Vec<String> = loop {
        let row = rows
            .next()
            .ok_or_else(|| AppError::BadRequest("kiwi xlsx: no header row".into()))?;
        let cells: Vec<String> = row.iter().map(cell_string).collect();
        let joined = cells.join(" ").to_ascii_lowercase();
        if joined.contains("summary") && (joined.contains("id") || cells.iter().any(|c| c == "ID"))
        {
            break cells;
        }
    };
    let mut out = Vec::new();
    for (idx, record) in rows.enumerate() {
        enforce_row_count(idx + 1)?;
        let mut map = Map::new();
        for (i, header) in headers.iter().enumerate() {
            if header.is_empty() {
                continue;
            }
            let val = record.get(i).map(cell_string).unwrap_or_default();
            enforce_cell_chars(&val)?;
            let key = header.clone();
            let lower = key.to_lowercase();
            let cell = Value::String(val);
            map.insert(key, cell.clone());
            map.entry(lower).or_insert(cell);
        }
        if map
            .get("Summary")
            .or_else(|| map.get("summary"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
        {
            continue;
        }
        out.push(case_from_ui_row(&Value::Object(map))?);
    }
    if out.is_empty() {
        return Err(AppError::BadRequest("kiwi xlsx: no data rows".into()));
    }
    Ok(out)
}

fn cell_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("ERR:{e:?}"),
    }
}

fn case_from_ui_row(row: &Value) -> AppResult<ImportCaseDraft> {
    let id = row
        .get("ID")
        .or_else(|| row.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let title = row
        .get("Summary")
        .or_else(|| row.get("summary"))
        .and_then(|v| v.as_str())
        .map(html_unescape)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("kiwi csv/xlsx: missing Summary".into()))?;
    let category = row
        .get("Category")
        .or_else(|| row.get("category"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty() && *s != "--default--")
        .map(str::to_string);
    let priority = row
        .get("Priority")
        .or_else(|| row.get("priority"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let status = row
        .get("Status")
        .or_else(|| row.get("status"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let tags = extract_string_list(row.get("Tags").or_else(|| row.get("tags")));
    let components = extract_string_list(row.get("Component").or_else(|| row.get("component")));

    let mut description = String::new();
    if !components.is_empty() {
        append_meta(&mut description, "Components", &components.join(", "));
    }

    let tc_key = if id.is_empty() {
        None
    } else {
        Some(format!("TC-{id}"))
    };

    Ok(ImportCaseDraft {
        key: tc_key.clone(),
        title,
        description,
        precondition: String::new(),
        priority: normalize_kiwi_priority(priority),
        status: normalize_kiwi_status(status),
        suite_name: category.clone(),
        suite_path: category.into_iter().collect(),
        steps: Vec::new(),
        external_id: tc_key,
        automation_id: None,
        tags,
        source_fields: row.clone(),
        custom_fields: HashMap::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importers::default_mapping_for;

    #[test]
    fn parses_itemized_text() {
        let p = parse_kiwi_text(
            "**Steps to reproduce**:\n\n1. Open\n2. Click\n\n**Expected results**:\n\n1. Seen\n2. Done\n",
        );
        assert_eq!(p.steps.len(), 2);
        assert_eq!(p.steps[0].action, "Open");
        assert_eq!(p.steps[0].expected_result, "Seen");
    }

    #[test]
    fn parses_gherkin_text() {
        let p = parse_kiwi_text(
            "**Scenario**: Expired card\n  **Given** a cart\n  **When** I pay\n  **Then** error &quot;Card expired&quot; shows\n",
        );
        assert!(p.precondition.contains("a cart"));
        assert_eq!(p.steps.len(), 1);
        assert!(p.steps[0].action.contains("I pay"));
        assert!(p.steps[0].expected_result.contains("\"Card expired\""));
    }

    #[test]
    fn parses_legacy_text() {
        let p = parse_kiwi_text(
            "**Setup:**\nGuest\n\n**Actions:**\n1. Add item\n2. Checkout\n\n**Expected result:**\nOrder created\n\n**Breakdown:**\nSHOP-77\n",
        );
        assert_eq!(p.precondition, "Guest");
        assert_eq!(p.steps.len(), 2);
        assert!(
            p.steps[1].expected_result.contains("Order created")
                || p.steps[0].expected_result.contains("Order created")
                || p.steps
                    .last()
                    .unwrap()
                    .expected_result
                    .contains("Order created")
        );
        assert!(p.description.contains("SHOP-77"));
    }

    #[test]
    fn parses_free_text() {
        let p = parse_kiwi_text("Search for `ipone` and verify suggestions.");
        assert!(p.steps.is_empty());
        assert!(p.description.contains("ipone"));
    }

    #[tokio::test]
    async fn previews_filter_array() {
        let content = include_str!("../../tests/fixtures/importers/kiwi/TestCase.filter.json");
        let preview = KiwiImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("kiwi"),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 12);
        let c1 = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-1"))
            .unwrap();
        assert_eq!(c1.priority, "critical");
        assert_eq!(c1.status, "ready");
        assert_eq!(c1.steps.len(), 3);
        assert_eq!(c1.suite_path, vec!["Checkout"]);
        assert!(c1.description.contains("Requirement: SHOP-101"));

        let gherkin = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-3"))
            .unwrap();
        assert!(!gherkin.steps.is_empty());
        assert!(gherkin.precondition.contains("cart"));

        let legacy = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-5"))
            .unwrap();
        assert_eq!(legacy.status, "deprecated");
        assert!(!legacy.steps.is_empty());

        let free = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-10"))
            .unwrap();
        assert!(free.steps.is_empty());
        assert!(free.description.contains("ipone"));

        let auto = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-2"))
            .unwrap();
        assert!(auto.automation_id.as_deref().unwrap().contains("pay_card"));
    }

    #[tokio::test]
    async fn previews_jsonrpc_envelope() {
        let content = include_str!(
            "../../tests/fixtures/importers/kiwi/TestCase.filter.raw-jsonrpc-envelope.json"
        );
        let preview = KiwiImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("kiwi"),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 12);
    }

    #[tokio::test]
    async fn previews_assembled_bundle_with_plan_folders() {
        let content =
            include_str!("../../tests/fixtures/importers/kiwi/kiwi-export-assembled.json");
        let preview = KiwiImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("kiwi"),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 12);
        let c1 = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-1"))
            .unwrap();
        assert!(c1.tags.iter().any(|t| t == "smoke"));
        assert!(
            c1.suite_path.len() >= 2,
            "expected plan tree path, got {:?}",
            c1.suite_path
        );
    }

    #[tokio::test]
    async fn previews_dumpdata() {
        let content = include_str!("../../tests/fixtures/importers/kiwi/tcms-apps.dumpdata.json");
        let preview = KiwiImporter
            .preview(ImportInput {
                format: "json".into(),
                bytes: content.as_bytes().to_vec(),
                filename: None,
                field_mapping: default_mapping_for("kiwi"),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 12);
        let c1 = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-1"))
            .unwrap();
        assert_eq!(c1.title, "Add a product to the cart");
        assert!(c1.tags.iter().any(|t| t == "smoke"));
        assert!(c1.description.contains("00:02:00") || c1.description.contains("setup_duration"));
    }

    #[tokio::test]
    async fn previews_ui_csv_with_unescape_and_warning() {
        let content = include_str!("../../tests/fixtures/importers/kiwi/cases.csv");
        let preview = KiwiImporter
            .preview(ImportInput {
                format: "csv".into(),
                bytes: content.as_bytes().to_vec(),
                filename: Some("cases.csv".into()),
                field_mapping: default_mapping_for("kiwi"),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 12);
        assert!(preview.warnings.iter().any(|w| w.contains("no steps")));
        let quoted = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-7"))
            .unwrap();
        assert!(quoted.title.contains("\"brand\""), "got {}", quoted.title);
        assert!(quoted.steps.is_empty());
    }

    #[tokio::test]
    async fn previews_ui_xlsx() {
        let bytes = include_bytes!("../../tests/fixtures/importers/kiwi/cases.xlsx");
        let preview = KiwiImporter
            .preview(ImportInput {
                format: "xlsx".into(),
                bytes: bytes.to_vec(),
                filename: Some("cases.xlsx".into()),
                field_mapping: default_mapping_for("kiwi"),
                options: json!({}),
            })
            .await
            .expect("preview");
        assert_eq!(preview.total, 12);
        assert!(preview.warnings.iter().any(|w| w.contains("no steps")));
        let quoted = preview
            .cases
            .iter()
            .find(|c| c.external_id.as_deref() == Some("TC-7"))
            .unwrap();
        assert!(
            quoted.title.contains("\"brand\"") || quoted.title.contains("brand"),
            "got {}",
            quoted.title
        );
    }
}
