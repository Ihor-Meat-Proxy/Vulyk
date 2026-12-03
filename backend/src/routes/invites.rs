use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use chrono::{Duration, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::{generate_invite_token, hash_secret, ProjectRole, RequireSystemAdmin};
use crate::error::{AppError, AppResult};
use crate::models::{CreateInviteRequest, CreateInviteResponse, InvitePublic};
use crate::routes::AppState;
use crate::services::audit;
use crate::settings;

const INVITE_COLS: &str = "id, email, role, invited_by, expires_at, accepted_at, created_at";

const DEFAULT_EXPIRES_DAYS: u32 = 7;
const MAX_EXPIRES_DAYS: u32 = 365;

#[derive(Debug, Deserialize)]
pub struct ListInvitesQuery {
    /// `pending` (default), `accepted`, or `all`.
    #[serde(default = "default_status")]
    pub status: String,
}

fn default_status() -> String {
    "pending".into()
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/admin/invites",
            get(list_invites).post(create_invite),
        )
        .route(
            "/api/v1/admin/invites/{id}",
            axum::routing::delete(revoke_invite),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/invites",
    tag = "admin",
    params(
        ("status" = Option<String>, Query, description = "pending (default) | accepted | all")
    ),
    responses(
        (status = 200, description = "Invites", body = [InvitePublic]),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_invites(
    State(state): State<AppState>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Query(query): Query<ListInvitesQuery>,
) -> AppResult<Json<Vec<InvitePublic>>> {
    let status = query.status.trim().to_ascii_lowercase();
    let rows = match status.as_str() {
        "pending" | "" => {
            sqlx::query_as::<_, InvitePublic>(sqlx::AssertSqlSafe(format!(
                r#"SELECT {INVITE_COLS} FROM invites
                   WHERE accepted_at IS NULL
                   ORDER BY created_at DESC"#
            )))
            .fetch_all(&state.pool)
            .await?
        }
        "accepted" => {
            sqlx::query_as::<_, InvitePublic>(sqlx::AssertSqlSafe(format!(
                r#"SELECT {INVITE_COLS} FROM invites
                   WHERE accepted_at IS NOT NULL
                   ORDER BY accepted_at DESC"#
            )))
            .fetch_all(&state.pool)
            .await?
        }
        "all" => {
            sqlx::query_as::<_, InvitePublic>(sqlx::AssertSqlSafe(format!(
                r#"SELECT {INVITE_COLS} FROM invites
                   ORDER BY created_at DESC"#
            )))
            .fetch_all(&state.pool)
            .await?
        }
        other => {
            return Err(AppError::BadRequest(format!(
                "invalid status filter: {other} (use pending, accepted, or all)"
            )));
        }
    };
    Ok(Json(rows))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/invites",
    tag = "admin",
    request_body = CreateInviteRequest,
    responses(
        (status = 200, description = "Created invite (token shown once)", body = CreateInviteResponse),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_invite(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Json(body): Json<CreateInviteRequest>,
) -> AppResult<Json<CreateInviteResponse>> {
    let email = body.email.trim().to_lowercase();
    if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        return Err(AppError::BadRequest("valid email is required".into()));
    }

    let instance = settings::load_settings(&state.pool).await?;
    if !settings::email_domain_allowed(&email, &instance.allowed_email_domains) {
        return Err(AppError::Forbidden("email domain not allowed".into()));
    }

    let role = body.role.unwrap_or(ProjectRole::Viewer);
    let days = body.expires_in_days.unwrap_or(DEFAULT_EXPIRES_DAYS);
    if days == 0 || days > MAX_EXPIRES_DAYS {
        return Err(AppError::BadRequest(format!(
            "expires_in_days must be between 1 and {MAX_EXPIRES_DAYS}"
        )));
    }
    let expires_at = Utc::now() + Duration::days(i64::from(days));

    let token = generate_invite_token();
    let hash = hash_secret(&token);

    let invite = sqlx::query_as::<_, InvitePublic>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO invites (email, role, token_hash, invited_by, expires_at)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING {INVITE_COLS}"#
    )))
    .bind(&email)
    .bind(role)
    .bind(&hash)
    .bind(admin.id())
    .bind(expires_at)
    .fetch_one(&state.pool)
    .await?;

    audit::record_audit_resource(
        &state.pool,
        Some(admin.id()),
        "invite.create",
        "invite",
        &invite.id.to_string(),
        serde_json::json!({
            "email": invite.email,
            "role": invite.role,
            "expires_at": invite.expires_at,
        }),
    )
    .await?;

    Ok(Json(CreateInviteResponse { invite, token }))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/invites/{id}",
    tag = "admin",
    params(("id" = Uuid, Path, description = "Invite id")),
    responses(
        (status = 204, description = "Revoked"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn revoke_invite(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Path(id): Path<Uuid>,
) -> AppResult<axum::http::StatusCode> {
    let result = sqlx::query("DELETE FROM invites WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("invite".into()));
    }
    audit::record_audit_resource(
        &state.pool,
        Some(admin.id()),
        "invite.revoke",
        "invite",
        &id.to_string(),
        serde_json::json!({}),
    )
    .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
