use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::{hash_password_async, RequireSystemAdmin};
use crate::error::{AppError, AppResult};
use crate::models::{CreateUserRequest, UpdateUserRequest, User, UserPublic};
use crate::routes::AppState;
use crate::services::audit;

const USER_COLUMNS: &str = r#"id, email, display_name, password_hash, is_system_admin,
                  must_change_password, locale, timezone, preferences,
                  disabled_at, created_at, updated_at"#;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/users", get(list_users).post(create_user))
        .route(
            "/api/v1/users/{id}",
            get(get_user).put(update_user).delete(delete_user),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/users",
    tag = "users",
    responses(
        (status = 200, description = "List users", body = [UserPublic]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_users(
    State(state): State<AppState>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
) -> AppResult<Json<Vec<UserPublic>>> {
    let users = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS} FROM users ORDER BY email"
    )))
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(users.into_iter().map(UserPublic::from).collect()))
}

#[utoipa::path(
    post,
    path = "/api/v1/users",
    tag = "users",
    request_body = CreateUserRequest,
    responses(
        (status = 200, description = "Created user", body = UserPublic),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_user(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Json(body): Json<CreateUserRequest>,
) -> AppResult<Json<UserPublic>> {
    let email = body.email.trim().to_lowercase();
    if !email.contains('@') {
        return Err(AppError::BadRequest("valid email is required".into()));
    }
    state.password_policy.validate(&body.password)?;
    let display_name = body.display_name.trim();
    if display_name.is_empty() {
        return Err(AppError::BadRequest("display_name is required".into()));
    }

    let password_hash = hash_password_async(body.password.clone()).await?;
    let user = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, $4)
           RETURNING {USER_COLUMNS}"#
    )))
    .bind(&email)
    .bind(display_name)
    .bind(&password_hash)
    .bind(body.is_system_admin)
    .fetch_one(&state.pool)
    .await?;

    audit::record_audit_resource(
        &state.pool,
        Some(admin.id()),
        "user.create",
        "user",
        &user.id.to_string(),
        serde_json::json!({
            "email": user.email,
            "is_system_admin": user.is_system_admin,
        }),
    )
    .await?;

    Ok(Json(UserPublic::from(user)))
}

#[utoipa::path(
    get,
    path = "/api/v1/users/{id}",
    tag = "users",
    params(("id" = Uuid, Path, description = "User id")),
    responses(
        (status = 200, description = "User", body = UserPublic),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "User not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_user(
    State(state): State<AppState>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserPublic>> {
    let user = load_user(&state, id).await?;
    Ok(Json(UserPublic::from(user)))
}

#[utoipa::path(
    put,
    path = "/api/v1/users/{id}",
    tag = "users",
    params(("id" = Uuid, Path, description = "User id")),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "Updated user", body = UserPublic),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "User not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_user(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateUserRequest>,
) -> AppResult<Json<UserPublic>> {
    let existing = load_user(&state, id).await?;
    let mut preferences = existing.preferences_typed();
    if let Some(patch) = body.preferences.as_ref() {
        preferences
            .merge_update(patch)
            .map_err(AppError::BadRequest)?;
    }
    let preferences_value = preferences.to_value();

    let prev_is_system_admin = existing.is_system_admin;
    let prev_disabled = existing.disabled_at.is_some();
    let display_name = body
        .display_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.display_name);
    let is_system_admin = body.is_system_admin.unwrap_or(existing.is_system_admin);
    let disabled_at = match body.disabled {
        Some(true) => Some(existing.disabled_at.unwrap_or_else(chrono::Utc::now)),
        Some(false) => None,
        None => existing.disabled_at,
    };
    let locale = body.locale.or(existing.locale);
    let timezone = body.timezone.or(existing.timezone);
    let password_changed = body.password.is_some();
    let password_hash = if let Some(password) = body.password {
        state.password_policy.validate(&password)?;
        Some(hash_password_async(password).await?)
    } else {
        existing.password_hash
    };
    let becoming_disabled = matches!(body.disabled, Some(true));

    let user = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE users
           SET display_name = $2,
               password_hash = $3,
               is_system_admin = $4,
               disabled_at = $5,
               locale = $6,
               timezone = $7,
               preferences = $8,
               updated_at = NOW()
           WHERE id = $1
           RETURNING {USER_COLUMNS}"#
    )))
    .bind(id)
    .bind(display_name)
    .bind(password_hash)
    .bind(is_system_admin)
    .bind(disabled_at)
    .bind(locale)
    .bind(timezone)
    .bind(preferences_value)
    .fetch_one(&state.pool)
    .await?;

    if password_changed || becoming_disabled {
        sqlx::query("DELETE FROM sessions WHERE user_id = $1")
            .bind(id)
            .execute(&state.pool)
            .await?;
    }

    audit::record_audit_resource(
        &state.pool,
        Some(admin.id()),
        "user.update",
        "user",
        &user.id.to_string(),
        serde_json::json!({
            "email": user.email,
            "is_system_admin": user.is_system_admin,
            "is_system_admin_changed": user.is_system_admin != prev_is_system_admin,
            "disabled": user.disabled_at.is_some(),
            "disabled_changed": user.disabled_at.is_some() != prev_disabled,
            "password_changed": password_changed,
        }),
    )
    .await?;

    Ok(Json(UserPublic::from(user)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/users/{id}",
    tag = "users",
    params(("id" = Uuid, Path, description = "User id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 400, description = "Cannot delete own account"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "User not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_user(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Path(id): Path<Uuid>,
) -> AppResult<axum::http::StatusCode> {
    if admin.id() == id {
        return Err(AppError::BadRequest(
            "cannot delete your own user account".into(),
        ));
    }
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("user".into()));
    }
    audit::record_audit_resource(
        &state.pool,
        Some(admin.id()),
        "user.delete",
        "user",
        &id.to_string(),
        serde_json::json!({}),
    )
    .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn load_user(state: &AppState, id: Uuid) -> AppResult<User> {
    sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS} FROM users WHERE id = $1"
    )))
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("user".into()))
}
