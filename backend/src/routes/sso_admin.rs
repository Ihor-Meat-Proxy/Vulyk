use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::auth::RequireSystemAdmin;
use crate::error::AppResult;
use crate::routes::AppState;
use crate::services::audit;
use crate::sso::{self, SsoProviderAdmin, UpdateSsoProviderRequest};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/sso/providers", get(list_providers))
        .route(
            "/api/v1/admin/sso/providers/{id}",
            axum::routing::put(update_provider).patch(patch_provider),
        )
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/sso/providers",
    tag = "admin",
    responses(
        (status = 200, description = "SSO providers", body = [SsoProviderAdmin]),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_providers(
    State(state): State<AppState>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
) -> AppResult<Json<Vec<SsoProviderAdmin>>> {
    let rows = sso::list_providers(&state.pool).await?;
    Ok(Json(rows.iter().map(SsoProviderAdmin::from).collect()))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/sso/providers/{id}",
    tag = "admin",
    params(("id" = Uuid, Path, description = "Provider id")),
    request_body = UpdateSsoProviderRequest,
    responses(
        (status = 200, description = "Updated provider", body = SsoProviderAdmin),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_provider(
    State(state): State<AppState>,
    RequireSystemAdmin(admin): RequireSystemAdmin,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateSsoProviderRequest>,
) -> AppResult<Json<SsoProviderAdmin>> {
    let updated = sso::update_provider(&state.pool, &state.secrets, id, body).await?;
    let public = SsoProviderAdmin::from(&updated);
    audit::record_audit_resource(
        &state.pool,
        Some(admin.id()),
        "sso.provider.update",
        "sso_provider",
        &id.to_string(),
        serde_json::json!({
            "provider_key": public.provider_key,
            "enabled": public.enabled,
            "display_name": public.display_name,
        }),
    )
    .await?;
    Ok(Json(public))
}

/// PATCH is retained as a compatibility alias and is documented separately so
/// the OpenAPI contract exactly matches the Axum method table.
#[utoipa::path(
    patch,
    path = "/api/v1/admin/sso/providers/{id}",
    tag = "admin",
    params(("id" = Uuid, Path, description = "Provider id")),
    request_body = UpdateSsoProviderRequest,
    responses(
        (status = 200, description = "Updated provider", body = SsoProviderAdmin),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Not found")
    ),
    security(("bearer_auth" = []))
)]
pub async fn patch_provider(
    state: State<AppState>,
    admin: RequireSystemAdmin,
    id: Path<Uuid>,
    body: Json<UpdateSsoProviderRequest>,
) -> AppResult<Json<SsoProviderAdmin>> {
    update_provider(state, admin, id, body).await
}
