//! In-run result attempts, step trees, and report identity helpers (#316).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use utoipa::ToSchema;
use uuid::Uuid;

/// Attachment kind for typed report media (#316).
pub const ATTACHMENT_KINDS: &[&str] = &["screenshot", "video", "trace", "log", "other"];

/// Report-oriented attempt statuses (PascalCase, consistent with result vocab).
/// Sort order for display: Failed, Broken, Passed, Skipped, Unknown.
pub const ATTEMPT_STATUSES: &[&str] = &["Passed", "Failed", "Broken", "Skipped", "Unknown"];

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct ResultAttempt {
    pub id: Uuid,
    pub result_id: Uuid,
    pub attempt_index: i32,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i32>,
    pub message: String,
    pub trace: String,
    pub host: Option<String>,
    pub thread: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct ResultAttemptStep {
    pub id: Uuid,
    pub attempt_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub position: i32,
    pub name: String,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i32>,
    pub message: String,
    pub trace: String,
    #[schema(value_type = Object)]
    pub parameters: Value,
    /// `step` | `setup` | `teardown`
    pub kind: String,
    pub created_at: DateTime<Utc>,
}

/// One parameter of a result identity (name/value; excluded params skip the key).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResultParameter {
    pub name: String,
    pub value: String,
    #[serde(default)]
    pub excluded: bool,
}

/// Nested step / fixture node for ingest (#317).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateResultAttemptStep {
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub duration_ms: Option<i32>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub trace: String,
    /// `step` | `setup` | `teardown`
    #[serde(default = "default_step_kind")]
    pub kind: String,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub parameters: Value,
    /// Nested child steps (schema flattened to avoid recursive OpenAPI).
    #[serde(default)]
    #[schema(value_type = Vec<Object>)]
    pub steps: Vec<CreateResultAttemptStep>,
}

fn default_step_kind() -> String {
    "step".into()
}

/// Input for inserting an attempt (ingest / tests).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateResultAttempt {
    pub attempt_index: i32,
    pub status: String,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub duration_ms: Option<i32>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub trace: String,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub thread: Option<String>,
    /// Nested steps / fixtures for this attempt (#317).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<CreateResultAttemptStep>,
}

/// Public expand payload: attempts ordered by index, with nested steps.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResultAttemptDetail {
    pub attempt: ResultAttempt,
    pub steps: Vec<ResultAttemptStep>,
}

/// Build the stable result identity key.
///
/// `case_identity` is case key / automation_id / external_key / full name.
/// Parameters are sorted by name then value; `excluded` parameters are omitted.
/// A parameter whose value changes every run (for example a timestamp) breaks
/// history continuity — document that for operators.
pub fn build_identity_key(case_identity: &str, parameters: &[ResultParameter]) -> String {
    let base = case_identity.trim();
    let mut parts: Vec<String> = parameters
        .iter()
        .filter(|p| !p.excluded)
        .map(|p| format!("{}:{}", p.name.trim(), p.value.trim()))
        .collect();
    parts.sort();
    if parts.is_empty() {
        return base.to_string();
    }
    let joined = parts.join("|");
    let mut hasher = Sha256::new();
    hasher.update(joined.as_bytes());
    let digest = hex::encode(hasher.finalize());
    format!("{base}#{digest}")
}

/// Normalize a free-form status for attempt storage.
///
/// Assertion/expectation failures → Failed; other errors → Broken when the
/// caller passes `broken` / `error` via attempt-specific paths. The general
/// [`crate::models::status::normalize_result_status`] still maps JUnit `error`
/// to Failed for backward compatibility of existing ingest until format parsers
/// opt into Broken (#317).
pub fn normalize_attempt_status(raw: &str) -> String {
    use crate::models::status::{BROKEN, UNKNOWN};
    match raw.trim().to_ascii_lowercase().as_str() {
        "pass" | "passed" | "success" | "successful" | "ok" => "Passed".into(),
        "fail" | "failed" | "failure" => "Failed".into(),
        // Attempt-level: error → Broken (unlike general normalize_result_status).
        "broken" | "error" | "errored" => BROKEN.into(),
        "skip" | "skipped" | "ignored" | "pending" => "Skipped".into(),
        "unknown" | "other" | "" => UNKNOWN.into(),
        other => {
            for s in ATTEMPT_STATUSES {
                if s.eq_ignore_ascii_case(other) {
                    return (*s).into();
                }
            }
            // Fall back to general result normalizer for Ready/Running/etc.
            crate::models::status::normalize_result_status(raw)
        }
    }
}

pub fn is_valid_attachment_kind(kind: &str) -> bool {
    ATTACHMENT_KINDS
        .iter()
        .any(|k| k.eq_ignore_ascii_case(kind))
}

pub fn normalize_attachment_kind(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    for k in ATTACHMENT_KINDS {
        if *k == lower {
            return (*k).into();
        }
    }
    // Infer from MIME / filename hints when callers omit kind.
    "other".into()
}

pub fn infer_attachment_kind(filename: &str, content_type: &str) -> String {
    let name = filename.to_ascii_lowercase();
    let ct = content_type.to_ascii_lowercase();
    if ct.starts_with("image/")
        || name.ends_with(".png")
        || name.ends_with(".jpg")
        || name.ends_with(".jpeg")
        || name.ends_with(".webp")
        || name.ends_with(".gif")
    {
        return "screenshot".into();
    }
    if ct.starts_with("video/")
        || name.ends_with(".webm")
        || name.ends_with(".mp4")
        || name.ends_with(".mov")
    {
        return "video".into();
    }
    if name.contains("trace") || name.ends_with(".zip") && name.contains("trace") {
        return "trace".into();
    }
    if ct.starts_with("text/")
        || name.ends_with(".log")
        || name.ends_with(".txt")
        || ct == "application/json"
    {
        return "log".into();
    }
    "other".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_key_stable_and_excludes_flagged_params() {
        let params = vec![
            ResultParameter {
                name: "b".into(),
                value: "2".into(),
                excluded: false,
            },
            ResultParameter {
                name: "a".into(),
                value: "1".into(),
                excluded: false,
            },
            ResultParameter {
                name: "ts".into(),
                value: "now".into(),
                excluded: true,
            },
        ];
        let k1 = build_identity_key("CASE-1", &params);
        let k2 = build_identity_key(
            "CASE-1",
            &[
                ResultParameter {
                    name: "a".into(),
                    value: "1".into(),
                    excluded: false,
                },
                ResultParameter {
                    name: "b".into(),
                    value: "2".into(),
                    excluded: false,
                },
            ],
        );
        assert_eq!(k1, k2);
        assert!(k1.starts_with("CASE-1#"));
        assert_ne!(build_identity_key("CASE-1", &[]), k1);
    }

    #[test]
    fn attempt_status_maps_broken_vs_failed() {
        use crate::models::status::{BROKEN, UNKNOWN};
        assert_eq!(normalize_attempt_status("failed"), "Failed");
        assert_eq!(normalize_attempt_status("error"), BROKEN);
        assert_eq!(normalize_attempt_status("broken"), BROKEN);
        assert_eq!(normalize_attempt_status("pending"), "Skipped");
        assert_eq!(normalize_attempt_status("other"), UNKNOWN);
    }

    #[test]
    fn attachment_kind_inference() {
        assert_eq!(infer_attachment_kind("shot.png", "image/png"), "screenshot");
        assert_eq!(infer_attachment_kind("run.webm", "video/webm"), "video");
        assert_eq!(
            infer_attachment_kind("trace.zip", "application/zip"),
            "trace"
        );
        assert_eq!(infer_attachment_kind("out.log", "text/plain"), "log");
        assert_eq!(
            infer_attachment_kind("bin.dat", "application/octet-stream"),
            "other"
        );
    }
}
