use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Integration {
    pub id: Uuid,
    pub project_id: Uuid,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    pub config: Value,
    /// Secrets are never serialized to API responses (redacted in routes).
    #[serde(skip_serializing)]
    pub secrets: Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IntegrationPublic {
    pub id: Uuid,
    pub project_id: Uuid,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    pub config: Value,
    pub has_secrets: bool,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Integration> for IntegrationPublic {
    fn from(value: Integration) -> Self {
        let has_secrets = value
            .secrets
            .as_object()
            .map(|o| !o.is_empty())
            .unwrap_or(false);
        Self {
            id: value.id,
            project_id: value.project_id,
            kind: value.kind,
            name: value.name,
            base_url: value.base_url,
            config: value.config,
            has_secrets,
            enabled: value.enabled,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateIntegration {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default = "empty_object")]
    pub config: Value,
    #[serde(default = "empty_object")]
    pub secrets: Value,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateIntegration {
    pub name: Option<String>,
    pub base_url: Option<String>,
    pub config: Option<Value>,
    pub secrets: Option<Value>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Defect {
    pub id: Uuid,
    pub project_id: Uuid,
    pub integration_id: Option<Uuid>,
    pub result_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub external_key: Option<String>,
    pub external_url: String,
    pub title: String,
    pub status: String,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateDefectRequest {
    pub integration_id: Uuid,
    pub result_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub steps_to_reproduce: String,
}

/// Enriched defect row for the Defects page (#242).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DefectView {
    pub id: Uuid,
    pub project_id: Uuid,
    pub integration_id: Option<Uuid>,
    pub result_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub external_key: Option<String>,
    pub external_url: String,
    pub title: String,
    pub status: String,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub case_key: Option<String>,
    pub case_title: Option<String>,
    pub integration_name: Option<String>,
    pub integration_kind: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListDefectsQuery {
    pub status: Option<String>,
    pub case_id: Option<Uuid>,
    pub result_id: Option<Uuid>,
    pub integration_id: Option<Uuid>,
    pub q: Option<String>,
    #[serde(default = "default_defect_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_defect_limit() -> i64 {
    100
}

impl ListDefectsQuery {
    pub fn limit(&self) -> i64 {
        self.limit.clamp(1, 500)
    }

    pub fn offset(&self) -> i64 {
        self.offset.max(0)
    }
}

/// Record an existing remote issue without calling ALM create (#242).
#[derive(Debug, Deserialize, ToSchema)]
pub struct LinkDefectRequest {
    pub title: String,
    pub external_key: Option<String>,
    #[serde(default)]
    pub external_url: String,
    pub integration_id: Option<Uuid>,
    pub result_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateDefectRequest {
    pub title: Option<String>,
    pub status: Option<String>,
    #[schema(value_type = Object)]
    pub metadata: Option<Value>,
}

fn empty_object() -> Value {
    json!({})
}

fn default_true() -> bool {
    true
}
