use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::PlanCaseBinding;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct TestPlan {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Optional milestone / release link (#241).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub milestone_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TestPlanDetail {
    pub plan: TestPlan,
    pub case_ids: Vec<Uuid>,
    /// Case bindings including optional plan-level dataset overrides (#237).
    #[serde(default)]
    pub cases: Vec<PlanCaseBinding>,
    pub case_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePlan {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub case_ids: Vec<Uuid>,
    /// Optional bindings with dataset overrides. When non-empty, preferred over `case_ids`.
    #[serde(default)]
    pub cases: Vec<PlanCaseBinding>,
    /// Optional milestone / release (#241).
    #[serde(default)]
    pub milestone_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdatePlan {
    pub name: Option<String>,
    pub description: Option<String>,
    pub case_ids: Option<Vec<Uuid>>,
    /// When set, replaces plan cases (including dataset overrides). Preferred over `case_ids`.
    pub cases: Option<Vec<PlanCaseBinding>>,
    /// Set to link; `null` clears. Omit to leave unchanged (#241).
    pub milestone_id: Option<Option<Uuid>>,
}
