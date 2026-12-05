use axum::{
    body::Body,
    extract::{FromRequestParts, State},
    http::{header::AUTHORIZATION, request::Parts, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use sqlx::PgPool;
use uuid::Uuid;

use super::jwt::decode_jwt;
use super::rbac::Permission;
use super::tokens::hash_secret;
use crate::error::{problem_with_code, AppError, AppResult};
use crate::models::User;
use crate::routes::AppState;

const SESSION_COOKIE: &str = "vulyk_session";
/// Double-submit CSRF cookie (readable by JS; paired with `X-Vulyk-Csrf`).
const CSRF_COOKIE: &str = "vulyk_csrf";
const CSRF_HEADER: &str = "x-vulyk-csrf";

#[derive(Clone, Debug)]
pub struct AuthConfig {
    /// When true, protected routes reject anonymous requests.
    pub required: bool,
    pub jwt_secret: String,
    pub jwt_ttl_hours: i64,
    pub session_ttl_hours: i64,
}

const INSECURE_JWT_DEFAULT: &str = "vulyk-dev-jwt-secret-change-me";

impl AuthConfig {
    pub fn from_env() -> Self {
        let required = require_auth_enabled();
        let jwt_secret = match std::env::var("VULYK_JWT_SECRET") {
            Ok(s) if !s.is_empty() && s != INSECURE_JWT_DEFAULT => s,
            Ok(_) | Err(_) if required => {
                panic!(
                    "VULYK_JWT_SECRET must be set to a non-default value when auth is required \
                     (VULYK_AUTH_REQUIRED / VULYK_REQUIRE_AUTH)"
                );
            }
            _ => {
                tracing::warn!("VULYK_JWT_SECRET unset; using insecure default for local/dev");
                INSECURE_JWT_DEFAULT.into()
            }
        };
        Self {
            required,
            jwt_secret,
            jwt_ttl_hours: std::env::var("VULYK_JWT_TTL_HOURS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(12),
            session_ttl_hours: std::env::var("VULYK_SESSION_TTL_HOURS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(168),
        }
    }
}

/// True when deployment looks production-like (`VULYK_ENV=production|prod` or
/// `VULYK_BASE_URL` is `https://…`). Used to fail closed on auth (H11).
pub fn production_like_deployment(env: Option<&str>, base_url: Option<&str>) -> bool {
    if let Some(env) = env.map(str::trim).filter(|s| !s.is_empty()) {
        let lower = env.to_ascii_lowercase();
        if matches!(lower.as_str(), "production" | "prod") {
            return true;
        }
    }
    if let Some(base) = base_url.map(str::trim).filter(|s| !s.is_empty()) {
        if base.to_ascii_lowercase().starts_with("https://") {
            return true;
        }
    }
    false
}

fn production_like_from_env() -> bool {
    production_like_deployment(
        std::env::var("VULYK_ENV").ok().as_deref(),
        std::env::var("VULYK_BASE_URL").ok().as_deref(),
    )
}

/// Explicit auth flag from env: `Some(true/false)` when set, `None` when unset/empty.
fn explicit_auth_required_from_env() -> Option<bool> {
    for key in ["VULYK_AUTH_REQUIRED", "VULYK_REQUIRE_AUTH"] {
        if let Ok(v) = std::env::var(key) {
            let trimmed = v.trim();
            if trimmed.is_empty() {
                continue;
            }
            return Some(matches!(
                trimmed.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            ));
        }
    }
    None
}

/// Resolve whether auth is required.
///
/// - Local/dev (no production markers): defaults to **open** when unset.
/// - Production-like (`VULYK_ENV=production|prod` or https `VULYK_BASE_URL`):
///   defaults to **required**; panics if auth is explicitly disabled.
pub fn resolve_auth_required(explicit: Option<bool>, production_like: bool) -> bool {
    match (explicit, production_like) {
        (Some(false), true) => {
            panic!(
                "refusing to start with auth disabled under production markers \
                 (VULYK_ENV=production|prod or https VULYK_BASE_URL). \
                 Set VULYK_AUTH_REQUIRED=true (or unset it to auto-enable)"
            );
        }
        (Some(v), _) => v,
        (None, true) => {
            tracing::warn!(
                "production markers detected without VULYK_AUTH_REQUIRED; enabling auth (fail closed)"
            );
            true
        }
        (None, false) => false,
    }
}

/// Accepts `VULYK_AUTH_REQUIRED` (W1) or legacy `VULYK_REQUIRE_AUTH` (W9/W10).
/// Fail-closed under production markers (see [`resolve_auth_required`]).
pub fn require_auth_enabled() -> bool {
    resolve_auth_required(
        explicit_auth_required_from_env(),
        production_like_from_env(),
    )
}

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user: User,
    pub via: AuthVia,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthVia {
    Jwt,
    Session,
    /// Personal API token scoped to one project + allowlisted permissions.
    ApiToken {
        token_id: Uuid,
        project_id: Uuid,
        permissions: Vec<Permission>,
    },
    /// Project-scoped CI reporting token (`vulyk_ci_…`).
    CiToken {
        token_id: Uuid,
        project_id: Uuid,
    },
}

/// Retained for W9/W10 middleware consumers / extensions.
#[derive(Debug, Clone)]
pub struct AuthContext {
    pub token_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
}

/// Optional auth: succeeds with `None` when anonymous is allowed.
pub struct OptionalAuthUser(pub Option<AuthUser>);

/// Requires a logged-in user.
pub struct RequireAuth(pub AuthUser);

/// Requires system admin.
pub struct RequireSystemAdmin(pub AuthUser);

impl AuthUser {
    pub fn id(&self) -> Uuid {
        self.user.id
    }

    pub fn is_system_admin(&self) -> bool {
        self.user.is_system_admin
    }

    pub fn must_change_password(&self) -> bool {
        self.user.must_change_password
    }

    /// System-admin privilege that bypasses project RBAC / admin extractors.
    /// Scoped API tokens never get this bypass — their allowlist always applies.
    pub fn bypasses_as_system_admin(&self) -> bool {
        self.is_system_admin() && !matches!(self.via, AuthVia::ApiToken { .. })
    }

    /// Project + permission allowlist when authenticated via a personal API token.
    pub fn api_token_scope(&self) -> Option<(Uuid, &[Permission])> {
        match &self.via {
            AuthVia::ApiToken {
                project_id,
                permissions,
                ..
            } => Some((*project_id, permissions.as_slice())),
            _ => None,
        }
    }
}

impl FromRequestParts<AppState> for OptionalAuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        match resolve_auth(parts, state).await {
            Ok(user) => Ok(Self(Some(user))),
            Err(AppError::Unauthorized(_)) => Ok(Self(None)),
            Err(other) => Err(other),
        }
    }
}

impl FromRequestParts<AppState> for RequireAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = resolve_auth(parts, state).await?;
        let method = parts.method.as_str();
        let path = parts.uri.path();
        if user.must_change_password() && !password_change_allowed_path(method, path) {
            return Err(AppError::Forbidden(
                "password change required before accessing this resource".into(),
            ));
        }
        if mfa_enrollment_blocks(&user)
            && crate::settings::mfa_enrollment_required(&state.pool, &user.user).await?
            && !mfa_enrollment_allowed_path(method, path)
        {
            return Err(AppError::Forbidden(
                "mfa enrollment required before accessing this resource".into(),
            ));
        }
        Ok(Self(user))
    }
}

impl FromRequestParts<AppState> for RequireSystemAdmin {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let RequireAuth(user) = RequireAuth::from_request_parts(parts, state).await?;
        if !user.bypasses_as_system_admin() {
            return Err(AppError::Forbidden(
                "system administrator role required".into(),
            ));
        }
        Ok(Self(user))
    }
}

/// Paths a user with `must_change_password` may still call (method-agnostic match
/// uses the request method separately where needed).
pub fn password_change_allowed_path(method: &str, path: &str) -> bool {
    let path = path.split('?').next().unwrap_or(path);
    matches!(
        (method, path),
        ("GET", "/api/v1/auth/status")
            | ("GET", "/api/v1/auth/me")
            | ("POST", "/api/v1/auth/change-password")
            | ("POST", "/api/v1/auth/logout")
            | ("GET", "/health")
            | ("GET", "/api/health")
    ) || path.starts_with("/api/docs")
        || path == "/api/openapi.json"
}

/// Paths allowed while MFA enrollment is required by role policy.
pub fn mfa_enrollment_allowed_path(method: &str, path: &str) -> bool {
    let path = path.split('?').next().unwrap_or(path);
    if password_change_allowed_path(method, path) {
        return true;
    }
    matches!(
        (method, path),
        ("GET", "/api/v1/auth/mfa")
            | ("POST", "/api/v1/auth/mfa/totp/setup")
            | ("POST", "/api/v1/auth/mfa/totp/confirm")
    )
}

fn mfa_enrollment_blocks(user: &AuthUser) -> bool {
    // Personal / CI API tokens are not gated (automation); interactive sessions are.
    !matches!(user.via, AuthVia::ApiToken { .. } | AuthVia::CiToken { .. })
}

fn forbid_must_change_password() -> Response {
    problem_with_code(
        StatusCode::FORBIDDEN,
        "password_change_required",
        "Forbidden",
        "password change required before accessing this resource",
    )
}

fn forbid_mfa_enrollment() -> Response {
    problem_with_code(
        StatusCode::FORBIDDEN,
        "mfa_enrollment_required",
        "Forbidden",
        "mfa enrollment required before accessing this resource",
    )
}

fn block_if_must_change(user: &AuthUser, method: &str, path: &str) -> Option<Response> {
    if user.must_change_password() && !password_change_allowed_path(method, path) {
        Some(forbid_must_change_password())
    } else {
        None
    }
}

async fn block_if_mfa_enrollment(
    state: &AppState,
    user: &AuthUser,
    method: &str,
    path: &str,
) -> Option<Response> {
    if !mfa_enrollment_blocks(user) || mfa_enrollment_allowed_path(method, path) {
        return None;
    }
    match crate::settings::mfa_enrollment_required(&state.pool, &user.user).await {
        Ok(true) => Some(forbid_mfa_enrollment()),
        _ => None,
    }
}

/// Layer used by `routes::app_router`. Accepts JWT, session, or API token.
pub async fn bearer_middleware(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let method = req.method().as_str().to_string();
    let path = req.uri().path().to_string();
    let header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    // Treat missing Authorization and empty Bearer the same so Scalar Try it
    // with a blank token field (often `Authorization: Bearer ` — HTTP stacks
    // may trim to bare `Bearer`) still reaches the session-cookie / open-mode
    // path instead of 401 (demo bug D1).
    let bearer = header.as_deref().and_then(|h| {
        let rest = h
            .strip_prefix("Bearer")
            .or_else(|| h.strip_prefix("bearer"))?;
        // Require end-of-string or whitespace after the scheme word.
        if !(rest.is_empty() || rest.starts_with(char::is_whitespace)) {
            return None;
        }
        let token = rest.trim();
        if token.is_empty() {
            None
        } else {
            Some(token.to_string())
        }
    });
    let malformed_auth = header.is_some() && bearer.is_none() && {
        let h = header.as_deref().unwrap_or("").trim();
        let looks_bearer = h.eq_ignore_ascii_case("bearer")
            || h.to_ascii_lowercase().starts_with("bearer ")
            || h.to_ascii_lowercase().starts_with("bearer\t");
        // Empty Bearer → treat as absent. Non-Bearer Authorization stays an error.
        !looks_bearer
    };

    if malformed_auth {
        return unauthorized("expected Bearer token");
    }

    // Session cookie path: allow anonymous when auth not required.
    if bearer.is_none() {
        let jar = CookieJar::from_headers(req.headers());
        if let Some(cookie) = jar.get(SESSION_COOKIE) {
            match authenticate_session(&state.pool, cookie.value()).await {
                Ok(user) => {
                    // Cookie-only mutations need double-submit CSRF (security audit M2).
                    // Bearer / API-token auth is exempt (not automatically sent cross-site).
                    if is_unsafe_method(&method) && !csrf_double_submit_ok(req.headers()) {
                        return csrf_forbidden();
                    }
                    if let Some(resp) = block_if_must_change(&user, &method, &path) {
                        return resp;
                    }
                    if let Some(resp) =
                        block_if_mfa_enrollment(&state, &user, &method, &path).await
                    {
                        return resp;
                    }
                    req.extensions_mut().insert(AuthContext {
                        token_id: None,
                        user_id: Some(user.id()),
                    });
                    req.extensions_mut().insert(user);
                    return next.run(req).await;
                }
                Err(_) => {
                    if state.auth.required {
                        return unauthorized("invalid or expired session");
                    }
                }
            }
        } else if state.auth.required {
            return unauthorized("missing bearer token");
        }
        req.extensions_mut().insert(AuthContext {
            token_id: None,
            user_id: None,
        });
        return next.run(req).await;
    }

    let token = bearer.unwrap();

    match authenticate_bearer(&state.pool, &state.auth.jwt_secret, &token).await {
        Ok(user) => {
            if let Some(resp) = block_if_must_change(&user, &method, &path) {
                return resp;
            }
            if let Some(resp) = block_if_mfa_enrollment(&state, &user, &method, &path).await {
                return resp;
            }
            let token_id = match user.via {
                AuthVia::ApiToken { token_id, .. } => Some(token_id),
                AuthVia::CiToken { token_id, .. } => Some(token_id),
                _ => None,
            };
            let user_id = match &user.via {
                AuthVia::CiToken { .. } if user.id() == Uuid::nil() => None,
                _ => Some(user.id()),
            };
            req.extensions_mut()
                .insert(AuthContext { token_id, user_id });
            req.extensions_mut().insert(user);
            next.run(req).await
        }
        Err(AppError::Unauthorized(msg)) => {
            // Stale browser JWT (e.g. after an operator rotates VULYK_JWT_SECRET)
            // must not block a still-valid session cookie. Pure API clients with
            // only a bad Bearer still get 401 once the cookie path fails.
            let jar = CookieJar::from_headers(req.headers());
            if let Some(cookie) = jar.get(SESSION_COOKIE) {
                match authenticate_session(&state.pool, cookie.value()).await {
                    Ok(user) => {
                        if is_unsafe_method(&method) && !csrf_double_submit_ok(req.headers()) {
                            return csrf_forbidden();
                        }
                        if let Some(resp) = block_if_must_change(&user, &method, &path) {
                            return resp;
                        }
                        req.extensions_mut().insert(AuthContext {
                            token_id: None,
                            user_id: Some(user.id()),
                        });
                        req.extensions_mut().insert(user);
                        next.run(req).await
                    }
                    Err(_) => unauthorized(&msg),
                }
            } else {
                unauthorized(&msg)
            }
        }
        Err(e) => AppError::Internal(e.to_string()).into_response(),
    }
}

fn unauthorized(message: &str) -> Response {
    AppError::Unauthorized(message.into()).into_response()
}

async fn resolve_auth(parts: &mut Parts, state: &AppState) -> AppResult<AuthUser> {
    if let Some(user) = parts.extensions.get::<AuthUser>() {
        return Ok(user.clone());
    }
    if let Some(raw) = bearer_token(parts) {
        match authenticate_bearer(&state.pool, &state.auth.jwt_secret, &raw).await {
            Ok(user) => return Ok(user),
            Err(AppError::Unauthorized(_)) => {
                // Fall through to session cookie (same as bearer_middleware).
            }
            Err(other) => return Err(other),
        }
    }
    let jar = CookieJar::from_headers(&parts.headers);
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        return authenticate_session(&state.pool, cookie.value()).await;
    }
    Err(AppError::Unauthorized("missing credentials".into()))
}

fn bearer_token(parts: &Parts) -> Option<String> {
    let value = parts.headers.get(AUTHORIZATION)?.to_str().ok()?;
    let rest = value
        .strip_prefix("Bearer")
        .or_else(|| value.strip_prefix("bearer"))?;
    if !(rest.is_empty() || rest.starts_with(char::is_whitespace)) {
        return None;
    }
    let token = rest.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

async fn authenticate_bearer(pool: &PgPool, jwt_secret: &str, token: &str) -> AppResult<AuthUser> {
    if token.starts_with("vulyk_ci_") {
        return authenticate_ci_token(pool, token).await;
    }
    if token.starts_with("vulyk_at_") || token.starts_with("vulk_") {
        return authenticate_api_token(pool, token).await;
    }
    if token.starts_with("vulyk_s_") {
        return authenticate_session(pool, token).await;
    }

    // Try JWT first; fall back to API token hash for opaque secrets.
    match decode_jwt(token, jwt_secret) {
        Ok(claims) => {
            let user_id: Uuid = claims
                .sub
                .parse()
                .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;
            let user = load_active_user(pool, user_id).await?;
            Ok(AuthUser {
                user,
                via: AuthVia::Jwt,
            })
        }
        Err(_) => authenticate_api_token(pool, token).await,
    }
}

async fn authenticate_session(pool: &PgPool, raw_token: &str) -> AppResult<AuthUser> {
    let token_hash = hash_secret(raw_token);
    let row = sqlx::query_as::<_, (Uuid, Uuid)>(
        r#"SELECT id, user_id FROM sessions
           WHERE token_hash = $1 AND expires_at > NOW()"#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or expired session".into()))?;

    let (session_id, user_id) = row;
    sqlx::query("UPDATE sessions SET last_seen_at = NOW() WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await?;

    let user = load_active_user(pool, user_id).await?;
    Ok(AuthUser {
        user,
        via: AuthVia::Session,
    })
}

async fn authenticate_ci_token(pool: &PgPool, raw_token: &str) -> AppResult<AuthUser> {
    let token_hash = hash_secret(raw_token);
    let row = sqlx::query_as::<_, (Uuid, Uuid)>(
        r#"SELECT id, project_id FROM project_ci_tokens
           WHERE token_hash = $1 AND revoked_at IS NULL"#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or revoked CI token".into()))?;

    let (token_id, project_id) = row;
    sqlx::query("UPDATE project_ci_tokens SET last_used_at = NOW() WHERE id = $1")
        .bind(token_id)
        .execute(pool)
        .await?;

    Ok(AuthUser {
        user: User {
            id: Uuid::nil(),
            email: "ci-token@vulyk.local".into(),
            display_name: "CI token".into(),
            password_hash: None,
            is_system_admin: false,
            must_change_password: false,
            locale: None,
            timezone: None,
            preferences: serde_json::json!({}),
            disabled_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        },
        via: AuthVia::CiToken {
            token_id,
            project_id,
        },
    })
}

async fn authenticate_api_token(pool: &PgPool, raw_token: &str) -> AppResult<AuthUser> {
    let token_hash = hash_secret(raw_token);
    let row = sqlx::query_as::<_, (Uuid, Option<Uuid>, Option<Uuid>, Vec<String>)>(
        r#"SELECT id, user_id, project_id, permissions FROM api_tokens
           WHERE token_hash = $1
             AND revoked_at IS NULL
             AND (expires_at IS NULL OR expires_at > NOW())"#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or revoked API token".into()))?;

    let (token_id, user_id, project_id, permission_strs) = row;
    sqlx::query("UPDATE api_tokens SET last_used_at = NOW() WHERE id = $1")
        .bind(token_id)
        .execute(pool)
        .await?;

    // Reject legacy headless tokens (null user_id). They previously synthesized a
    // system-admin principal and bypassed RBAC — that is no longer allowed.
    let user_id = user_id.ok_or_else(|| {
        AppError::Unauthorized(
            "API token is not bound to a user; revoke it and create a new personal token".into(),
        )
    })?;

    let project_id = project_id.ok_or_else(|| {
        AppError::Unauthorized(
            "API token is not scoped to a project; revoke it and create a new scoped token".into(),
        )
    })?;

    let permissions: Vec<Permission> = permission_strs
        .iter()
        .map(|s| s.parse::<Permission>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| AppError::Unauthorized(format!("API token has invalid permissions: {e}")))?;
    if permissions.is_empty() {
        return Err(AppError::Unauthorized(
            "API token has no permissions; revoke it and create a new scoped token".into(),
        ));
    }
    if permissions.iter().any(|p| p.is_system_only()) {
        return Err(AppError::Unauthorized(
            "API token must not include system-only permissions".into(),
        ));
    }

    let user = load_active_user(pool, user_id).await?;
    Ok(AuthUser {
        user,
        via: AuthVia::ApiToken {
            token_id,
            project_id,
            permissions,
        },
    })
}

async fn load_active_user(pool: &PgPool, user_id: Uuid) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"SELECT id, email, display_name, password_hash, is_system_admin,
                  must_change_password, locale, timezone, preferences,
                  disabled_at, created_at, updated_at
           FROM users WHERE id = $1"#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("user not found".into()))?;

    if user.disabled_at.is_some() {
        return Err(AppError::Forbidden("user account is disabled".into()));
    }
    Ok(user)
}

/// Helper used by routes to enforce project role when auth is active.
/// Prefer [`require_permission`] for the new matrix.
pub async fn require_project_role(
    pool: &PgPool,
    auth: &Option<AuthUser>,
    auth_required: bool,
    project_id: Uuid,
    min_role: super::ProjectRole,
) -> AppResult<()> {
    // Map legacy "at least role" to a representative permission for compatibility.
    let permission = match min_role {
        super::ProjectRole::Viewer => Permission::ViewProject,
        super::ProjectRole::Developer => Permission::ExecuteRuns,
        super::ProjectRole::TestAutomationEngineer => Permission::CreateEditCases,
        super::ProjectRole::TestArchitect => Permission::ManagePlans,
        super::ProjectRole::Admin => Permission::DeleteProject,
    };
    require_permission(pool, auth, auth_required, project_id, permission).await
}

/// Enforce a fine-grained project permission.
pub async fn require_permission(
    pool: &PgPool,
    auth: &Option<AuthUser>,
    auth_required: bool,
    project_id: Uuid,
    permission: Permission,
) -> AppResult<()> {
    // Scoped personal API tokens: allowlist always applies (even for system-admin owners).
    if let Some(user) = auth {
        if let AuthVia::ApiToken {
            project_id: token_project,
            permissions,
            ..
        } = &user.via
        {
            if permission.is_system_only() {
                return Err(AppError::Forbidden(format!(
                    "API token cannot grant system permission: {}",
                    permission.as_str()
                )));
            }
            if *token_project != project_id {
                return Err(AppError::Forbidden(
                    "API token is not scoped to this project".into(),
                ));
            }
            if !permissions.contains(&permission) {
                return Err(AppError::Forbidden(format!(
                    "API token missing permission: {}",
                    permission.as_str()
                )));
            }
            // Still intersect with the owner's membership (sysadmin owners already cleared
            // the allowlist above and may act within that project).
            if user.is_system_admin() {
                return Ok(());
            }
            let role = sqlx::query_scalar::<_, super::ProjectRole>(
                r#"SELECT role FROM memberships
                   WHERE project_id = $1 AND user_id = $2"#,
            )
            .bind(project_id)
            .bind(user.id())
            .fetch_optional(pool)
            .await?;
            return match role {
                Some(r) if r.allows(permission) => Ok(()),
                Some(_) => Err(AppError::Forbidden(format!(
                    "missing permission: {}",
                    permission.as_str()
                ))),
                None => Err(AppError::Forbidden("not a member of this project".into())),
            };
        }
    }

    if permission.is_system_only() {
        return match auth {
            Some(user) if user.bypasses_as_system_admin() => Ok(()),
            Some(_) => Err(AppError::Forbidden(format!(
                "requires system admin ({})",
                permission.as_str()
            ))),
            None if auth_required => Err(AppError::Unauthorized("authentication required".into())),
            None => Ok(()),
        };
    }

    match auth {
        Some(user) if user.bypasses_as_system_admin() => Ok(()),
        Some(user) => {
            // Project CI tokens: least privilege — upload results + view their project only.
            // ExecuteRuns / manage / mutate APIs are not granted (use a user token instead).
            if let AuthVia::CiToken {
                project_id: token_project,
                ..
            } = &user.via
            {
                if *token_project != project_id {
                    return Err(AppError::Forbidden(
                        "CI token is not scoped to this project".into(),
                    ));
                }
                return match permission {
                    Permission::UploadResults | Permission::ViewProject => Ok(()),
                    _ => Err(AppError::Forbidden(format!(
                        "CI token missing permission: {}",
                        permission.as_str()
                    ))),
                };
            }

            let role = sqlx::query_scalar::<_, super::ProjectRole>(
                r#"SELECT role FROM memberships
                   WHERE project_id = $1 AND user_id = $2"#,
            )
            .bind(project_id)
            .bind(user.id())
            .fetch_optional(pool)
            .await?;

            match role {
                Some(r) if r.allows(permission) => Ok(()),
                Some(_) => Err(AppError::Forbidden(format!(
                    "missing permission: {}",
                    permission.as_str()
                ))),
                None => Err(AppError::Forbidden("not a member of this project".into())),
            }
        }
        None if auth_required => Err(AppError::Unauthorized("authentication required".into())),
        None => Ok(()),
    }
}

/// Load the caller's project role (if any).
pub async fn project_role_for(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> AppResult<Option<super::ProjectRole>> {
    let role = sqlx::query_scalar::<_, super::ProjectRole>(
        r#"SELECT role FROM memberships
           WHERE project_id = $1 AND user_id = $2"#,
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(role)
}

pub fn session_cookie_name() -> &'static str {
    SESSION_COOKIE
}

pub fn csrf_cookie_name() -> &'static str {
    CSRF_COOKIE
}

pub fn csrf_header_name() -> &'static str {
    CSRF_HEADER
}

fn is_unsafe_method(method: &str) -> bool {
    matches!(
        method.to_ascii_uppercase().as_str(),
        "POST" | "PUT" | "PATCH" | "DELETE"
    )
}

/// Double-submit: `vulyk_csrf` cookie value must equal `X-Vulyk-Csrf` header.
pub fn csrf_double_submit_ok(headers: &axum::http::HeaderMap) -> bool {
    let jar = CookieJar::from_headers(headers);
    let Some(cookie) = jar.get(CSRF_COOKIE) else {
        return false;
    };
    let cookie_val = cookie.value();
    if cookie_val.is_empty() {
        return false;
    }
    let Some(header_val) = headers.get(CSRF_HEADER).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    // Length check first; equality is fine for random session secrets.
    cookie_val.len() == header_val.len() && cookie_val == header_val
}

fn csrf_forbidden() -> Response {
    problem_with_code(
        StatusCode::FORBIDDEN,
        "csrf_rejected",
        "Forbidden",
        "CSRF validation failed for cookie session; send X-Vulyk-Csrf matching vulyk_csrf cookie, or use a Bearer token",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csrf_double_submit_requires_matching_header() {
        let mut headers = axum::http::HeaderMap::new();
        assert!(!csrf_double_submit_ok(&headers));
        headers.insert(
            axum::http::header::COOKIE,
            "vulyk_csrf=secret-token".parse().unwrap(),
        );
        assert!(!csrf_double_submit_ok(&headers));
        headers.insert(CSRF_HEADER, "wrong".parse().unwrap());
        assert!(!csrf_double_submit_ok(&headers));
        headers.insert(CSRF_HEADER, "secret-token".parse().unwrap());
        assert!(csrf_double_submit_ok(&headers));
    }

    #[test]
    fn production_like_detects_env_and_https_base() {
        assert!(!production_like_deployment(None, None));
        assert!(!production_like_deployment(
            Some("development"),
            Some("http://localhost:8080")
        ));
        assert!(!production_like_deployment(
            Some("staging"),
            Some("http://app.example")
        ));
        assert!(production_like_deployment(Some("production"), None));
        assert!(production_like_deployment(Some("PROD"), None));
        assert!(production_like_deployment(
            None,
            Some("https://vulyk.example")
        ));
        assert!(production_like_deployment(
            Some("production"),
            Some("https://vulyk.example")
        ));
    }

    #[test]
    fn resolve_auth_keeps_local_open_by_default() {
        assert!(!resolve_auth_required(None, false));
        assert!(!resolve_auth_required(Some(false), false));
        assert!(resolve_auth_required(Some(true), false));
    }

    #[test]
    fn resolve_auth_fail_closed_under_production_markers() {
        assert!(resolve_auth_required(None, true));
        assert!(resolve_auth_required(Some(true), true));
    }

    #[test]
    #[should_panic(expected = "refusing to start with auth disabled")]
    fn resolve_auth_panics_when_explicitly_disabled_in_production() {
        let _ = resolve_auth_required(Some(false), true);
    }
}
