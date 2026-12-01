use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;
use utoipa::ToSchema;

use crate::db;
use crate::routes::AppState;

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
    /// Semver from the API crate (`CARGO_PKG_VERSION`).
    pub version: &'static str,
}

#[derive(Serialize, ToSchema)]
pub struct ReadyResponse {
    pub status: &'static str,
    pub database: &'static str,
    pub version: &'static str,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "system",
    responses((status = 200, description = "Liveness probe", body = HealthResponse))
)]
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: db::crate_version(),
    })
}

#[utoipa::path(
    get,
    path = "/ready",
    tag = "system",
    responses(
        (status = 200, description = "Readiness probe", body = ReadyResponse),
        (status = 503, description = "Database unavailable")
    )
)]
pub async fn ready(State(state): State<AppState>) -> Result<Json<ReadyResponse>, StatusCode> {
    // Map DB failures to 503 specifically for readiness probes. Generic
    // `AppError::Db` is 500 elsewhere; probes must not report "ready" as 500.
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => Ok(Json(ReadyResponse {
            status: "ok",
            database: "up",
            version: db::crate_version(),
        })),
        Err(error) => {
            tracing::warn!(error = %error, "readiness database ping failed");
            Err(StatusCode::SERVICE_UNAVAILABLE)
        }
    }
}
