//! Project id/key resolution and shared helpers.

use std::path::Path;

use anyhow::{bail, Context, Result};
use serde_json::Value;

use crate::http::HttpClient;

/// Resolve a project UUID from `--project` (id or key), `--project-id`, or `--project-key`.
pub fn resolve_project_id(
    client: &HttpClient,
    project: Option<String>,
    project_id: Option<String>,
    project_key: Option<String>,
) -> Result<String> {
    if let Some(id) = project_id {
        return Ok(id);
    }
    if let Some(p) = project {
        if looks_like_uuid(&p) {
            return Ok(p);
        }
        return lookup_project_by_key(client, &p);
    }
    let Some(key) = project_key else {
        bail!("--project, --project-id, or --project-key is required");
    };
    lookup_project_by_key(client, &key)
}

fn lookup_project_by_key(client: &HttpClient, key: &str) -> Result<String> {
    let projects: Value = client.get_json("/api/v1/projects")?;
    let arr = projects
        .as_array()
        .context("projects response is not an array")?;
    let key_up = key.to_uppercase();
    arr.iter()
        .find(|p| {
            p.get("key")
                .and_then(|v| v.as_str())
                .map(|k| k.eq_ignore_ascii_case(&key_up))
                .unwrap_or(false)
        })
        .and_then(|p| p.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .with_context(|| format!("project key '{key}' not found"))
}

pub fn looks_like_uuid(s: &str) -> bool {
    let s = s.trim();
    if s.len() != 36 {
        return false;
    }
    let b = s.as_bytes();
    b[8] == b'-'
        && b[13] == b'-'
        && b[18] == b'-'
        && b[23] == b'-'
        && s.bytes()
            .enumerate()
            .all(|(i, c)| matches!(i, 8 | 13 | 18 | 23) || c.is_ascii_hexdigit())
}

pub fn resolve_format(format: &str, file: &Path, content: &str) -> Result<String> {
    let f = format.trim().to_lowercase();
    if f != "auto" {
        return Ok(f);
    }
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let trimmed = content.trim_start();
    if ext == "xml"
        || trimmed.starts_with("<?xml")
        || trimmed.starts_with("<testsuites")
        || trimmed.starts_with("<testsuite")
    {
        return Ok("junit".into());
    }
    if trimmed.contains("\"results\"")
        && trimmed.contains("\"tool\"")
        && trimmed.contains("\"tests\"")
    {
        return Ok("ctrf".into());
    }
    if trimmed.contains("\"elements\"")
        && (trimmed.contains("\"uri\"") || trimmed.contains("\"keyword\""))
    {
        return Ok("cucumber_json".into());
    }
    if ext == "json" || trimmed.starts_with('{') || trimmed.starts_with('[') {
        return Ok("vulyk_json".into());
    }
    bail!(
        "cannot detect format; pass --format junit|vulyk_json|playwright_json|pytest_json|cucumber_json|ctrf"
    );
}

pub fn wait_for_job(client: &HttpClient, job_id: &str) -> Result<Value> {
    use std::time::Duration;
    for _ in 0..60 {
        let job: Value = client.get_json(&format!("/api/v1/jobs/{job_id}"))?;
        let status = job.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if matches!(status, "completed" | "failed" | "cancelled") {
            return Ok(job);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    bail!("timed out waiting for job {job_id}");
}

pub fn parse_json_body(body: Option<&str>, body_file: Option<&Path>) -> Result<Option<Value>> {
    if let Some(path) = body_file {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        return Ok(Some(
            serde_json::from_str(&text)
                .with_context(|| format!("parse JSON in {}", path.display()))?,
        ));
    }
    if let Some(raw) = body {
        return Ok(Some(
            serde_json::from_str(raw).context("parse --body JSON")?,
        ));
    }
    Ok(None)
}

pub fn print_value(value: &Value, as_json: bool) -> Result<()> {
    if as_json {
        println!("{}", serde_json::to_string(value)?);
    } else {
        println!("{}", serde_json::to_string_pretty(value)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn uuid_heuristic() {
        assert!(looks_like_uuid("550e8400-e29b-41d4-a716-446655440000"));
        assert!(!looks_like_uuid("DEMO"));
        assert!(!looks_like_uuid("not-a-uuid"));
    }

    #[test]
    fn format_auto_junit() {
        let p = PathBuf::from("report.xml");
        assert_eq!(
            resolve_format("auto", &p, "<testsuite></testsuite>").unwrap(),
            "junit"
        );
    }

    #[test]
    fn format_auto_json() {
        let p = PathBuf::from("out.json");
        assert_eq!(
            resolve_format("auto", &p, r#"{"format":"vulyk/results@v1"}"#).unwrap(),
            "vulyk_json"
        );
    }

    #[test]
    fn format_explicit() {
        let p = PathBuf::from("x.bin");
        assert_eq!(
            resolve_format("playwright_json", &p, "nope").unwrap(),
            "playwright_json"
        );
    }

    #[test]
    fn format_auto_ctrf() {
        let p = PathBuf::from("ctrf-report.json");
        assert_eq!(
            resolve_format(
                "auto",
                &p,
                r#"{"results":{"tool":{"name":"x"},"tests":[]}}"#
            )
            .unwrap(),
            "ctrf"
        );
    }
}
