//! pytest JSON / pytest-json-report style parser.

use chrono::Utc;
use serde::Deserialize;
use serde_json::json;

use crate::models::{
    normalize_attempt_status, BulkResultItem, CreateResultAttempt, CreateResultAttemptStep, BROKEN,
    FAILED,
};

use super::case_key::extract_case_key;

#[derive(Debug, Deserialize)]
struct PytestReport {
    #[serde(default)]
    tests: Vec<PytestTest>,
    #[serde(default)]
    #[allow(dead_code)]
    created: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct PytestTest {
    #[serde(default)]
    nodeid: String,
    #[serde(default)]
    outcome: String,
    #[serde(default)]
    setup: Option<PytestCall>,
    #[serde(default)]
    call: Option<PytestCall>,
    #[serde(default)]
    teardown: Option<PytestCall>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(default)]
    metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct PytestCall {
    #[serde(default)]
    outcome: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    longrepr: Option<serde_json::Value>,
}

/// Parse pytest-json-report (or similar) into bulk result items.
pub fn parse_pytest_json(content: &str) -> Result<Vec<BulkResultItem>, String> {
    let report: PytestReport =
        serde_json::from_str(content).map_err(|e| format!("invalid pytest JSON: {e}"))?;
    if report.tests.is_empty() {
        // Also accept a bare array of tests.
        if let Ok(tests) = serde_json::from_str::<Vec<PytestTest>>(content) {
            return Ok(tests.into_iter().map(to_item).collect());
        }
        return Err("pytest JSON contained no tests".into());
    }
    Ok(report.tests.into_iter().map(to_item).collect())
}

fn longrepr_text(call: &Option<PytestCall>) -> String {
    call.as_ref()
        .and_then(|c| c.longrepr.as_ref())
        .map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default()
}

fn call_duration_ms(call: &Option<PytestCall>) -> Option<i32> {
    call.as_ref()
        .and_then(|c| c.duration)
        .map(|d| (d * 1000.0).round() as i32)
}

fn call_step(name: &str, kind: &str, call: &Option<PytestCall>) -> Option<CreateResultAttemptStep> {
    let c = call.as_ref()?;
    let outcome = c.outcome.as_deref().unwrap_or("passed");
    let status = match outcome.to_ascii_lowercase().as_str() {
        "failed" if kind == "setup" || kind == "teardown" => BROKEN.to_string(),
        "error" => BROKEN.to_string(),
        other => normalize_attempt_status(other),
    };
    Some(CreateResultAttemptStep {
        name: name.into(),
        status,
        duration_ms: call_duration_ms(call),
        message: longrepr_text(call),
        trace: String::new(),
        kind: kind.into(),
        parameters: json!({}),
        steps: vec![],
    })
}

/// Extract `[param]` suffixes from a pytest nodeid as identity parameters.
fn parameters_from_nodeid(nodeid: &str) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let mut rest = nodeid;
    while let Some(start) = rest.rfind('[') {
        let Some(end) = rest[start..].find(']') else {
            break;
        };
        let value = &rest[start + 1..start + end];
        if !value.is_empty() {
            out.push(json!({ "name": "param", "value": value, "excluded": false }));
        }
        rest = &rest[..start];
    }
    out.reverse();
    out
}

fn to_item(t: PytestTest) -> BulkResultItem {
    // #317: setup/teardown errors → Broken; call assertion failures → Failed.
    let setup_failed = t
        .setup
        .as_ref()
        .and_then(|c| c.outcome.as_deref())
        .is_some_and(|o| matches!(o.to_ascii_lowercase().as_str(), "failed" | "error"));
    let teardown_failed = t
        .teardown
        .as_ref()
        .and_then(|c| c.outcome.as_deref())
        .is_some_and(|o| matches!(o.to_ascii_lowercase().as_str(), "failed" | "error"));
    let call_failed = t
        .call
        .as_ref()
        .and_then(|c| c.outcome.as_deref())
        .is_some_and(|o| matches!(o.to_ascii_lowercase().as_str(), "failed" | "error"));
    let status = if setup_failed || teardown_failed {
        BROKEN.to_string()
    } else if call_failed {
        // Distinguish assertion (failed) vs other exception when outcome is "failed"
        // with longrepr that looks like a non-assertion error → still Failed for call.
        let outcome = t
            .call
            .as_ref()
            .and_then(|c| c.outcome.as_deref())
            .unwrap_or(&t.outcome);
        if outcome.eq_ignore_ascii_case("error") {
            BROKEN.to_string()
        } else {
            FAILED.to_string()
        }
    } else {
        crate::models::normalize_result_status(&t.outcome)
    };
    let message = {
        let call_msg = longrepr_text(&t.call);
        if !call_msg.is_empty() {
            call_msg
        } else if setup_failed {
            longrepr_text(&t.setup)
        } else if teardown_failed {
            longrepr_text(&t.teardown)
        } else {
            String::new()
        }
    };
    let duration_ms = call_duration_ms(&t.call);
    let mut key = extract_case_key(&t.nodeid);
    if key.is_none() {
        for kw in &t.keywords {
            if let Some(k) = extract_case_key(kw) {
                key = Some(k);
                break;
            }
        }
    }
    if key.is_none() {
        if let Some(meta) = &t.metadata {
            if let Some(k) = meta.get("case_key").and_then(|v| v.as_str()) {
                key = Some(k.to_ascii_uppercase());
            } else if let Some(k) = meta.get("vulyk_key").and_then(|v| v.as_str()) {
                key = Some(k.to_ascii_uppercase());
            }
        }
    }
    let automation_id = t.metadata.as_ref().and_then(|meta| {
        meta.get("automation_id")
            .or_else(|| meta.get("vulyk_automation_id"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    });
    let parameters = parameters_from_nodeid(&t.nodeid);
    let mut steps = Vec::new();
    if let Some(s) = call_step("setup", "setup", &t.setup) {
        steps.push(s);
    }
    if let Some(s) = call_step("call", "step", &t.call) {
        steps.push(s);
    }
    if let Some(s) = call_step("teardown", "teardown", &t.teardown) {
        steps.push(s);
    }
    let attempts = if steps.is_empty() {
        vec![]
    } else {
        vec![CreateResultAttempt {
            attempt_index: 0,
            status: status.clone(),
            started_at: None,
            finished_at: None,
            duration_ms,
            message: message.clone(),
            trace: String::new(),
            host: None,
            thread: None,
            steps,
        }]
    };
    BulkResultItem {
        status,
        message,
        case_id: None,
        case_key: key,
        automation_id,
        external_id: Some(t.nodeid.clone()),
        title: Some(t.nodeid.clone()),
        duration_ms,
        executed_at: Some(Utc::now()),
        raw: Some(json!({
            "reporter": "pytest",
            "keywords": t.keywords,
            "parameters": parameters,
        })),
        attempts,
        attachments: vec![],
        flaky_marker: false,
        parameters: json!(parameters),
        labels: json!({}),
        identity_key: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{FAILED, PASSED};

    #[test]
    fn parses_pytest_json_report() {
        let json = r#"{
          "created": 1.0,
          "tests": [
            {
              "nodeid": "tests/test_api.py::test_health[KC-001]",
              "outcome": "passed",
              "call": {"duration": 0.02, "outcome": "passed"},
              "keywords": ["KC-001"]
            },
            {
              "nodeid": "tests/test_api.py::test_login",
              "outcome": "failed",
              "call": {"duration": 0.1, "outcome": "failed", "longrepr": "assert False"},
              "metadata": {"case_key": "KC-002"}
            }
          ]
        }"#;
        let items = parse_pytest_json(json).expect("parse");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].status, PASSED);
        assert_eq!(items[0].case_key.as_deref(), Some("KC-001"));
        assert_eq!(items[0].attempts.len(), 1);
        assert_eq!(items[1].status, FAILED);
        assert_eq!(items[1].case_key.as_deref(), Some("KC-002"));
    }

    #[test]
    fn setup_error_maps_to_broken_with_fixture_step() {
        let json = r#"{
          "tests": [{
            "nodeid": "tests/test_api.py::test_db[chrome]",
            "outcome": "error",
            "setup": {"outcome": "failed", "duration": 0.01, "longrepr": "fixture boom"},
            "keywords": []
          }]
        }"#;
        let items = parse_pytest_json(json).expect("parse");
        assert_eq!(items[0].status, crate::models::BROKEN);
        assert_eq!(items[0].attempts[0].steps[0].kind, "setup");
        let params = items[0].raw.as_ref().unwrap()["parameters"]
            .as_array()
            .unwrap();
        assert_eq!(params[0]["value"], "chrome");
    }
}
