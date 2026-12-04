//! Playwright JSON reporter parser (`playwright test --reporter=json`).

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;

use crate::models::{
    normalize_attempt_status, BulkResultItem, CreateResultAttempt, CreateResultAttemptStep, FAILED,
    PASSED,
};

use super::case_key::extract_case_key;

#[derive(Debug, Deserialize)]
struct PlaywrightReport {
    #[serde(default)]
    suites: Vec<PwSuite>,
}

#[derive(Debug, Deserialize)]
struct PwSuite {
    #[serde(default)]
    title: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    suites: Vec<PwSuite>,
    #[serde(default)]
    specs: Vec<PwSpec>,
}

#[derive(Debug, Deserialize)]
struct PwSpec {
    #[serde(default)]
    title: String,
    #[serde(default)]
    ok: bool,
    #[serde(default)]
    tests: Vec<PwTest>,
}

#[derive(Debug, Deserialize)]
struct PwTest {
    #[serde(default)]
    status: String,
    #[serde(default)]
    results: Vec<PwResult>,
    #[serde(default, rename = "projectName")]
    project_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PwResult {
    #[serde(default)]
    status: String,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    error: Option<PwError>,
    #[serde(default, rename = "startTime")]
    start_time: Option<String>,
    #[serde(default, rename = "workerIndex")]
    worker_index: Option<i32>,
    #[serde(default)]
    attachments: Vec<PwAttachment>,
    #[serde(default)]
    steps: Vec<PwStep>,
}

#[derive(Debug, Deserialize)]
struct PwError {
    #[serde(default)]
    message: String,
    #[serde(default)]
    stack: String,
}

#[derive(Debug, Deserialize)]
struct PwAttachment {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "contentType")]
    content_type: String,
    #[serde(default)]
    path: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PwStep {
    #[serde(default)]
    title: String,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    error: Option<PwError>,
    #[serde(default)]
    steps: Vec<PwStep>,
}

/// Parse Playwright JSON report into bulk result items.
pub fn parse_playwright_json(content: &str) -> Result<Vec<BulkResultItem>, String> {
    let report: PlaywrightReport =
        serde_json::from_str(content).map_err(|e| format!("invalid Playwright JSON: {e}"))?;
    let mut out = Vec::new();
    walk_suites(&report.suites, "", &mut out);
    if out.is_empty() {
        return Err("Playwright JSON contained no test results".into());
    }
    Ok(out)
}

fn walk_suites(suites: &[PwSuite], prefix: &str, out: &mut Vec<BulkResultItem>) {
    for suite in suites {
        let path = if prefix.is_empty() {
            if !suite.file.is_empty() {
                suite.file.clone()
            } else {
                suite.title.clone()
            }
        } else if suite.title.is_empty() {
            prefix.to_string()
        } else {
            format!("{prefix} › {}", suite.title)
        };
        for spec in &suite.specs {
            let title = if path.is_empty() {
                spec.title.clone()
            } else {
                format!("{path} › {}", spec.title)
            };
            let resolved = resolve_spec(spec);
            let key = extract_case_key(&title).or_else(|| extract_case_key(&spec.title));
            out.push(BulkResultItem {
                status: resolved.status,
                message: resolved.message,
                case_id: None,
                case_key: key,
                automation_id: None,
                external_id: Some(title.clone()),
                title: Some(title),
                duration_ms: resolved.duration_ms,
                executed_at: Some(Utc::now()),
                raw: Some(json!({
                    "reporter": "playwright",
                    "environment": resolved.env,
                    "ok": spec.ok,
                    "parent_suite": resolved.parent_suite,
                    "attachment_refs": resolved.attachment_refs,
                })),
                attempts: resolved.attempts,
                attachments: vec![],
                flaky_marker: false,
                parameters: json!([]),
                labels: json!({}),
                identity_key: None,
            });
        }
        walk_suites(&suite.suites, &path, out);
    }
}

struct ResolvedSpec {
    status: String,
    message: String,
    duration_ms: Option<i32>,
    env: String,
    parent_suite: Option<String>,
    attempts: Vec<CreateResultAttempt>,
    attachment_refs: Vec<serde_json::Value>,
}

fn resolve_spec(spec: &PwSpec) -> ResolvedSpec {
    let mut status = if spec.ok {
        PASSED.to_string()
    } else {
        FAILED.to_string()
    };
    let mut message = String::new();
    let mut duration_ms = None;
    let mut env = String::from("Playwright");
    let mut parent_suite = None;
    let mut attempts = Vec::new();
    let mut attachment_refs = Vec::new();

    if let Some(test) = spec.tests.first() {
        if let Some(ref project) = test.project_name {
            if !project.is_empty() {
                env = format!("Playwright/{project}");
                parent_suite = Some(project.clone());
            }
        }

        if test.results.is_empty() {
            if !test.status.is_empty() {
                status = crate::models::normalize_result_status(&test.status);
            }
        } else {
            for (idx, result) in test.results.iter().enumerate() {
                let raw = if !result.status.is_empty() {
                    result.status.as_str()
                } else {
                    test.status.as_str()
                };
                let attempt_status = if raw.is_empty() {
                    if spec.ok {
                        PASSED.to_string()
                    } else {
                        FAILED.to_string()
                    }
                } else {
                    // timedOut / interrupted → Broken; failed → Failed.
                    match raw.to_ascii_lowercase().as_str() {
                        "timedout" | "interrupted" => crate::models::BROKEN.to_string(),
                        other => normalize_attempt_status(other),
                    }
                };
                let mut attempt_message = String::new();
                let mut trace = String::new();
                if let Some(err) = &result.error {
                    attempt_message = err.message.clone();
                    trace = err.stack.clone();
                }
                let started_at = result.start_time.as_deref().and_then(parse_playwright_time);
                let dur = result.duration.map(|d| d.round() as i32);
                let finished_at = started_at
                    .and_then(|s| dur.map(|ms| s + chrono::Duration::milliseconds(ms as i64)));
                let thread = result.worker_index.map(|w| format!("worker-{w}"));

                for att in &result.attachments {
                    attachment_refs.push(json!({
                        "attempt_index": idx,
                        "name": att.name,
                        "contentType": att.content_type,
                        "path": att.path,
                    }));
                }

                attempts.push(CreateResultAttempt {
                    attempt_index: idx as i32,
                    status: attempt_status.clone(),
                    started_at,
                    finished_at,
                    duration_ms: dur,
                    message: attempt_message.clone(),
                    trace,
                    host: None,
                    thread,
                    steps: map_pw_steps(&result.steps),
                });

                // Final attempt wins for the result row.
                status = attempt_status;
                message = attempt_message;
                duration_ms = dur;
            }
        }
    }

    ResolvedSpec {
        status,
        message,
        duration_ms,
        env,
        parent_suite,
        attempts,
        attachment_refs,
    }
}

fn map_pw_steps(steps: &[PwStep]) -> Vec<CreateResultAttemptStep> {
    steps
        .iter()
        .map(|s| {
            let (status, message, trace) = match &s.error {
                Some(err) => (
                    crate::models::BROKEN.to_string(),
                    err.message.clone(),
                    err.stack.clone(),
                ),
                None => (PASSED.to_string(), String::new(), String::new()),
            };
            let kind = match s
                .category
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str()
            {
                "fixture" | "hook" | "setup" => "setup".into(),
                "teardown" => "teardown".into(),
                _ => "step".into(),
            };
            CreateResultAttemptStep {
                name: s.title.clone(),
                status,
                duration_ms: s.duration.map(|d| d.round() as i32),
                message,
                trace,
                kind,
                parameters: json!({}),
                steps: map_pw_steps(&s.steps),
            }
        })
        .collect()
}

fn parse_playwright_time(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_suites_and_keys() {
        let json = r#"{
          "suites": [{
            "title": "",
            "file": "landing.spec.ts",
            "suites": [],
            "specs": [{
              "title": "KC-001 landing loads",
              "ok": true,
              "tests": [{
                "status": "expected",
                "projectName": "chromium",
                "results": [{"status": "passed", "duration": 1234}]
              }]
            }, {
              "title": "broken checkout",
              "ok": false,
              "tests": [{
                "status": "unexpected",
                "results": [{
                  "status": "failed",
                  "duration": 500,
                  "error": {"message": "boom", "stack": "at test"}
                }]
              }]
            }]
          }]
        }"#;
        let items = parse_playwright_json(json).expect("parse");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].status, PASSED);
        assert_eq!(items[0].case_key.as_deref(), Some("KC-001"));
        assert_eq!(items[0].attempts.len(), 1);
        assert_eq!(items[1].status, FAILED);
        assert!(items[1].message.contains("boom"));
    }

    #[test]
    fn stores_all_results_as_attempts_final_is_last() {
        let json = r#"{
          "suites": [{
            "title": "",
            "file": "retry.spec.ts",
            "suites": [],
            "specs": [{
              "title": "flaky KC-042",
              "ok": true,
              "tests": [{
                "status": "flaky",
                "projectName": "chromium",
                "results": [
                  {
                    "status": "failed",
                    "duration": 100,
                    "workerIndex": 0,
                    "error": {"message": "assert", "stack": "stack-1"},
                    "attachments": [{"name": "shot.png", "contentType": "image/png", "path": "shot.png"}],
                    "steps": [{
                      "title": "click",
                      "duration": 10,
                      "error": {"message": "timeout", "stack": "at click"},
                      "steps": [{"title": "wait", "duration": 5}]
                    }]
                  },
                  {
                    "status": "passed",
                    "duration": 80,
                    "workerIndex": 0
                  }
                ]
              }]
            }]
          }]
        }"#;
        let items = parse_playwright_json(json).expect("parse");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].status, PASSED);
        assert_eq!(items[0].attempts.len(), 2);
        assert_eq!(items[0].attempts[0].status, FAILED);
        assert_eq!(items[0].attempts[0].attempt_index, 0);
        assert_eq!(items[0].attempts[0].thread.as_deref(), Some("worker-0"));
        assert_eq!(items[0].attempts[0].steps.len(), 1);
        assert_eq!(items[0].attempts[0].steps[0].name, "click");
        assert_eq!(items[0].attempts[0].steps[0].steps.len(), 1);
        assert_eq!(items[0].attempts[1].status, PASSED);
        assert_eq!(items[0].duration_ms, Some(80));
        let refs = items[0].raw.as_ref().unwrap()["attachment_refs"]
            .as_array()
            .unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0]["name"], "shot.png");
    }
}
