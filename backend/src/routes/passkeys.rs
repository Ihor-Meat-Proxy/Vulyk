//! Passkey (WebAuthn) registration and sign-in (Part of #458).
//!
//! Passkeys sit alongside password and OIDC — never the sole admin factor.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
    Json, Router,
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;
use webauthn_rs::prelude::*;
use webauthn_rs_proto::{AuthenticatorTransport, Mediation};

use crate::auth::RequireAuth;
use crate::error::{AppError, AppResult};
use crate::models::{AuthResponse, User};
use crate::routes::auth::{issue_auth_response_pub, user_columns};
use crate::routes::AppState;
use crate::settings;
use crate::webauthn_rp::WebauthnRpConfig;

const CHALLENGE_TTL_MINUTES: i64 = 5;
const MAX_NAME_LEN: usize = 128;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/passkeys", get(list_passkeys))
        .route("/api/v1/auth/passkeys/register/begin", post(register_begin))
        .route(
            "/api/v1/auth/passkeys/register/finish",
            post(register_finish),
        )
        .route("/api/v1/auth/passkeys/{id}", patch(rename_passkey))
        .route("/api/v1/auth/passkeys/{id}", delete(delete_passkey))
        .route(
            "/api/v1/auth/passkeys/authenticate/begin",
            post(authenticate_begin),
        )
        .route(
            "/api/v1/auth/passkeys/authenticate/finish",
            post(authenticate_finish),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PasskeyPublic {
    pub id: Uuid,
    pub name: String,
    pub transports: Vec<String>,
    pub backup_eligible: bool,
    pub backup_state: bool,
    pub sign_count: i64,
    pub created_at: chrono::DateTime<Utc>,
    pub last_used_at: Option<chrono::DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PasskeyCeremonyBeginResponse {
    pub challenge_id: Uuid,
    /// WebAuthn `CredentialCreationOptions` / `CredentialRequestOptions`
    /// (`{ "publicKey": … }`, optional `mediation`).
    pub options: serde_json::Value,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasskeyRegisterFinishRequest {
    pub challenge_id: Uuid,
    /// Browser `PublicKeyCredential` JSON (base64url fields).
    pub credential: serde_json::Value,
    /// Friendly name shown in account settings.
    pub name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasskeyRenameRequest {
    pub name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasskeyAuthenticateBeginRequest {
    /// When set, return allowCredentials for that user's passkeys (YubiKey
    /// non-discoverable). When omitted, start a discoverable ceremony.
    #[serde(default)]
    pub email: Option<String>,
    /// When true, set `mediation: "conditional"` for autofill UI.
    #[serde(default)]
    pub conditional: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PasskeyAuthenticateFinishRequest {
    pub challenge_id: Uuid,
    pub credential: serde_json::Value,
}

#[derive(FromRow)]
struct CredRow {
    id: Uuid,
    #[allow(dead_code)]
    user_id: Uuid,
    credential_id: Vec<u8>,
    passkey_json: serde_json::Value,
    name: String,
    transports: Vec<String>,
    backup_eligible: bool,
    backup_state: bool,
    sign_count: i64,
    created_at: chrono::DateTime<Utc>,
    last_used_at: Option<chrono::DateTime<Utc>>,
}

#[derive(FromRow)]
struct ChallengeRow {
    id: Uuid,
    user_id: Option<Uuid>,
    purpose: String,
    state_json: serde_json::Value,
    expires_at: chrono::DateTime<Utc>,
}

async fn build_webauthn(state: &AppState) -> AppResult<Webauthn> {
    let instance = settings::load_settings(&state.pool)
        .await
        .unwrap_or_default();
    let cfg = WebauthnRpConfig::resolve(
        Some(instance.base_url.as_str()).filter(|s| !s.is_empty()),
        Some(instance.instance_name.as_str()).filter(|s| !s.is_empty()),
    )?;
    cfg.build()
}

fn normalize_name(raw: &str) -> AppResult<String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("passkey name is required".into()));
    }
    if name.chars().count() > MAX_NAME_LEN {
        return Err(AppError::BadRequest(format!(
            "passkey name must be at most {MAX_NAME_LEN} characters"
        )));
    }
    Ok(name.to_string())
}

fn map_webauthn(err: WebauthnError) -> AppError {
    tracing::warn!(?err, "webauthn ceremony failed");
    AppError::BadRequest(format!("webauthn: {err}"))
}

async fn insert_challenge(
    state: &AppState,
    user_id: Option<Uuid>,
    purpose: &str,
    state_json: serde_json::Value,
) -> AppResult<Uuid> {
    let expires_at = Utc::now() + Duration::minutes(CHALLENGE_TTL_MINUTES);
    let id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO webauthn_challenges (user_id, purpose, state_json, expires_at)
           VALUES ($1, $2, $3, $4)
           RETURNING id"#,
    )
    .bind(user_id)
    .bind(purpose)
    .bind(state_json)
    .bind(expires_at)
    .fetch_one(&state.pool)
    .await?;
    Ok(id)
}

async fn take_challenge(
    state: &AppState,
    challenge_id: Uuid,
    expected_purpose: &str,
) -> AppResult<ChallengeRow> {
    let row = sqlx::query_as::<_, ChallengeRow>(
        r#"DELETE FROM webauthn_challenges
           WHERE id = $1
           RETURNING id, user_id, purpose, state_json, expires_at"#,
    )
    .bind(challenge_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or expired passkey challenge".into()))?;

    if row.purpose != expected_purpose {
        return Err(AppError::Unauthorized(
            "invalid or expired passkey challenge".into(),
        ));
    }
    if row.expires_at < Utc::now() {
        return Err(AppError::Unauthorized(
            "invalid or expired passkey challenge".into(),
        ));
    }
    Ok(row)
}

fn passkey_from_row(row: &CredRow) -> AppResult<Passkey> {
    serde_json::from_value(row.passkey_json.clone())
        .map_err(|e| AppError::Internal(format!("stored passkey corrupt: {e}")))
}

fn public_from_row(row: CredRow) -> PasskeyPublic {
    PasskeyPublic {
        id: row.id,
        name: row.name,
        transports: row.transports,
        backup_eligible: row.backup_eligible,
        backup_state: row.backup_state,
        sign_count: row.sign_count,
        created_at: row.created_at,
        last_used_at: row.last_used_at,
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/passkeys",
    tag = "auth",
    responses(
        (status = 200, description = "Passkeys for current user", body = Vec<PasskeyPublic>),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_passkeys(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
) -> AppResult<Json<Vec<PasskeyPublic>>> {
    let rows = sqlx::query_as::<_, CredRow>(
        r#"SELECT id, user_id, credential_id, passkey_json, name, transports,
                  backup_eligible, backup_state, sign_count, created_at, last_used_at
           FROM webauthn_credentials
           WHERE user_id = $1
           ORDER BY created_at ASC"#,
    )
    .bind(auth.user.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(public_from_row).collect()))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkeys/register/begin",
    tag = "auth",
    responses(
        (status = 200, description = "Registration challenge", body = PasskeyCeremonyBeginResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn register_begin(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
) -> AppResult<Json<PasskeyCeremonyBeginResponse>> {
    let webauthn = build_webauthn(&state).await?;
    let existing = sqlx::query_as::<_, CredRow>(
        r#"SELECT id, user_id, credential_id, passkey_json, name, transports,
                  backup_eligible, backup_state, sign_count, created_at, last_used_at
           FROM webauthn_credentials WHERE user_id = $1"#,
    )
    .bind(auth.user.id)
    .fetch_all(&state.pool)
    .await?;

    let exclude: Vec<CredentialID> = existing
        .iter()
        .filter_map(|r| passkey_from_row(r).ok())
        .map(|pk| pk.cred_id().clone())
        .collect();

    let (ccr, reg_state) = webauthn
        .start_passkey_registration(
            auth.user.id,
            &auth.user.email,
            &auth.user.display_name,
            if exclude.is_empty() {
                None
            } else {
                Some(exclude)
            },
        )
        .map_err(map_webauthn)?;

    let state_json = serde_json::to_value(&reg_state)
        .map_err(|e| AppError::Internal(format!("serialize reg state: {e}")))?;
    let challenge_id = insert_challenge(&state, Some(auth.user.id), "register", state_json).await?;
    let options = serde_json::to_value(&ccr)
        .map_err(|e| AppError::Internal(format!("serialize creation options: {e}")))?;

    Ok(Json(PasskeyCeremonyBeginResponse {
        challenge_id,
        options,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkeys/register/finish",
    tag = "auth",
    request_body = PasskeyRegisterFinishRequest,
    responses(
        (status = 201, description = "Passkey registered", body = PasskeyPublic),
        (status = 400, description = "Invalid ceremony or name"),
        (status = 401, description = "Unauthorized"),
        (status = 409, description = "Credential already registered")
    ),
    security(("bearer_auth" = []))
)]
#[allow(clippy::too_many_lines)]
pub async fn register_finish(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
    Json(body): Json<PasskeyRegisterFinishRequest>,
) -> AppResult<(StatusCode, Json<PasskeyPublic>)> {
    let name = normalize_name(&body.name)?;
    let challenge = take_challenge(&state, body.challenge_id, "register").await?;
    if challenge.user_id != Some(auth.user.id) {
        return Err(AppError::Unauthorized(
            "invalid or expired passkey challenge".into(),
        ));
    }

    let reg_state: PasskeyRegistration = serde_json::from_value(challenge.state_json)
        .map_err(|e| AppError::Internal(format!("challenge state: {e}")))?;
    let credential: RegisterPublicKeyCredential = serde_json::from_value(body.credential)
        .map_err(|e| AppError::BadRequest(format!("invalid credential JSON: {e}")))?;

    let webauthn = build_webauthn(&state).await?;
    let passkey = webauthn
        .finish_passkey_registration(&credential, &reg_state)
        .map_err(map_webauthn)?;

    let credential_id = passkey.cred_id().to_vec();
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM webauthn_credentials WHERE credential_id = $1")
            .bind(&credential_id)
            .fetch_optional(&state.pool)
            .await?;
    if exists.is_some() {
        return Err(AppError::Conflict(
            "this authenticator is already registered".into(),
        ));
    }

    let transports = extract_transports(&credential);
    let passkey_json = serde_json::to_value(&passkey)
        .map_err(|e| AppError::Internal(format!("serialize passkey: {e}")))?;
    // danger-credential-internals: read counter / BE / BS for listing.
    let cred: Credential = passkey.clone().into();
    let backup_eligible = cred.backup_eligible;
    let backup_state = cred.backup_state;
    let sign_count = i64::from(cred.counter);

    let row = sqlx::query_as::<_, CredRow>(
        r#"INSERT INTO webauthn_credentials
             (user_id, credential_id, passkey_json, name, transports,
              backup_eligible, backup_state, sign_count)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING id, user_id, credential_id, passkey_json, name, transports,
                     backup_eligible, backup_state, sign_count, created_at, last_used_at"#,
    )
    .bind(auth.user.id)
    .bind(&credential_id)
    .bind(&passkey_json)
    .bind(&name)
    .bind(&transports)
    .bind(backup_eligible)
    .bind(backup_state)
    .bind(sign_count)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db) = &e {
            if db.constraint() == Some("webauthn_credentials_credential_id_key") {
                return AppError::Conflict("this authenticator is already registered".into());
            }
        }
        AppError::from(e)
    })?;

    Ok((StatusCode::CREATED, Json(public_from_row(row))))
}

fn extract_transports(cred: &RegisterPublicKeyCredential) -> Vec<String> {
    cred.response
        .transports
        .as_ref()
        .map(|list| {
            list.iter()
                .map(|t| match t {
                    AuthenticatorTransport::Usb => "usb".into(),
                    AuthenticatorTransport::Nfc => "nfc".into(),
                    AuthenticatorTransport::Ble => "ble".into(),
                    AuthenticatorTransport::Internal => "internal".into(),
                    AuthenticatorTransport::Hybrid => "hybrid".into(),
                    AuthenticatorTransport::Test => "test".into(),
                    AuthenticatorTransport::Unknown => "unknown".into(),
                })
                .collect()
        })
        .unwrap_or_default()
}

#[utoipa::path(
    patch,
    path = "/api/v1/auth/passkeys/{id}",
    tag = "auth",
    request_body = PasskeyRenameRequest,
    params(("id" = Uuid, Path, description = "Passkey id")),
    responses(
        (status = 200, description = "Renamed", body = PasskeyPublic),
        (status = 400, description = "Invalid name"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn rename_passkey(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
    Path(id): Path<Uuid>,
    Json(body): Json<PasskeyRenameRequest>,
) -> AppResult<Json<PasskeyPublic>> {
    let name = normalize_name(&body.name)?;
    let row = sqlx::query_as::<_, CredRow>(
        r#"UPDATE webauthn_credentials
           SET name = $3
           WHERE id = $1 AND user_id = $2
           RETURNING id, user_id, credential_id, passkey_json, name, transports,
                     backup_eligible, backup_state, sign_count, created_at, last_used_at"#,
    )
    .bind(id)
    .bind(auth.user.id)
    .bind(&name)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("passkey".into()))?;
    Ok(Json(public_from_row(row)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/auth/passkeys/{id}",
    tag = "auth",
    params(("id" = Uuid, Path, description = "Passkey id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_passkey(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let res = sqlx::query("DELETE FROM webauthn_credentials WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(auth.user.id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("passkey".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkeys/authenticate/begin",
    tag = "auth",
    request_body = PasskeyAuthenticateBeginRequest,
    responses(
        (status = 200, description = "Authentication challenge", body = PasskeyCeremonyBeginResponse),
        (status = 401, description = "Unknown email or no passkeys"),
        (status = 403, description = "Account disabled")
    )
)]
pub async fn authenticate_begin(
    State(state): State<AppState>,
    Json(body): Json<PasskeyAuthenticateBeginRequest>,
) -> AppResult<Json<PasskeyCeremonyBeginResponse>> {
    let webauthn = build_webauthn(&state).await?;

    if let Some(email) = body
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        // Identified flow: allowCredentials for this user (YubiKey non-discoverable).
        // Same 401 for unknown email / no passkeys to avoid account enumeration.
        let user = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
            "SELECT {cols} FROM users WHERE lower(email) = lower($1)",
            cols = user_columns()
        )))
        .bind(email)
        .fetch_optional(&state.pool)
        .await?;

        let Some(user) = user else {
            return Err(AppError::Unauthorized(
                "no passkey available for this account".into(),
            ));
        };
        if user.disabled_at.is_some() {
            return Err(AppError::Forbidden("user account is disabled".into()));
        }

        let rows = sqlx::query_as::<_, CredRow>(
            r#"SELECT id, user_id, credential_id, passkey_json, name, transports,
                      backup_eligible, backup_state, sign_count, created_at, last_used_at
               FROM webauthn_credentials WHERE user_id = $1"#,
        )
        .bind(user.id)
        .fetch_all(&state.pool)
        .await?;
        if rows.is_empty() {
            return Err(AppError::Unauthorized(
                "no passkey available for this account".into(),
            ));
        }

        let passkeys: Vec<Passkey> = rows
            .iter()
            .map(passkey_from_row)
            .collect::<AppResult<_>>()?;
        let (mut rcr, auth_state) = webauthn
            .start_passkey_authentication(&passkeys)
            .map_err(map_webauthn)?;
        if body.conditional {
            rcr.mediation = Some(Mediation::Conditional);
        }

        let state_json = serde_json::to_value(&auth_state)
            .map_err(|e| AppError::Internal(format!("serialize auth state: {e}")))?;
        let challenge_id =
            insert_challenge(&state, Some(user.id), "authenticate", state_json).await?;
        let options = serde_json::to_value(&rcr)
            .map_err(|e| AppError::Internal(format!("serialize request options: {e}")))?;
        return Ok(Json(PasskeyCeremonyBeginResponse {
            challenge_id,
            options,
        }));
    }

    // Discoverable / usernameless (button + conditional autofill).
    let (mut rcr, disc_state) = webauthn
        .start_discoverable_authentication()
        .map_err(map_webauthn)?;
    if !body.conditional {
        // Library forces Conditional; strip for modal "Sign in with a passkey".
        rcr.mediation = None;
    }

    let state_json = serde_json::to_value(&disc_state)
        .map_err(|e| AppError::Internal(format!("serialize discoverable state: {e}")))?;
    let challenge_id = insert_challenge(&state, None, "discoverable", state_json).await?;
    let options = serde_json::to_value(&rcr)
        .map_err(|e| AppError::Internal(format!("serialize request options: {e}")))?;

    Ok(Json(PasskeyCeremonyBeginResponse {
        challenge_id,
        options,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkeys/authenticate/finish",
    tag = "auth",
    request_body = PasskeyAuthenticateFinishRequest,
    responses(
        (status = 200, description = "Signed in", body = AuthResponse),
        (status = 400, description = "Invalid assertion"),
        (status = 401, description = "Invalid or expired challenge"),
        (status = 403, description = "Account disabled")
    )
)]
pub async fn authenticate_finish(
    State(state): State<AppState>,
    Json(body): Json<PasskeyAuthenticateFinishRequest>,
) -> AppResult<(axum::http::HeaderMap, Json<AuthResponse>)> {
    let challenge = sqlx::query_as::<_, ChallengeRow>(
        r#"SELECT id, user_id, purpose, state_json, expires_at
           FROM webauthn_challenges WHERE id = $1"#,
    )
    .bind(body.challenge_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or expired passkey challenge".into()))?;

    if challenge.expires_at < Utc::now() {
        sqlx::query("DELETE FROM webauthn_challenges WHERE id = $1")
            .bind(challenge.id)
            .execute(&state.pool)
            .await?;
        return Err(AppError::Unauthorized(
            "invalid or expired passkey challenge".into(),
        ));
    }

    let purpose = challenge.purpose.clone();
    if purpose != "authenticate" && purpose != "discoverable" {
        return Err(AppError::Unauthorized(
            "invalid or expired passkey challenge".into(),
        ));
    }

    // Consume challenge (one-time).
    sqlx::query("DELETE FROM webauthn_challenges WHERE id = $1")
        .bind(challenge.id)
        .execute(&state.pool)
        .await?;

    let credential: PublicKeyCredential = serde_json::from_value(body.credential)
        .map_err(|e| AppError::BadRequest(format!("invalid credential JSON: {e}")))?;

    let webauthn = build_webauthn(&state).await?;

    let (user_id, auth_result, passkey, cred_row_id) = if purpose == "authenticate" {
        let user_id = challenge
            .user_id
            .ok_or_else(|| AppError::Internal("authenticate challenge missing user".into()))?;
        let rows = sqlx::query_as::<_, CredRow>(
            r#"SELECT id, user_id, credential_id, passkey_json, name, transports,
                      backup_eligible, backup_state, sign_count, created_at, last_used_at
               FROM webauthn_credentials WHERE user_id = $1"#,
        )
        .bind(user_id)
        .fetch_all(&state.pool)
        .await?;
        let auth_state: PasskeyAuthentication = serde_json::from_value(challenge.state_json)
            .map_err(|e| AppError::Internal(format!("challenge state: {e}")))?;
        let auth_result = webauthn
            .finish_passkey_authentication(&credential, &auth_state)
            .map_err(map_webauthn)?;

        let cred_id = auth_result.cred_id().to_vec();
        let row = rows
            .into_iter()
            .find(|r| r.credential_id == cred_id)
            .ok_or_else(|| AppError::Unauthorized("unknown passkey".into()))?;
        let mut passkey = passkey_from_row(&row)?;
        let _ = passkey.update_credential(&auth_result);
        (user_id, auth_result, passkey, row.id)
    } else {
        let disc_state: DiscoverableAuthentication =
            serde_json::from_value(challenge.state_json)
                .map_err(|e| AppError::Internal(format!("challenge state: {e}")))?;
        let (user_id, cred_id) = webauthn
            .identify_discoverable_authentication(&credential)
            .map_err(map_webauthn)?;

        let row = sqlx::query_as::<_, CredRow>(
            r#"SELECT id, user_id, credential_id, passkey_json, name, transports,
                      backup_eligible, backup_state, sign_count, created_at, last_used_at
               FROM webauthn_credentials
               WHERE user_id = $1 AND credential_id = $2"#,
        )
        .bind(user_id)
        .bind(cred_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Unauthorized("unknown passkey".into()))?;

        let passkey = passkey_from_row(&row)?;
        let dk = DiscoverableKey::from(&passkey);
        let auth_result = webauthn
            .finish_discoverable_authentication(&credential, disc_state, &[dk])
            .map_err(map_webauthn)?;
        let mut passkey = passkey;
        let _ = passkey.update_credential(&auth_result);
        (user_id, auth_result, passkey, row.id)
    };

    // Persist counter / BE/BS updates. Synced passkeys often keep sign_count at 0.
    let _ = auth_result;
    let passkey_json = serde_json::to_value(&passkey)
        .map_err(|e| AppError::Internal(format!("serialize passkey: {e}")))?;
    let cred: Credential = passkey.into();
    sqlx::query(
        r#"UPDATE webauthn_credentials
           SET passkey_json = $2,
               sign_count = $3,
               backup_eligible = $4,
               backup_state = $5,
               last_used_at = NOW()
           WHERE id = $1"#,
    )
    .bind(cred_row_id)
    .bind(&passkey_json)
    .bind(i64::from(cred.counter))
    .bind(cred.backup_eligible)
    .bind(cred.backup_state)
    .execute(&state.pool)
    .await?;

    let user = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
        "SELECT {cols} FROM users WHERE id = $1",
        cols = user_columns()
    )))
    .bind(user_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("unknown passkey".into()))?;

    if user.disabled_at.is_some() {
        return Err(AppError::Forbidden("user account is disabled".into()));
    }

    issue_auth_response_pub(&state, user).await
}
