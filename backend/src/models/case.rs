use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{CustomFieldValue, Tag};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct TestCase {
    pub id: Uuid,
    pub project_id: Uuid,
    pub suite_id: Option<Uuid>,
    pub key: String,
    pub title: String,
    pub description: String,
    pub precondition: String,
    pub priority: String,
    pub status: String,
    pub version: i32,
    #[serde(default)]
    pub external_key: Option<String>,
    /// Stable automation / CI identifier (unique per project when set).
    #[serde(default)]
    pub automation_id: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Populated on list when fields have `show_in_list`; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[sqlx(skip)]
    pub custom_fields: Vec<CustomFieldValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct TestStep {
    pub id: Uuid,
    pub case_id: Uuid,
    pub position: i32,
    pub action: String,
    pub expected_result: String,
    pub data: String,
    /// Set when this step was expanded from a shared step library block (#235).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_step_id: Option<Uuid>,
    /// Call-to-test placeholder: another case in the same project (#236).
    /// Stored as one row at save time; expanded into the callee's steps when executed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub called_case_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TestCaseDetail {
    pub case: TestCase,
    pub steps: Vec<TestStep>,
    #[serde(default)]
    pub tags: Vec<Tag>,
    #[serde(default)]
    pub custom_fields: Vec<CustomFieldValue>,
    /// Present when the case was AI-generated (requirements / diff / chat) (#246/#256).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation: Option<crate::models::CaseGenerationSource>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct CreateStep {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub expected_result: String,
    #[serde(default)]
    pub data: String,
    /// Reference a shared step in the same project. The step is expanded into one
    /// case step per shared step line; `action` / `expected_result` / `data` are ignored.
    /// Consecutive entries with the same id expand once (safe to echo fetched steps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_step_id: Option<Uuid>,
    /// Call another case in the same project (#236). Stores one placeholder row;
    /// `action` / `expected_result` / `data` are ignored. Mutually exclusive with
    /// `shared_step_id`. Expansion (max depth 5, cycle detection) runs at execute time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub called_case_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCase {
    /// Ignored when present — keys are allocated automatically. Kept optional for API compat.
    #[serde(default)]
    pub key: Option<String>,
    pub title: String,
    pub suite_id: Option<Uuid>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub precondition: String,
    #[serde(default = "default_priority")]
    pub priority: String,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub steps: Vec<CreateStep>,
    #[serde(default)]
    pub tag_ids: Vec<Uuid>,
    #[serde(default)]
    pub tag_names: Vec<String>,
    /// Original external identifier from an import (stored separately from the Vulyk key).
    #[serde(default)]
    pub external_key: Option<String>,
    /// Stable automation / CI identifier (unique per project when set).
    #[serde(default)]
    pub automation_id: Option<String>,
    #[serde(default)]
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateCase {
    pub title: Option<String>,
    pub suite_id: Option<Uuid>,
    /// When true, clear suite_id (move case to project root / unfiled).
    #[serde(default)]
    pub clear_suite: bool,
    pub description: Option<String>,
    pub precondition: Option<String>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub steps: Option<Vec<CreateStep>>,
    pub tag_ids: Option<Vec<Uuid>>,
    pub tag_names: Option<Vec<String>>,
    #[serde(default)]
    pub change_summary: Option<String>,
    pub sort_order: Option<i32>,
    pub external_key: Option<String>,
    /// Stable automation / CI identifier. `Some("")` clears; omit / null keeps existing.
    #[serde(default)]
    pub automation_id: Option<String>,
    /// When set, update fails with 409 unless the case is still at this version
    /// (optimistic concurrency / review #7). Omit for last-write-wins clients.
    #[serde(default)]
    pub expected_version: Option<i32>,
}

fn default_priority() -> String {
    "medium".into()
}

fn default_status() -> String {
    "draft".into()
}

/// Optional overrides when cloning a case (`POST …/cases/{case_id}/clone`).
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct CloneCase {
    /// Place the clone in this suite. Omit to keep the source case's suite.
    #[serde(default)]
    pub suite_id: Option<Uuid>,
    /// When true, place the clone at project root (unfiled), ignoring `suite_id`.
    #[serde(default)]
    pub clear_suite: bool,
}
