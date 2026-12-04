//! CTRF (Common Test Report Format) parser — https://ctrf.io (#318).
//!
//! Accepts the standard envelope `{ "results": { "tool", "summary", "tests" } }`
//! and ignores unknown extra fields. Invalid JSON or a missing `results.tests`
//! array returns a clear error (mapped to 4xx by ingest routes).

use chrono::{DateTime, TimeZone, Utc};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::limits::MAX_UPLOAD_BYTES;
use crate::models::{
    build_identity_key, normalize_attempt_status, BulkResultItem, CreateResultAttempt,
    CreateResultAttemptStep, IngestAttachment, ResultParameter, BROKEN, FAILED, PASSED, SKIPPED,
    UNKNOWN,
};

use super::case_key::extract_case_key;

/// Soft ceiling for CTRF report bodies (shared with other ingest uploads).
const MAX_CTRF_JSON_BYTES: usize = MAX_UPLOAD_BYTES;
const MAX_CTRF_TESTS: usize = 100_000;
const MAX_CTRF_STEPS_PER_TEST: usize = 10_000;
const MAX_CTRF_RETRY_ATTEMPTS: usize = 1_000;
const MAX_CTRF_ATTACHMENTS_PER_TEST: usize = 1_000;

#[derive(Debug, Deserialize)]
struct CtrfDocument {
    #[serde(default)]
    results: Option<CtrfResults>,
    /// Some producers put tests at the top level; rejected with a clear message.
    #[serde(default)]
    tests: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct CtrfResults {
    #[serde(default)]
    tool: Option<CtrfTool>,
    #[serde(default)]
    summary: Option<Value>,
    #[serde(default)]
    tests: Vec<CtrfTest>,
    #[serde(default)]
    environment: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct CtrfTool {
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CtrfTest {
    #[serde(default)]
    name: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    start: Option<f64>,
    #[serde(default)]
    stop: Option<f64>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    trace: Option<String>,
    #[serde(default)]
    suite: Option<SuiteField>,
    #[serde(default)]
    #[serde(alias = "filePath", alias = "filepath")]
    file_path: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    #[serde(alias = "rawStatus")]
    raw_status: Option<String>,
    #[serde(default)]
    retries: Option<i32>,
    #[serde(default)]
    #[serde(alias = "retryAttempts")]
    retry_attempts: Vec<CtrfAttempt>,
    #[serde(default)]
    flaky: Option<bool>,
    #[serde(default)]
    #[serde(alias = "threadId")]
    thread_id: Option<String>,
    #[serde(default)]
    steps: Vec<CtrfStep>,
    #[serde(default)]
    attachments: Vec<CtrfAttachment>,
    #[serde(default)]
    screenshot: Option<String>,
    #[serde(default)]
    parameters: Option<Value>,
    #[serde(default)]
    labels: Option<Value>,
    #[serde(default)]
    extra: Option<Value>,
    #[serde(default)]
    #[serde(alias = "testId")]
    test_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum SuiteField {
    One(String),
    Many(Vec<String>),
}

impl SuiteField {
    fn as_list(&self) -> Vec<String> {
        match self {
            SuiteField::One(s) => {
                if s.is_empty() {
                    vec![]
                } else {
                    vec![s.clone()]
                }
            }
            SuiteField::Many(v) => v.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct CtrfAttempt {
    /// Spec attempt number (1-based); order in the array is authoritative.
    #[serde(default)]
    #[allow(dead_code)]
    attempt: Option<i32>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    trace: Option<String>,
    #[serde(default)]
    start: Option<f64>,
    #[serde(default)]
    stop: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct CtrfStep {
    #[serde(default)]
    name: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    duration: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct CtrfAttachment {
    #[serde(default)]
    name: String,
    #[serde(default, alias = "contentType")]
    content_type: String,
    #[serde(default)]
    path: Option<String>,
    /// Optional embedded bytes (non-standard but useful for tests / uploaders).
    #[serde(default, alias = "contentBase64", alias = "base64")]
    content_base64: Option<String>,
}

/// Parse a CTRF JSON document into bulk result items.
pub fn parse_ctrf(content: &str) -> Result<CtrfDoc, String> {
    // GOOD: validate input size before deserialization (CodeQL rust/unsafe-deserialization).
    if content.len() > MAX_CTRF_JSON_BYTES {
        return Err(format!("CTRF JSON exceeds {MAX_CTRF_JSON_BYTES} bytes"));
    }
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err("empty CTRF payload".into());
    }
    if !trimmed.starts_with('{') {
        return Err("CTRF JSON must be an object".into());
    }
    let doc: CtrfDocument =
        serde_json::from_str(trimmed).map_err(|e| format!("invalid CTRF JSON: {e}"))?;

    let Some(results) = doc.results else {
        if doc.tests.is_some() {
            return Err(
                "CTRF document must wrap tests under results.tests (got top-level tests)".into(),
            );
        }
        return Err("CTRF document missing results object".into());
    };
    if results.tests.is_empty() {
        return Err("CTRF results.tests array is empty".into());
    }
    if results.tests.len() > MAX_CTRF_TESTS {
        return Err(format!("too many CTRF tests (max {MAX_CTRF_TESTS})"));
    }
    for (i, t) in results.tests.iter().enumerate() {
        if t.steps.len() > MAX_CTRF_STEPS_PER_TEST {
            return Err(format!(
                "results.tests[{i}] has too many steps (max {MAX_CTRF_STEPS_PER_TEST})"
            ));
        }
        if t.retry_attempts.len() > MAX_CTRF_RETRY_ATTEMPTS {
            return Err(format!(
                "results.tests[{i}] has too many retryAttempts (max {MAX_CTRF_RETRY_ATTEMPTS})"
            ));
        }
        if t.attachments.len() > MAX_CTRF_ATTACHMENTS_PER_TEST {
            return Err(format!(
                "results.tests[{i}] has too many attachments (max {MAX_CTRF_ATTACHMENTS_PER_TEST})"
            ));
        }
    }

    let run_name = results
        .tool
        .as_ref()
        .and_then(|t| t.name.clone())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| Some("CTRF".into()));

    let items: Vec<BulkResultItem> = results.tests.into_iter().map(to_item).collect();
    Ok(CtrfDoc {
        results: items,
        run_name,
        environment: results.environment,
        summary: results.summary,
    })
}

#[derive(Debug)]
pub struct CtrfDoc {
    pub results: Vec<BulkResultItem>,
    pub run_name: Option<String>,
    pub environment: Option<Value>,
    pub summary: Option<Value>,
}

fn map_status(status: &str, raw_status: Option<&str>, extra: Option<&Value>) -> String {
    let lower = status.trim().to_ascii_lowercase();
    match lower.as_str() {
        "passed" | "pass" => PASSED.to_string(),
        "skipped" | "pending" => SKIPPED.to_string(),
        "other" => UNKNOWN.to_string(),
        "failed" | "fail" | "failure" => {
            if looks_like_error(raw_status, extra) {
                BROKEN.to_string()
            } else {
                FAILED.to_string()
            }
        }
        "broken" | "error" | "errored" => BROKEN.to_string(),
        "" => UNKNOWN.to_string(),
        other => normalize_attempt_status(other),
    }
}

fn looks_like_error(raw_status: Option<&str>, extra: Option<&Value>) -> bool {
    if let Some(raw) = raw_status {
        let r = raw.to_ascii_lowercase();
        if matches!(
            r.as_str(),
            "error" | "errored" | "broken" | "timedout" | "timed_out" | "interrupted"
        ) {
            return true;
        }
    }
    if let Some(extra) = extra {
        if let Some(t) = extra
            .get("errorType")
            .or_else(|| extra.get("error_type"))
            .and_then(|v| v.as_str())
        {
            let t = t.to_ascii_lowercase();
            if t.contains("error") || t.contains("exception") || t.contains("timeout") {
                return true;
            }
        }
    }
    false
}

fn ms_timestamp(ms: Option<f64>) -> Option<DateTime<Utc>> {
    let ms = ms?;
    if !ms.is_finite() || ms <= 0.0 {
        return None;
    }
    Utc.timestamp_millis_opt(ms as i64).single()
}

fn duration_ms(d: Option<f64>) -> Option<i32> {
    d.filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| v.round() as i32)
}

fn parameters_from_value(v: &Value) -> Vec<ResultParameter> {
    match v {
        Value::Object(map) => map
            .iter()
            .map(|(k, val)| ResultParameter {
                name: k.clone(),
                value: match val {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                },
                excluded: false,
            })
            .collect(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|item| {
                let name = item.get("name")?.as_str()?.to_string();
                let value = item
                    .get("value")
                    .map(|v| match v {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .unwrap_or_default();
                let excluded = item
                    .get("excluded")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                Some(ResultParameter {
                    name,
                    value,
                    excluded,
                })
            })
            .collect(),
        _ => vec![],
    }
}

fn case_key_from_test(t: &CtrfTest) -> Option<String> {
    if let Some(extra) = &t.extra {
        for key in ["case_key", "vulyk_key", "test_key", "caseKey"] {
            if let Some(v) = extra.get(key).and_then(|x| x.as_str()) {
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_ascii_uppercase());
                }
            }
        }
    }
    if let Some(labels) = &t.labels {
        if let Some(obj) = labels.as_object() {
            for key in ["case_key", "vulyk_key", "test_key"] {
                if let Some(v) = obj.get(key) {
                    let s = match v {
                        Value::String(s) => s.as_str(),
                        Value::Array(a) => a.first().and_then(|x| x.as_str()).unwrap_or(""),
                        _ => "",
                    };
                    if !s.trim().is_empty() {
                        return Some(s.trim().to_ascii_uppercase());
                    }
                }
            }
        }
    }
    extract_case_key(&t.name).or_else(|| t.file_path.as_deref().and_then(extract_case_key))
}

fn automation_id_from_test(t: &CtrfTest) -> Option<String> {
    if let Some(extra) = &t.extra {
        for key in ["automation_id", "vulyk_automation_id", "automationId"] {
            if let Some(v) = extra.get(key).and_then(|x| x.as_str()) {
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    t.test_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn map_steps(steps: &[CtrfStep]) -> Vec<CreateResultAttemptStep> {
    steps
        .iter()
        .map(|s| CreateResultAttemptStep {
            name: s.name.clone(),
            status: if s.status.trim().is_empty() {
                UNKNOWN.to_string()
            } else {
                map_status(&s.status, None, None)
            },
            duration_ms: duration_ms(s.duration),
            message: String::new(),
            trace: String::new(),
            kind: "step".into(),
            parameters: json!({}),
            steps: vec![],
        })
        .collect()
}

fn to_item(t: CtrfTest) -> BulkResultItem {
    let status = map_status(&t.status, t.raw_status.as_deref(), t.extra.as_ref());
    let message = t.message.clone().unwrap_or_default();
    let trace = t.trace.clone().unwrap_or_default();
    let dur_ms = duration_ms(t.duration);
    let started_at = ms_timestamp(t.start);
    let finished_at = ms_timestamp(t.stop).or_else(|| {
        started_at.and_then(|s| dur_ms.map(|ms| s + chrono::Duration::milliseconds(ms as i64)))
    });
    let suite_list = t.suite.as_ref().map(|s| s.as_list()).unwrap_or_default();
    let external_id = {
        let suite_prefix = if suite_list.is_empty() {
            String::new()
        } else {
            format!("{}::", suite_list.join("/"))
        };
        let base = if t.name.is_empty() {
            t.file_path.clone().unwrap_or_else(|| "unnamed".into())
        } else {
            t.name.clone()
        };
        format!("{suite_prefix}{base}")
    };

    let mut attempts: Vec<CreateResultAttempt> = Vec::new();
    for (idx, prior) in t.retry_attempts.iter().enumerate() {
        let a_status = map_status(&prior.status, None, None);
        attempts.push(CreateResultAttempt {
            attempt_index: idx as i32,
            status: a_status,
            started_at: ms_timestamp(prior.start),
            finished_at: ms_timestamp(prior.stop),
            duration_ms: duration_ms(prior.duration),
            message: prior.message.clone().unwrap_or_default(),
            trace: prior.trace.clone().unwrap_or_default(),
            host: None,
            thread: t.thread_id.clone(),
            steps: vec![],
        });
    }
    if !attempts.is_empty() || t.retries.unwrap_or(0) > 0 || !t.steps.is_empty() {
        // Final attempt = CTRF test object (excludes retryAttempts by spec).
        attempts.push(CreateResultAttempt {
            attempt_index: attempts.len() as i32,
            status: status.clone(),
            started_at,
            finished_at,
            duration_ms: dur_ms,
            message: message.clone(),
            trace: trace.clone(),
            host: None,
            thread: t.thread_id.clone(),
            steps: map_steps(&t.steps),
        });
    }

    let mut attachments = Vec::new();
    let mut attachment_refs = Vec::new();
    if let Some(b64) = t
        .screenshot
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        attachments.push(IngestAttachment {
            filename: "screenshot.png".into(),
            content_type: "image/png".into(),
            kind: Some("screenshot".into()),
            content_base64: b64.to_string(),
            owner_attempt_index: None,
        });
    }
    for att in &t.attachments {
        if let Some(b64) = att
            .content_base64
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let name = if att.name.trim().is_empty() {
                "attachment.bin".into()
            } else {
                att.name.clone()
            };
            let ct = if att.content_type.trim().is_empty() {
                "application/octet-stream".into()
            } else {
                att.content_type.clone()
            };
            attachments.push(IngestAttachment {
                filename: name,
                content_type: ct,
                kind: None,
                content_base64: b64.to_string(),
                owner_attempt_index: None,
            });
        } else {
            attachment_refs.push(json!({
                "name": att.name,
                "contentType": att.content_type,
                "path": att.path,
            }));
        }
    }

    let params = t
        .parameters
        .as_ref()
        .map(parameters_from_value)
        .unwrap_or_default();
    let case_key = case_key_from_test(&t);
    let identity_base = case_key
        .clone()
        .or_else(|| automation_id_from_test(&t))
        .unwrap_or_else(|| external_id.clone());
    let identity_key = Some(build_identity_key(&identity_base, &params));

    let mut labels = t.labels.clone().unwrap_or_else(|| json!({}));
    if let Some(obj) = labels.as_object_mut() {
        if !suite_list.is_empty() {
            obj.entry("suite".to_string())
                .or_insert_with(|| json!(suite_list));
        }
        if !t.tags.is_empty() {
            obj.entry("tags".to_string())
                .or_insert_with(|| json!(t.tags));
        }
        if let Some(fp) = &t.file_path {
            obj.entry("filePath".to_string())
                .or_insert_with(|| json!(fp));
        }
    }

    let flaky_marker = t.flaky.unwrap_or(false);

    BulkResultItem {
        status,
        message,
        case_id: None,
        case_key,
        automation_id: automation_id_from_test(&t),
        external_id: Some(external_id),
        title: Some(t.name.clone()),
        duration_ms: dur_ms,
        executed_at: finished_at.or(started_at).or_else(|| Some(Utc::now())),
        raw: Some(json!({
            "reporter": "ctrf",
            "suite": suite_list,
            "filePath": t.file_path,
            "tags": t.tags,
            "flaky": flaky_marker,
            "retries": t.retries,
            "rawStatus": t.raw_status,
            "attachment_refs": attachment_refs,
            "extra": t.extra,
        })),
        attempts,
        attachments,
        flaky_marker,
        parameters: serde_json::to_value(&params).unwrap_or_else(|_| json!([])),
        labels,
        identity_key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mixed_statuses_retries_and_flaky() {
        let raw = r#"{
          "results": {
            "tool": { "name": "playwright-ctrf" },
            "summary": {
              "tests": 4, "passed": 2, "failed": 1, "skipped": 1,
              "pending": 0, "other": 0, "start": 1, "stop": 2
            },
            "tests": [
              {
                "name": "login ok",
                "status": "passed",
                "duration": 10,
                "suite": ["auth"],
                "filePath": "login.spec.ts"
              },
              {
                "name": "flaky checkout DEMO-9",
                "status": "passed",
                "duration": 50,
                "flaky": true,
                "retries": 1,
                "retryAttempts": [
                  { "attempt": 1, "status": "failed", "duration": 40, "message": "assert" }
                ],
                "steps": [{ "name": "click buy", "status": "passed", "duration": 5 }],
                "tags": ["smoke"]
              },
              {
                "name": "setup boom",
                "status": "failed",
                "rawStatus": "error",
                "duration": 5,
                "message": "fixture failed"
              },
              {
                "name": "not yet",
                "status": "pending",
                "duration": 0
              }
            ]
          }
        }"#;
        let doc = parse_ctrf(raw).expect("parse");
        assert_eq!(doc.run_name.as_deref(), Some("playwright-ctrf"));
        assert_eq!(doc.results.len(), 4);
        assert_eq!(doc.results[0].status, PASSED);
        assert_eq!(doc.results[1].status, PASSED);
        assert!(doc.results[1].flaky_marker);
        assert_eq!(doc.results[1].attempts.len(), 2);
        assert_eq!(doc.results[1].attempts[0].status, FAILED);
        assert_eq!(doc.results[1].attempts[1].status, PASSED);
        assert_eq!(doc.results[1].attempts[1].steps.len(), 1);
        assert_eq!(doc.results[1].case_key.as_deref(), Some("DEMO-9"));
        assert_eq!(doc.results[2].status, BROKEN);
        assert_eq!(doc.results[3].status, SKIPPED);
    }

    #[test]
    fn rejects_missing_results_and_bad_json() {
        assert!(parse_ctrf("{").is_err());
        assert!(parse_ctrf("[]").unwrap_err().contains("object"));
        assert!(parse_ctrf(r#"{"tests":[]}"#)
            .unwrap_err()
            .contains("results"));
        assert!(parse_ctrf(r#"{"results":{"tests":[]}}"#)
            .unwrap_err()
            .contains("empty"));
        let oversized = format!("{{\"x\":{}}}", "a".repeat(MAX_CTRF_JSON_BYTES));
        assert!(parse_ctrf(&oversized).unwrap_err().contains("exceeds"));
    }

    #[test]
    fn parameters_affect_identity_key() {
        let raw = r#"{
          "results": {
            "tests": [{
              "name": "param case",
              "status": "passed",
              "duration": 1,
              "extra": { "case_key": "KC-1" },
              "parameters": { "browser": "chrome" }
            }, {
              "name": "param case",
              "status": "passed",
              "duration": 1,
              "extra": { "case_key": "KC-1" },
              "parameters": { "browser": "firefox" }
            }]
          }
        }"#;
        let doc = parse_ctrf(raw).expect("parse");
        assert_ne!(
            doc.results[0].identity_key, doc.results[1].identity_key,
            "parameter variants stay distinct"
        );
    }
}
