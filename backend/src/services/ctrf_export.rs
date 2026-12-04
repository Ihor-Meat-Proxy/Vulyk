//! Export one run as CTRF JSON (#326).

use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{ResultAttemptDetail, BROKEN, FAILED, PASSED, SKIPPED, UNKNOWN};
use crate::services::result_attempts::list_attempt_details_for_result;

/// Build a CTRF document for one project run (requires the run to exist).
pub async fn export_run_ctrf(pool: &PgPool, project_id: Uuid, run_id: Uuid) -> AppResult<Value> {
    let run = sqlx::query(
        r#"SELECT r.id, r.name, r.started_at, r.finished_at, r.environment, r.meta, r.source
           FROM test_runs r
           WHERE r.id = $1 AND r.project_id = $2"#,
    )
    .bind(run_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("run not found".into()))?;

    let rows = sqlx::query(
        r#"SELECT tr.id, tr.status, tr.message, tr.duration_ms, tr.executed_at,
                  tr.flaky_marker, tr.parameters, tr.labels, tr.identity_key, tr.raw,
                  tr.external_id, tr.case_id,
                  tc.key AS case_key, tc.title AS case_title
           FROM test_results tr
           LEFT JOIN test_cases tc ON tc.id = tr.case_id
           WHERE tr.run_id = $1
           ORDER BY tr.executed_at ASC NULLS LAST, tr.id ASC"#,
    )
    .bind(run_id)
    .fetch_all(pool)
    .await?;

    let mut tests = Vec::with_capacity(rows.len());
    let mut passed = 0i64;
    let mut failed = 0i64;
    let mut skipped = 0i64;
    let mut other = 0i64;

    for row in &rows {
        let result_id: Uuid = row.try_get("id")?;
        let status: String = row.try_get("status")?;
        let message: String = row.try_get("message")?;
        let duration_ms: Option<i32> = row.try_get("duration_ms")?;
        let executed_at: Option<DateTime<Utc>> = row.try_get("executed_at")?;
        let flaky_marker: bool = row.try_get("flaky_marker")?;
        let parameters: Value = row.try_get("parameters")?;
        let labels: Value = row.try_get("labels")?;
        let identity_key: String = row.try_get("identity_key")?;
        let raw: Value = row.try_get("raw")?;
        let external_id: Option<String> = row.try_get("external_id")?;
        let case_key: Option<String> = row.try_get("case_key")?;
        let case_title: Option<String> = row.try_get("case_title")?;

        let attempts = list_attempt_details_for_result(pool, result_id).await?;
        let test = build_test(
            &status,
            &message,
            duration_ms,
            executed_at,
            flaky_marker,
            &parameters,
            &labels,
            &identity_key,
            &raw,
            external_id.as_deref(),
            case_key.as_deref(),
            case_title.as_deref(),
            &attempts,
        );
        match test["status"].as_str().unwrap_or("other") {
            "passed" => passed += 1,
            "failed" => failed += 1,
            "skipped" | "pending" => skipped += 1,
            _ => other += 1,
        }
        tests.push(test);
    }

    let start_ms = run
        .try_get::<Option<DateTime<Utc>>, _>("started_at")?
        .map(|t| t.timestamp_millis());
    let stop_ms = run
        .try_get::<Option<DateTime<Utc>>, _>("finished_at")?
        .map(|t| t.timestamp_millis());
    let env: Value = run.try_get("environment").unwrap_or_else(|_| json!({}));
    let run_name: String = run.try_get("name").unwrap_or_default();
    let source: String = run.try_get("source").unwrap_or_default();

    // Optional flaky summary in extra (CTRF allows extras on the envelope).
    let flaky = crate::services::reports::flaky_cases(pool, project_id, 20, 50).await?;
    let flaky_extra: Vec<Value> = flaky
        .cases
        .into_iter()
        .map(|c| {
            json!({
                "case_key": c.case_key,
                "title": c.title,
                "identity_key": c.identity_key,
                "flake_score": c.flake_score,
                "reasons": c.reasons,
            })
        })
        .collect();

    Ok(json!({
        "results": {
            "tool": { "name": "vulyk", "version": env!("CARGO_PKG_VERSION") },
            "summary": {
                "tests": tests.len() as i64,
                "passed": passed,
                "failed": failed,
                "skipped": skipped,
                "pending": 0,
                "other": other,
                "start": start_ms.unwrap_or(0),
                "stop": stop_ms.unwrap_or(start_ms.unwrap_or(0)),
            },
            "tests": tests,
            "environment": env,
            "extra": {
                "vulyk": {
                    "run_id": run_id,
                    "project_id": project_id,
                    "run_name": run_name,
                    "source": source,
                    "flaky_summary": flaky_extra,
                }
            }
        }
    }))
}

#[allow(clippy::too_many_arguments)] // flat row → CTRF object; a struct would just rename locals
fn build_test(
    status: &str,
    message: &str,
    duration_ms: Option<i32>,
    executed_at: Option<DateTime<Utc>>,
    flaky_marker: bool,
    parameters: &Value,
    labels: &Value,
    identity_key: &str,
    raw: &Value,
    external_id: Option<&str>,
    case_key: Option<&str>,
    case_title: Option<&str>,
    attempts: &[ResultAttemptDetail],
) -> Value {
    let (ctrf_status, raw_status) = export_status(status);
    let name = case_title
        .filter(|s| !s.is_empty())
        .or(external_id)
        .unwrap_or(identity_key)
        .to_string();

    let mut retry_attempts = Vec::new();
    let mut steps_json = Vec::new();
    let mut final_duration = duration_ms.map(|d| d as i64);
    let mut final_message = message.to_string();
    let mut final_trace = String::new();
    let mut thread_id: Option<String> = None;
    let mut stop_ms = executed_at.map(|t| t.timestamp_millis());
    let mut start_ms: Option<i64> = None;

    if !attempts.is_empty() {
        let last = attempts.len() - 1;
        for (i, detail) in attempts.iter().enumerate() {
            let a = &detail.attempt;
            if i < last {
                retry_attempts.push(json!({
                    "attempt": i + 1,
                    "status": export_status(&a.status).0,
                    "duration": a.duration_ms.map(|d| d as f64),
                    "message": if a.message.is_empty() { Value::Null } else { json!(a.message) },
                    "trace": if a.trace.is_empty() { Value::Null } else { json!(a.trace) },
                    "start": a.started_at.map(|t| t.timestamp_millis()),
                    "stop": a.finished_at.map(|t| t.timestamp_millis()),
                }));
            } else {
                final_duration = a.duration_ms.map(|d| d as i64).or(final_duration);
                if !a.message.is_empty() {
                    final_message = a.message.clone();
                }
                final_trace = a.trace.clone();
                thread_id = a.thread.clone();
                start_ms = a.started_at.map(|t| t.timestamp_millis()).or(start_ms);
                stop_ms = a.finished_at.map(|t| t.timestamp_millis()).or(stop_ms);
                steps_json = detail
                    .steps
                    .iter()
                    .map(|s| {
                        json!({
                            "name": s.name,
                            "status": export_status(&s.status).0,
                            "duration": s.duration_ms.map(|d| d as f64),
                            "message": if s.message.is_empty() { Value::Null } else { json!(s.message) },
                        })
                    })
                    .collect();
            }
        }
    }

    let suite = labels
        .get("suite")
        .cloned()
        .or_else(|| raw.get("suite").cloned())
        .unwrap_or(Value::Null);
    let file_path = labels
        .get("filePath")
        .or_else(|| raw.get("filePath"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let tags = labels.get("tags").cloned().unwrap_or_else(|| json!([]));

    let mut extra = json!({
        "vulykStatus": status,
        "identity_key": identity_key,
    });
    if let Some(ck) = case_key.filter(|s| !s.is_empty()) {
        extra
            .as_object_mut()
            .unwrap()
            .insert("case_key".into(), json!(ck));
    }
    if let Some(obj) = raw.get("extra").cloned() {
        if let Some(map) = extra.as_object_mut() {
            map.insert("sourceExtra".into(), obj);
        }
    }

    let params_obj = parameters_to_object(parameters);

    let mut test = json!({
        "name": name,
        "status": ctrf_status,
        "duration": final_duration.map(|d| d as f64).unwrap_or(0.0),
        "message": if final_message.is_empty() { Value::Null } else { json!(final_message) },
        "flaky": flaky_marker,
        "extra": extra,
    });
    let obj = test.as_object_mut().unwrap();
    if let Some(raw_s) = raw_status {
        obj.insert("rawStatus".into(), json!(raw_s));
    }
    if !final_trace.is_empty() {
        obj.insert("trace".into(), json!(final_trace));
    }
    if let Some(s) = start_ms {
        obj.insert("start".into(), json!(s));
    }
    if let Some(s) = stop_ms {
        obj.insert("stop".into(), json!(s));
    }
    if !suite.is_null() {
        obj.insert("suite".into(), suite);
    }
    if let Some(fp) = file_path {
        obj.insert("filePath".into(), json!(fp));
    }
    if tags.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        obj.insert("tags".into(), tags);
    }
    if !params_obj.is_empty() {
        obj.insert("parameters".into(), Value::Object(params_obj));
    }
    if !labels.is_null() && *labels != json!({}) {
        obj.insert("labels".into(), labels.clone());
    }
    if let Some(tid) = thread_id {
        obj.insert("threadId".into(), json!(tid));
    }
    if let Some(ck) = case_key.filter(|s| !s.is_empty()) {
        obj.insert("testId".into(), json!(ck));
    }
    if !retry_attempts.is_empty() {
        obj.insert("retries".into(), json!(retry_attempts.len() as i64));
        obj.insert("retryAttempts".into(), Value::Array(retry_attempts));
    }
    if !steps_json.is_empty() {
        obj.insert("steps".into(), Value::Array(steps_json));
    }

    // Attachment path refs from raw (binary content not re-exported).
    if let Some(refs) = raw.get("attachment_refs").cloned() {
        if refs.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
            obj.insert("attachments".into(), refs);
        }
    }

    test
}

fn export_status(status: &str) -> (&'static str, Option<&'static str>) {
    match status.trim().to_ascii_lowercase().as_str() {
        s if s.eq_ignore_ascii_case(PASSED) || s == "pass" => ("passed", None),
        s if s.eq_ignore_ascii_case(FAILED) || s == "fail" || s == "failure" => ("failed", None),
        s if s.eq_ignore_ascii_case(SKIPPED) || s == "skip" || s == "pending" => ("skipped", None),
        s if s.eq_ignore_ascii_case(BROKEN) || s == "error" || s == "errored" => {
            ("failed", Some("broken"))
        }
        s if s.eq_ignore_ascii_case(UNKNOWN) || s == "other" => ("other", None),
        _ => ("other", None),
    }
}

fn parameters_to_object(parameters: &Value) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    match parameters {
        Value::Array(arr) => {
            for p in arr {
                let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
                if name.is_empty() {
                    continue;
                }
                let value = p.get("value").cloned().unwrap_or(Value::Null);
                out.insert(name.to_string(), value);
            }
        }
        Value::Object(map) => {
            for (k, v) in map {
                out.insert(k.clone(), v.clone());
            }
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_exports_as_failed_with_raw_status() {
        assert_eq!(export_status("Broken"), ("failed", Some("broken")));
        assert_eq!(export_status("Passed"), ("passed", None));
        assert_eq!(export_status("Skipped"), ("skipped", None));
    }
}
