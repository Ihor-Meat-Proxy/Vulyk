use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct ConfigurationGroup {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConfigurationGroupSummary {
    #[serde(flatten)]
    pub group: ConfigurationGroup,
    pub configuration_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Configuration {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub description: String,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConfigurationDetail {
    #[serde(flatten)]
    pub configuration: Configuration,
    /// Variable key → value for this configuration.
    #[schema(value_type = Object)]
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConfigurationGroupDetail {
    #[serde(flatten)]
    pub group: ConfigurationGroup,
    pub configurations: Vec<ConfigurationDetail>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateConfigurationGroup {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateConfigurationGroup {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateConfiguration {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub position: Option<i32>,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateConfiguration {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<i32>,
    /// When present, replaces the full variable map.
    #[schema(value_type = Option<Object>)]
    pub variables: Option<HashMap<String, String>>,
}

/// Run-scoped matrix cell created at CreateRun from a cartesian product of
/// selected library configurations.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct RunConfiguration {
    pub id: Uuid,
    pub run_id: Uuid,
    pub label: String,
    /// Merged key→value snapshot at create-run (later groups override same keys).
    #[schema(value_type = Object)]
    pub values: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunConfigurationView {
    #[serde(flatten)]
    pub run_configuration: RunConfiguration,
    /// Library configuration ids that form this matrix cell.
    pub configuration_ids: Vec<Uuid>,
}
