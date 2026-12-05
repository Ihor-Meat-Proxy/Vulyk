use axum::{extract::State, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::{role_matrix, RequireSystemAdmin, RoleMatrixRow};
use crate::error::AppResult;
use crate::routes::AppState;
use crate::services::audit;
use crate::settings::{self, InstanceSettings};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/admin/settings",
        get(get_settings).put(put_settings),
    )
}

/// Public role matrix (no admin required).
pub fn public_router() -> Router<AppState> {
    Router::new().route("/api/v1/roles/matrix", get(get_role_matrix))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateInstanceSettings {
    pub instance_name: Option<String>,
    pub base_url: Option<String>,
    pub default_locale: Option<String>,
    pub default_timezone: Option<String>,
    pub default_theme: Option<String>,
    pub registration_mode: Option<crate::settings::RegistrationMode>,
    pub default_role: Option<crate::auth::ProjectRole>,
    pub allowed_email_domains: Option<Vec<String>>,
    pub ci_allow_private_urls: Option<bool>,
    pub ci_url_allowlist: Option<Vec<String>>,
    pub mfa_required_roles: Option<Vec<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RoleMatrixResponse {
    pub roles: Vec<RoleMatrixRow>,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/settings",
    tag = "admin",
    responses(
        (status = 200, description = "Instance settings", body = InstanceSettings),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_settings(
    State(state): State<AppState>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
) -> AppResult<Json<InstanceSettings>> {
    Ok(Json(settings::load_settings(&state.pool).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/settings",
    tag = "admin",
    request_body = UpdateInstanceSettings,
    responses(
        (status = 200, description = "Updated settings", body = InstanceSettings),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn put_settings(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Json(body): Json<UpdateInstanceSettings>,
) -> AppResult<Json<InstanceSettings>> {
    let mut current = settings::load_settings(&state.pool).await?;
    let mut changed = serde_json::Map::new();
    if let Some(v) = body.instance_name.filter(|s| !s.trim().is_empty()) {
        current.instance_name = v;
        changed.insert("instance_name".into(), serde_json::json!(true));
    }
    if let Some(v) = body.base_url {
        current.base_url = v;
        changed.insert("base_url".into(), serde_json::json!(true));
    }
    if let Some(v) = body.default_locale.filter(|s| !s.is_empty()) {
        current.default_locale = v;
        changed.insert("default_locale".into(), serde_json::json!(true));
    }
    if let Some(v) = body.default_timezone.filter(|s| !s.is_empty()) {
        current.default_timezone = v;
        changed.insert("default_timezone".into(), serde_json::json!(true));
    }
    if let Some(v) = body.default_theme.filter(|s| !s.is_empty()) {
        current.default_theme = crate::models::preferences::validate_theme(&v)
            .map_err(crate::error::AppError::BadRequest)?;
        changed.insert("default_theme".into(), serde_json::json!(true));
    }
    if let Some(v) = body.registration_mode {
        current.registration_mode = v;
        changed.insert("registration_mode".into(), serde_json::json!(true));
    }
    if let Some(v) = body.default_role {
        current.default_role = v;
        changed.insert("default_role".into(), serde_json::json!(true));
    }
    if let Some(v) = body.allowed_email_domains {
        current.allowed_email_domains = v;
        changed.insert("allowed_email_domains".into(), serde_json::json!(true));
    }
    if let Some(v) = body.ci_allow_private_urls {
        current.ci_allow_private_urls = v;
        changed.insert("ci_allow_private_urls".into(), serde_json::json!(true));
    }
    if let Some(v) = body.ci_url_allowlist {
        current.ci_url_allowlist = v
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        changed.insert("ci_url_allowlist".into(), serde_json::json!(true));
    }
    if let Some(v) = body.mfa_required_roles {
        current.mfa_required_roles = normalize_mfa_required_roles(v)?;
        changed.insert("mfa_required_roles".into(), serde_json::json!(true));
    }
    // Never allow clearing setup_completed via this endpoint.
    settings::save_settings(&state.pool, &current).await?;
    audit::record_audit(
        &state.pool,
        Some(admin.id()),
        "settings.update",
        Some("instance_settings"),
        None,
        serde_json::json!({ "fields": changed }),
    )
    .await?;
    // Re-load so env overrides (if any) are reflected in the response.
    Ok(Json(settings::load_settings(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/api/v1/roles/matrix",
    tag = "auth",
    responses((status = 200, description = "Role permission matrix", body = RoleMatrixResponse))
)]
pub async fn get_role_matrix() -> AppResult<Json<RoleMatrixResponse>> {
    Ok(Json(RoleMatrixResponse {
        roles: role_matrix(),
    }))
}

fn normalize_mfa_required_roles(raw: Vec<String>) -> AppResult<Vec<String>> {
    let mut out = Vec::new();
    for entry in raw {
        let key = entry.trim().to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        if key == "system_admin" {
            out.push(key);
            continue;
        }
        if key.parse::<crate::auth::ProjectRole>().is_err() {
            return Err(crate::error::AppError::BadRequest(format!(
                "invalid mfa_required_roles entry: {entry}"
            )));
        }
        out.push(key);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::normalize_mfa_required_roles;

    #[test]
    fn accepts_roles_and_system_admin() {
        let roles = normalize_mfa_required_roles(vec![
            " Admin ".into(),
            "system_admin".into(),
            "viewer".into(),
            "admin".into(),
        ])
        .expect("ok");
        assert_eq!(roles, vec!["admin", "system_admin", "viewer"]);
    }

    #[test]
    fn rejects_unknown_role() {
        assert!(normalize_mfa_required_roles(vec!["nope".into()]).is_err());
    }
}
