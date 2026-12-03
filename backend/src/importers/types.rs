use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::limits::MAX_UPLOAD_BYTES;
use crate::models::FieldMapping;

#[derive(Debug, Clone)]
pub struct ImportInput {
    pub format: String,
    /// Raw file bytes (text formats are UTF-8; XLS/XLSX are binary).
    pub bytes: Vec<u8>,
    pub filename: Option<String>,
    pub field_mapping: FieldMapping,
    pub options: Value,
}

impl ImportInput {
    pub fn text(&self) -> AppResult<&str> {
        std::str::from_utf8(&self.bytes)
            .map_err(|_| AppError::BadRequest("import content is not valid UTF-8".into()))
    }
}

#[derive(Debug, Clone)]
pub struct ImportContext {
    pub pool: PgPool,
    pub project_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ImporterDescriptor {
    pub id: String,
    pub name: String,
    pub supported_formats: Vec<String>,
    /// Filename extensions the UI should accept (without dot).
    #[serde(default)]
    pub accepted_extensions: Vec<String>,
    /// Max upload size in bytes for this importer.
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    /// Whether multiple files (or a zip of files) are accepted.
    #[serde(default)]
    pub multi_file: bool,
    /// Optional template / sample download URL for operators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_url: Option<String>,
}

fn default_max_bytes() -> u64 {
    MAX_UPLOAD_BYTES as u64
}
