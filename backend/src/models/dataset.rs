use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Dataset {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct DatasetParameter {
    pub id: Uuid,
    pub dataset_id: Uuid,
    pub name: String,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DatasetRowView {
    pub id: Uuid,
    pub dataset_id: Uuid,
    pub position: i32,
    pub label: Option<String>,
    /// Parameter name → value for this row.
    #[schema(value_type = Object)]
    pub values: HashMap<String, String>,
}

/// List row: dataset plus parameter/row counts and case usage.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct DatasetSummary {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub parameter_count: i64,
    pub row_count: i64,
    pub usage_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DatasetDetail {
    #[serde(flatten)]
    pub dataset: Dataset,
    pub parameters: Vec<DatasetParameter>,
    pub rows: Vec<DatasetRowView>,
    pub usage_count: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct CreateDatasetParameter {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct CreateDatasetRow {
    pub label: Option<String>,
    /// Parameter name → value. Missing keys become empty strings.
    #[serde(default)]
    #[schema(value_type = Object)]
    pub values: HashMap<String, String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateDataset {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub parameters: Vec<CreateDatasetParameter>,
    #[serde(default)]
    pub rows: Vec<CreateDatasetRow>,
}

/// Partial update. When `parameters` or `rows` is present, that side is replaced.
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateDataset {
    pub name: Option<String>,
    pub description: Option<String>,
    pub parameters: Option<Vec<CreateDatasetParameter>>,
    pub rows: Option<Vec<CreateDatasetRow>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BindCaseDataset {
    pub dataset_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CaseDatasetBinding {
    pub case_id: Uuid,
    pub dataset_id: Option<Uuid>,
    pub dataset_name: Option<String>,
}

/// Plan case entry with optional dataset override (#237).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct PlanCaseBinding {
    pub case_id: Uuid,
    pub dataset_id: Option<Uuid>,
}

/// Snapshot stored on `test_results.dataset_values`.
pub type DatasetValuesSnapshot = Value;
