//! Cucumber JSON (`cucumber-js` / JVM / Behave-style) report parser (#243).

use chrono::Utc;
use serde::Deserialize;
use serde_json::json;

use crate::limits::MAX_UPLOAD_BYTES;
use crate::models::BulkResultItem;

use super::case_key::extract_case_key;

/// Soft ceiling for Cucumber report bodies (shared with import uploads).
const MAX_CUCUMBER_JSON_BYTES: usize = MAX_UPLOAD_BYTES;
const MAX_FEATURES: usize = 10_000;
const MAX_ELEMENTS_PER_FEATURE: usize = 50_000;
const MAX_STEPS_PER_ELEMENT: usize = 10_000;
const MAX_TAGS: usize = 5_000;

/// Lenient feature document (real Cucumber reporters emit extra keys).
#[derive(Debug, Deserialize)]
struct Feature {
    #[serde(default)]
    name: String,
    #[serde(default)]
    uri: String,
    #[serde(default)]
    elements: Vec<Element>,
    #[serde(default)]
    tags: Vec<Tag>,
}

#[derive(Debug, Deserialize)]
struct Element {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    #[serde(rename = "type")]
    element_type: String,
    #[serde(default)]
    keyword: String,
    #[serde(default)]
    steps: Vec<Step>,
    #[serde(default)]
    tags: Vec<Tag>,
}

#[derive(Debug, Deserialize)]
struct Tag {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct Step {
    #[serde(default)]
    keyword: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    result: Option<StepResult>,
}

#[derive(Debug, Deserialize)]
struct StepResult {
    #[serde(default)]
    status: String,
    #[serde(default)]
    error_message: Option<String>,
    #[serde(default)]
    duration: Option<u64>,
}

/// Parse a Cucumber JSON array (or single feature object) into bulk result items.
/// Background elements are skipped; scenarios (and outline examples as elements) become results.
pub fn parse_cucumber_json(content: &str) -> Result<Vec<BulkResultItem>, String> {
    // GOOD: validate input size before deserialization (CodeQL rust/unsafe-deserialization).
    if content.len() > MAX_CUCUMBER_JSON_BYTES {
        return Err(format!(
            "cucumber JSON exceeds {MAX_CUCUMBER_JSON_BYTES} bytes"
        ));
    }
    let trimmed = content.trim_start();
    let features: Vec<Feature> = if trimmed.starts_with('[') {
        serde_json::from_str(content).map_err(|e| format!("invalid cucumber JSON: {e}"))?
    } else if trimmed.starts_with('{') {
        let one: Feature =
            serde_json::from_str(content).map_err(|e| format!("invalid cucumber JSON: {e}"))?;
        vec![one]
    } else {
        return Err("cucumber JSON must be an array or object".into());
    };
    if features.len() > MAX_FEATURES {
        return Err(format!("too many features (max {MAX_FEATURES})"));
    }

    let mut out = Vec::new();
    for feature in features {
        if feature.elements.len() > MAX_ELEMENTS_PER_FEATURE {
            return Err(format!(
                "too many elements (max {MAX_ELEMENTS_PER_FEATURE})"
            ));
        }
        if feature.tags.len() > MAX_TAGS {
            return Err(format!("too many tags (max {MAX_TAGS})"));
        }
        let feature_meta = FeatureMeta {
            name: feature.name,
            uri: feature.uri,
            tags: feature.tags,
        };
        for element in feature.elements {
            if element.steps.len() > MAX_STEPS_PER_ELEMENT {
                return Err(format!("too many steps (max {MAX_STEPS_PER_ELEMENT})"));
            }
            if element.tags.len() > MAX_TAGS {
                return Err(format!("too many tags (max {MAX_TAGS})"));
            }
            let kind = element.element_type.to_ascii_lowercase();
            if kind == "background" {
                continue;
            }
            // Treat missing type / "scenario" / "scenario_outline" as scenarios.
            if !kind.is_empty() && kind != "scenario" && kind != "scenario_outline" {
                continue;
            }
            out.push(element_to_item(&feature_meta, element));
        }
    }
    if out.is_empty() {
        return Err("cucumber JSON contained no scenarios".into());
    }
    Ok(out)
}

struct FeatureMeta {
    name: String,
    uri: String,
    tags: Vec<Tag>,
}

fn element_to_item(feature: &FeatureMeta, element: Element) -> BulkResultItem {
    let tags: Vec<String> = feature
        .tags
        .iter()
        .chain(element.tags.iter())
        .map(|t| t.name.trim().to_string())
        .filter(|t| !t.is_empty())
        .take(MAX_TAGS)
        .collect();

    let mut case_key = None;
    for tag in &tags {
        let stripped = tag.trim_start_matches('@');
        if let Some(k) = extract_case_key(stripped) {
            case_key = Some(k);
            break;
        }
        if let Some(k) = extract_case_key(tag) {
            case_key = Some(k);
            break;
        }
    }
    if case_key.is_none() {
        case_key = extract_case_key(&element.name)
            .or_else(|| extract_case_key(&element.id))
            .or_else(|| extract_case_key(&element.description));
    }

    let mut worst = "passed";
    let mut messages = Vec::new();
    let mut duration_ns: u64 = 0;
    let mut step_summaries = Vec::new();
    for step in &element.steps {
        let status = step
            .result
            .as_ref()
            .map(|r| r.status.as_str())
            .unwrap_or("undefined");
        worst = worse_status(worst, status);
        if let Some(err) = step.result.as_ref().and_then(|r| r.error_message.as_ref()) {
            if !err.is_empty() {
                messages.push(err.clone());
            }
        }
        if let Some(d) = step.result.as_ref().and_then(|r| r.duration) {
            duration_ns = duration_ns.saturating_add(d);
        }
        step_summaries.push(json!({
            "keyword": step.keyword.trim(),
            "name": step.name,
            "status": status,
        }));
    }

    let status = crate::models::normalize_result_status(worst);
    let title = if feature.name.is_empty() {
        element.name.clone()
    } else {
        format!("{} — {}", feature.name, element.name)
    };
    let external_id = if element.id.is_empty() {
        format!("{}::{}", feature.uri, element.name)
    } else {
        element.id.clone()
    };
    let duration_ms = if duration_ns == 0 {
        None
    } else {
        // Cucumber JVM uses ns; cucumber-js often uses ns too. Cap to i32::MAX ms.
        Some(((duration_ns / 1_000_000) as i32).max(0))
    };

    BulkResultItem {
        status,
        message: messages.join("\n"),
        case_id: None,
        case_key,
        automation_id: tags
            .iter()
            .find(|t| t.starts_with("@automation:") || t.starts_with("@automation_id:"))
            .map(|t| {
                t.split_once(':')
                    .map(|(_, v)| v.trim().to_string())
                    .unwrap_or_default()
            })
            .filter(|s| !s.is_empty()),
        external_id: Some(external_id),
        title: Some(title),
        duration_ms,
        executed_at: Some(Utc::now()),
        raw: Some(json!({
            "reporter": "cucumber",
            "feature": feature.name,
            "uri": feature.uri,
            "keyword": element.keyword,
            "tags": tags,
            "steps": step_summaries,
        })),
        attempts: vec![],
        attachments: vec![],
        flaky_marker: false,
        parameters: json!([]),
        labels: json!({}),
        identity_key: None,
    }
}

fn worse_status<'a>(current: &'a str, next: &'a str) -> &'a str {
    let rank = |s: &str| match s.to_ascii_lowercase().as_str() {
        "failed" | "failure" => 5,
        "broken" | "error" => 4,
        "pending" | "ambiguous" | "undefined" => 3,
        "skipped" => 2,
        "passed" => 1,
        _ => 0,
    };
    if rank(next) >= rank(current) {
        next
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{FAILED, PASSED};

    #[test]
    fn parses_cucumber_js_style_report() {
        let json = r#"[
          {
            "name": "Auth",
            "uri": "features/auth.feature",
            "tags": [{"name": "@auth"}],
            "elements": [
              {
                "id": "auth;login",
                "name": "Successful login [VQA-10]",
                "type": "scenario",
                "keyword": "Scenario",
                "tags": [{"name": "@VQA-10"}, {"name": "@smoke"}],
                "steps": [
                  {
                    "keyword": "Given ",
                    "name": "I open login",
                    "result": {"status": "passed", "duration": 1000000}
                  },
                  {
                    "keyword": "When ",
                    "name": "I submit credentials",
                    "result": {"status": "passed", "duration": 2000000}
                  },
                  {
                    "keyword": "Then ",
                    "name": "I see home",
                    "result": {"status": "passed", "duration": 500000}
                  }
                ]
              },
              {
                "id": "auth;fail",
                "name": "Broken login",
                "type": "scenario",
                "tags": [{"name": "@VQA-11"}],
                "steps": [
                  {
                    "keyword": "Given ",
                    "name": "I open login",
                    "result": {"status": "passed", "duration": 1}
                  },
                  {
                    "keyword": "Then ",
                    "name": "boom",
                    "result": {
                      "status": "failed",
                      "error_message": "expected true",
                      "duration": 2
                    }
                  }
                ]
              },
              {
                "id": "auth;bg",
                "name": "Background",
                "type": "background",
                "steps": []
              }
            ]
          }
        ]"#;
        let items = parse_cucumber_json(json).expect("parse");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].status, PASSED);
        assert_eq!(items[0].case_key.as_deref(), Some("VQA-10"));
        assert_eq!(items[1].status, FAILED);
        assert_eq!(items[1].case_key.as_deref(), Some("VQA-11"));
        assert!(items[1].message.contains("expected true"));
        let steps = items[0].raw.as_ref().unwrap()["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 3);
    }

    #[test]
    fn rejects_oversized_payload() {
        let huge = format!("[{}]", "x".repeat(MAX_CUCUMBER_JSON_BYTES));
        let err = parse_cucumber_json(&huge).expect_err("size");
        assert!(err.contains("exceeds"));
    }
}
