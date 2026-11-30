use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::ProjectRole;

/// Public invite row (token never included).
#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct InvitePublic {
    pub id: Uuid,
    pub email: String,
    pub role: ProjectRole,
    pub invited_by: Option<Uuid>,
    pub expires_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateInviteRequest {
    /// Invitee email — must match the address used at registration.
    pub email: String,
    /// Intended project role when an admin later assigns membership (stored on the invite).
    #[serde(default)]
    pub role: Option<ProjectRole>,
    /// Days until expiry (default 7, max 365).
    #[serde(default)]
    pub expires_in_days: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateInviteResponse {
    pub invite: InvitePublic,
    /// Plaintext invite token — shown once; share out-of-band with the invitee.
    pub token: String,
}
