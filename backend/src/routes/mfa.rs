//! Optional TOTP MFA for password accounts (Part of #250).

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use chrono::{Duration, Utc};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::auth::{
    hash_recovery_code_async, totp, verify_password_async, verify_recovery_code_async, RequireAuth,
};
use crate::error::{AppError, AppResult};
use crate::routes::AppState;
use crate::settings;

const MFA_CHALLENGE_TTL_MINUTES: i64 = 5;
const RECOVERY_CODE_COUNT: usize = 10;

#[derive(Debug, Serialize, ToSchema)]
pub struct MfaStatusResponse {
    pub mfa_totp_enabled: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MfaTotpSetupResponse {
    /// Base32 secret for manual entry.
    pub secret: String,
    /// otpauth:// URI for authenticator apps.
    pub otpauth_url: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MfaTotpConfirmRequest {
    pub code: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MfaTotpConfirmResponse {
    /// One-time recovery codes (store offline). Shown once.
    pub recovery_codes: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MfaTotpDisableRequest {
    pub password: String,
    pub code: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MfaTotpRecoveryRegenerateRequest {
    pub password: String,
    /// Current authenticator code or an unused recovery code.
    pub code: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MfaChallengeResponse {
    pub mfa_required: bool,
    pub mfa_token: String,
    pub expires_in_seconds: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MfaVerifyRequest {
    pub mfa_token: String,
    /// TOTP code or a single recovery code.
    pub code: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/mfa", get(mfa_status))
        .route("/api/v1/auth/mfa/totp/setup", post(totp_setup))
        .route("/api/v1/auth/mfa/totp/confirm", post(totp_confirm))
        .route("/api/v1/auth/mfa/totp/disable", post(totp_disable))
        .route(
            "/api/v1/auth/mfa/totp/recovery/regenerate",
            post(totp_recovery_regenerate),
        )
        .route("/api/v1/auth/mfa/verify", post(mfa_verify))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/mfa",
    tag = "auth",
    responses(
        (status = 200, description = "MFA status for current user", body = MfaStatusResponse),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn mfa_status(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
) -> AppResult<Json<MfaStatusResponse>> {
    let enabled: bool = sqlx::query_scalar("SELECT mfa_totp_enabled FROM users WHERE id = $1")
        .bind(auth.user.id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(MfaStatusResponse {
        mfa_totp_enabled: enabled,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/mfa/totp/setup",
    tag = "auth",
    responses(
        (status = 200, description = "Pending TOTP secret", body = MfaTotpSetupResponse),
        (status = 400, description = "Not a password account"),
        (status = 401, description = "Unauthorized"),
        (status = 409, description = "TOTP already enabled")
    ),
    security(("bearer_auth" = []))
)]
pub async fn totp_setup(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
) -> AppResult<Json<MfaTotpSetupResponse>> {
    if auth.user.password_hash.is_none() {
        return Err(AppError::BadRequest(
            "TOTP MFA is only available for password accounts".into(),
        ));
    }
    let enabled: bool = sqlx::query_scalar("SELECT mfa_totp_enabled FROM users WHERE id = $1")
        .bind(auth.user.id)
        .fetch_one(&state.pool)
        .await?;
    if enabled {
        return Err(AppError::Conflict("TOTP MFA is already enabled".into()));
    }

    let secret = totp::generate_secret();
    let secret_b32 = totp::secret_to_base32(&secret);
    let (ct, nonce) = state.secrets.encrypt(&secret_b32)?;
    sqlx::query(
        r#"UPDATE users
           SET mfa_totp_pending_ct = $2,
               mfa_totp_pending_nonce = $3,
               updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(auth.user.id)
    .bind(&ct)
    .bind(&nonce)
    .execute(&state.pool)
    .await?;

    let instance = settings::load_settings(&state.pool).await?;
    let issuer = if instance.instance_name.trim().is_empty() {
        "Vulyk".to_string()
    } else {
        instance.instance_name
    };
    Ok(Json(MfaTotpSetupResponse {
        secret: secret_b32.clone(),
        otpauth_url: totp::otpauth_uri(&issuer, &auth.user.email, &secret_b32),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/mfa/totp/confirm",
    tag = "auth",
    request_body = MfaTotpConfirmRequest,
    responses(
        (status = 200, description = "TOTP enabled; recovery codes once", body = MfaTotpConfirmResponse),
        (status = 400, description = "Setup required or invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 409, description = "TOTP already enabled")
    ),
    security(("bearer_auth" = []))
)]
pub async fn totp_confirm(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
    Json(body): Json<MfaTotpConfirmRequest>,
) -> AppResult<Json<MfaTotpConfirmResponse>> {
    let row = sqlx::query_as::<_, PendingSecretRow>(
        r#"SELECT mfa_totp_enabled, mfa_totp_pending_ct, mfa_totp_pending_nonce
           FROM users WHERE id = $1"#,
    )
    .bind(auth.user.id)
    .fetch_one(&state.pool)
    .await?;
    if row.mfa_totp_enabled {
        return Err(AppError::Conflict("TOTP MFA is already enabled".into()));
    }
    let (Some(ct), Some(nonce)) = (row.mfa_totp_pending_ct, row.mfa_totp_pending_nonce) else {
        return Err(AppError::BadRequest(
            "call POST /api/v1/auth/mfa/totp/setup first".into(),
        ));
    };
    let secret_b32 = state.secrets.decrypt(&ct, &nonce)?;
    let secret = totp::secret_from_base32(&secret_b32)?;
    let now = Utc::now().timestamp() as u64;
    if !totp::verify_code(&secret, &body.code, now)? {
        return Err(AppError::Unauthorized("invalid TOTP code".into()));
    }

    let (secret_ct, secret_nonce) = state.secrets.encrypt(&secret_b32)?;
    let recovery_codes = generate_recovery_codes();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"UPDATE users
           SET mfa_totp_enabled = TRUE,
               mfa_totp_secret_ct = $2,
               mfa_totp_secret_nonce = $3,
               mfa_totp_pending_ct = NULL,
               mfa_totp_pending_nonce = NULL,
               updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(auth.user.id)
    .bind(&secret_ct)
    .bind(&secret_nonce)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM user_mfa_recovery_codes WHERE user_id = $1")
        .bind(auth.user.id)
        .execute(&mut *tx)
        .await?;
    for code in &recovery_codes {
        // Argon2id — recovery codes are low-entropy; never SHA-256.
        let code_hash = hash_recovery_code_async(code.clone()).await?;
        sqlx::query(
            r#"INSERT INTO user_mfa_recovery_codes (user_id, code_hash)
               VALUES ($1, $2)"#,
        )
        .bind(auth.user.id)
        .bind(&code_hash)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    Ok(Json(MfaTotpConfirmResponse { recovery_codes }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/mfa/totp/disable",
    tag = "auth",
    request_body = MfaTotpDisableRequest,
    responses(
        (status = 204, description = "TOTP disabled"),
        (status = 400, description = "Not enabled or not a password account"),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn totp_disable(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
    Json(body): Json<MfaTotpDisableRequest>,
) -> AppResult<StatusCode> {
    let Some(password_hash) = auth.user.password_hash.clone() else {
        return Err(AppError::BadRequest(
            "TOTP MFA is only available for password accounts".into(),
        ));
    };
    if !verify_password_async(body.password.clone(), password_hash).await? {
        return Err(AppError::Unauthorized("invalid password".into()));
    }
    let row = sqlx::query_as::<_, EnabledSecretRow>(
        r#"SELECT mfa_totp_enabled, mfa_totp_secret_ct, mfa_totp_secret_nonce
           FROM users WHERE id = $1"#,
    )
    .bind(auth.user.id)
    .fetch_one(&state.pool)
    .await?;
    if !row.mfa_totp_enabled {
        return Err(AppError::BadRequest("TOTP MFA is not enabled".into()));
    }
    let (Some(ct), Some(nonce)) = (row.mfa_totp_secret_ct, row.mfa_totp_secret_nonce) else {
        return Err(AppError::Internal("MFA enabled without secret".into()));
    };
    let secret_b32 = state.secrets.decrypt(&ct, &nonce)?;
    let secret = totp::secret_from_base32(&secret_b32)?;
    let now = Utc::now().timestamp() as u64;
    let totp_ok = totp::verify_code(&secret, &body.code, now)?;
    let recovery_ok = consume_recovery_code(&state, auth.user.id, &body.code).await?;
    if !totp_ok && !recovery_ok {
        return Err(AppError::Unauthorized("invalid MFA code".into()));
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"UPDATE users
           SET mfa_totp_enabled = FALSE,
               mfa_totp_secret_ct = NULL,
               mfa_totp_secret_nonce = NULL,
               mfa_totp_pending_ct = NULL,
               mfa_totp_pending_nonce = NULL,
               updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(auth.user.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM user_mfa_recovery_codes WHERE user_id = $1")
        .bind(auth.user.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM mfa_login_challenges WHERE user_id = $1")
        .bind(auth.user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/mfa/totp/recovery/regenerate",
    tag = "auth",
    request_body = MfaTotpRecoveryRegenerateRequest,
    responses(
        (status = 200, description = "New recovery codes (shown once)", body = MfaTotpConfirmResponse),
        (status = 400, description = "Not enabled or not a password account"),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = []))
)]
pub async fn totp_recovery_regenerate(
    State(state): State<AppState>,
    RequireAuth(auth): RequireAuth,
    Json(body): Json<MfaTotpRecoveryRegenerateRequest>,
) -> AppResult<Json<MfaTotpConfirmResponse>> {
    let Some(password_hash) = auth.user.password_hash.clone() else {
        return Err(AppError::BadRequest(
            "TOTP MFA is only available for password accounts".into(),
        ));
    };
    if !verify_password_async(body.password.clone(), password_hash).await? {
        return Err(AppError::Unauthorized("invalid password".into()));
    }
    let row = sqlx::query_as::<_, EnabledSecretRow>(
        r#"SELECT mfa_totp_enabled, mfa_totp_secret_ct, mfa_totp_secret_nonce
           FROM users WHERE id = $1"#,
    )
    .bind(auth.user.id)
    .fetch_one(&state.pool)
    .await?;
    if !row.mfa_totp_enabled {
        return Err(AppError::BadRequest("TOTP MFA is not enabled".into()));
    }
    let (Some(ct), Some(nonce)) = (row.mfa_totp_secret_ct, row.mfa_totp_secret_nonce) else {
        return Err(AppError::Internal("MFA enabled without secret".into()));
    };
    let secret_b32 = state.secrets.decrypt(&ct, &nonce)?;
    let secret = totp::secret_from_base32(&secret_b32)?;
    let now = Utc::now().timestamp() as u64;
    let totp_ok = totp::verify_code(&secret, &body.code, now)?;
    let recovery_ok = consume_recovery_code(&state, auth.user.id, &body.code).await?;
    if !totp_ok && !recovery_ok {
        return Err(AppError::Unauthorized("invalid MFA code".into()));
    }

    let recovery_codes = generate_recovery_codes();
    let mut tx = state.pool.begin().await?;
    sqlx::query("DELETE FROM user_mfa_recovery_codes WHERE user_id = $1")
        .bind(auth.user.id)
        .execute(&mut *tx)
        .await?;
    for code in &recovery_codes {
        let code_hash = hash_recovery_code_async(code.clone()).await?;
        sqlx::query(
            r#"INSERT INTO user_mfa_recovery_codes (user_id, code_hash)
               VALUES ($1, $2)"#,
        )
        .bind(auth.user.id)
        .bind(&code_hash)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(Json(MfaTotpConfirmResponse { recovery_codes }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/mfa/verify",
    tag = "auth",
    request_body = MfaVerifyRequest,
    responses(
        (status = 200, description = "Logged in after MFA", body = crate::models::AuthResponse),
        (status = 401, description = "Invalid MFA token or code")
    )
)]
pub async fn mfa_verify(
    State(state): State<AppState>,
    Json(body): Json<MfaVerifyRequest>,
) -> AppResult<(axum::http::HeaderMap, Json<crate::models::AuthResponse>)> {
    let (challenge_id, challenge_secret) = parse_mfa_token(body.mfa_token.trim())
        .ok_or_else(|| AppError::Unauthorized("invalid or expired MFA challenge".into()))?;
    let challenge = sqlx::query_as::<_, ChallengeRow>(
        r#"SELECT id, user_id, token_hash, expires_at
           FROM mfa_login_challenges
           WHERE id = $1"#,
    )
    .bind(challenge_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or expired MFA challenge".into()))?;

    if challenge.expires_at < Utc::now() {
        sqlx::query("DELETE FROM mfa_login_challenges WHERE id = $1")
            .bind(challenge.id)
            .execute(&state.pool)
            .await?;
        return Err(AppError::Unauthorized(
            "invalid or expired MFA challenge".into(),
        ));
    }

    if !verify_recovery_code_async(challenge_secret, challenge.token_hash).await? {
        return Err(AppError::Unauthorized(
            "invalid or expired MFA challenge".into(),
        ));
    }

    let user = sqlx::query_as::<_, crate::models::User>(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM users WHERE id = $1",
        super::auth::user_columns()
    )))
    .bind(challenge.user_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or expired MFA challenge".into()))?;

    if user.disabled_at.is_some() {
        return Err(AppError::Forbidden("user account is disabled".into()));
    }

    let row = sqlx::query_as::<_, EnabledSecretRow>(
        r#"SELECT mfa_totp_enabled, mfa_totp_secret_ct, mfa_totp_secret_nonce
           FROM users WHERE id = $1"#,
    )
    .bind(user.id)
    .fetch_one(&state.pool)
    .await?;
    if !row.mfa_totp_enabled {
        return Err(AppError::Unauthorized("MFA is not enabled".into()));
    }
    let (Some(ct), Some(nonce)) = (row.mfa_totp_secret_ct, row.mfa_totp_secret_nonce) else {
        return Err(AppError::Internal("MFA enabled without secret".into()));
    };
    let secret_b32 = state.secrets.decrypt(&ct, &nonce)?;
    let secret = totp::secret_from_base32(&secret_b32)?;
    let now = Utc::now().timestamp() as u64;
    let totp_ok = totp::verify_code(&secret, &body.code, now)?;
    let recovery_ok = consume_recovery_code(&state, user.id, &body.code).await?;
    if !totp_ok && !recovery_ok {
        return Err(AppError::Unauthorized("invalid MFA code".into()));
    }

    sqlx::query("DELETE FROM mfa_login_challenges WHERE id = $1")
        .bind(challenge.id)
        .execute(&state.pool)
        .await?;

    super::auth::issue_auth_response_pub(&state, user).await
}

pub async fn create_login_challenge(
    state: &AppState,
    user_id: Uuid,
) -> AppResult<MfaChallengeResponse> {
    // Token shape: vulyk_mfa_{id}_{secret}. Secret is stored as Argon2id (no SHA-256).
    let id = Uuid::new_v4();
    let secret_bytes: [u8; 32] = rand::rng().random();
    let secret = hex::encode(secret_bytes);
    let token_hash = hash_recovery_code_async(secret.clone()).await?;
    let expires_at = Utc::now() + Duration::minutes(MFA_CHALLENGE_TTL_MINUTES);
    sqlx::query(
        r#"INSERT INTO mfa_login_challenges (id, user_id, token_hash, expires_at)
           VALUES ($1, $2, $3, $4)"#,
    )
    .bind(id)
    .bind(user_id)
    .bind(&token_hash)
    .bind(expires_at)
    .execute(&state.pool)
    .await?;
    // Drop other challenges for this user to limit pile-up.
    sqlx::query(
        r#"DELETE FROM mfa_login_challenges
           WHERE user_id = $1 AND id <> $2"#,
    )
    .bind(user_id)
    .bind(id)
    .execute(&state.pool)
    .await?;
    Ok(MfaChallengeResponse {
        mfa_required: true,
        mfa_token: format!("vulyk_mfa_{id}_{secret}"),
        expires_in_seconds: MFA_CHALLENGE_TTL_MINUTES * 60,
    })
}

fn parse_mfa_token(raw: &str) -> Option<(Uuid, String)> {
    let rest = raw.strip_prefix("vulyk_mfa_")?;
    let (id_str, secret) = rest.split_once('_')?;
    if secret.is_empty() {
        return None;
    }
    let id = Uuid::parse_str(id_str).ok()?;
    Some((id, secret.to_string()))
}

pub async fn user_mfa_enabled(state: &AppState, user_id: Uuid) -> AppResult<bool> {
    let enabled: bool = sqlx::query_scalar("SELECT mfa_totp_enabled FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await?;
    Ok(enabled)
}

async fn consume_recovery_code(state: &AppState, user_id: Uuid, code: &str) -> AppResult<bool> {
    let trimmed = code.trim().to_string();
    if trimmed.is_empty() {
        return Ok(false);
    }
    // Argon2 hashes are salted — look up unused codes and verify offline.
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        r#"SELECT id, code_hash FROM user_mfa_recovery_codes
           WHERE user_id = $1 AND used_at IS NULL"#,
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;

    let mut matched_id: Option<Uuid> = None;
    for (id, stored_hash) in rows {
        if verify_recovery_code_async(trimmed.clone(), stored_hash).await? {
            matched_id = Some(id);
            break;
        }
    }
    let Some(id) = matched_id else {
        return Ok(false);
    };
    let updated = sqlx::query(
        r#"UPDATE user_mfa_recovery_codes
           SET used_at = NOW()
           WHERE id = $1 AND used_at IS NULL"#,
    )
    .bind(id)
    .execute(&state.pool)
    .await?
    .rows_affected();
    Ok(updated == 1)
}

fn generate_recovery_codes() -> Vec<String> {
    let mut rng = rand::rng();
    (0..RECOVERY_CODE_COUNT)
        .map(|_| {
            let n: u64 = rng.random_range(0..1_000_000_000_000);
            format!("{n:012}")
        })
        .collect()
}

#[derive(Debug, sqlx::FromRow)]
struct PendingSecretRow {
    mfa_totp_enabled: bool,
    mfa_totp_pending_ct: Option<Vec<u8>>,
    mfa_totp_pending_nonce: Option<Vec<u8>>,
}

#[derive(Debug, sqlx::FromRow)]
struct EnabledSecretRow {
    mfa_totp_enabled: bool,
    mfa_totp_secret_ct: Option<Vec<u8>>,
    mfa_totp_secret_nonce: Option<Vec<u8>>,
}

#[derive(Debug, sqlx::FromRow)]
struct ChallengeRow {
    id: Uuid,
    user_id: Uuid,
    token_hash: String,
    expires_at: chrono::DateTime<Utc>,
}
