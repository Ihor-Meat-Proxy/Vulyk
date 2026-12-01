use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Milestone {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    /// `milestone` or `release`.
    pub kind: String,
    /// `open` or `closed`.
    pub status: String,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub const MILESTONE_COLS: &str =
    "id, project_id, name, description, kind, status, start_date, end_date, created_at, updated_at";

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateMilestone {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default = "default_status")]
    pub status: String,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateMilestone {
    pub name: Option<String>,
    pub description: Option<String>,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<Option<NaiveDate>>,
    pub end_date: Option<Option<NaiveDate>>,
}

fn default_kind() -> String {
    "milestone".into()
}

fn default_status() -> String {
    "open".into()
}

/// Aggregated counts for a milestone's linked entities and run outcomes.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MilestoneReport {
    pub milestone: Milestone,
    pub plan_count: i64,
    pub campaign_count: i64,
    pub run_count: i64,
    pub runs_passed: i64,
    pub runs_failed: i64,
    pub runs_other: i64,
    pub items_total: i64,
    pub items_passed: i64,
    pub items_failed: i64,
    pub items_blocked: i64,
    pub items_skipped: i64,
    pub items_untested: i64,
}
