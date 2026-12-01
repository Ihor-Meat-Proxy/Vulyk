//! Admin audit-event list API (`GET /api/v1/admin/audit-events`).

use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::auth::RequireSystemAdmin;
use crate::error::AppResult;
use crate::models::{AuditEvent, Page, PageQuery};
use crate::routes::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/admin/audit-events", get(list_audit_events))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListAuditEventsQuery {
    /// Exact action match (e.g. `instance.rollback`, `user.create`).
    pub action: Option<String>,
    /// Filter by acting user id.
    pub actor_user_id: Option<Uuid>,
    /// Filter by resource_type (exact).
    pub resource_type: Option<String>,
    /// Filter by resource_id (exact; typically used with resource_type).
    pub resource_id: Option<String>,
    /// Inclusive lower bound on `created_at` (alias: `from`).
    pub since: Option<DateTime<Utc>>,
    /// Inclusive upper bound on `created_at` (alias: `to`).
    pub until: Option<DateTime<Utc>>,
    /// Alias for `since`.
    pub from: Option<DateTime<Utc>>,
    /// Alias for `until`.
    pub to: Option<DateTime<Utc>>,
    /// Max rows (default 50, max 500).
    pub limit: Option<i64>,
    /// Rows to skip (default 0).
    pub offset: Option<i64>,
}

impl ListAuditEventsQuery {
    fn page(&self) -> PageQuery {
        PageQuery {
            limit: self.limit,
            offset: self.offset,
        }
    }

    fn since_bound(&self) -> Option<DateTime<Utc>> {
        self.since.or(self.from)
    }

    fn until_bound(&self) -> Option<DateTime<Utc>> {
        self.until.or(self.to)
    }

    fn action_filter(&self) -> Option<String> {
        self.action
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    fn resource_type_filter(&self) -> Option<String> {
        self.resource_type
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    fn resource_id_filter(&self) -> Option<String> {
        self.resource_id
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }
}

const AUDIT_COLS: &str =
    "id, actor_user_id, action, resource_type, resource_id, details, created_at";

#[utoipa::path(
    get,
    path = "/api/v1/admin/audit-events",
    tag = "admin",
    params(ListAuditEventsQuery),
    responses(
        (status = 200, description = "Paginated audit events (newest first)", body = Page<AuditEvent>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_audit_events(
    State(state): State<AppState>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Query(query): Query<ListAuditEventsQuery>,
) -> AppResult<Json<Page<AuditEvent>>> {
    let page = query.page();
    let limit = page.limit();
    let offset = page.offset();
    let action = query.action_filter();
    let resource_type = query.resource_type_filter();
    let resource_id = query.resource_id_filter();
    let since = query.since_bound();
    let until = query.until_bound();

    let total: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM audit_events
           WHERE ($1::text IS NULL OR action = $1)
             AND ($2::uuid IS NULL OR actor_user_id = $2)
             AND ($3::text IS NULL OR resource_type = $3)
             AND ($4::text IS NULL OR resource_id = $4)
             AND ($5::timestamptz IS NULL OR created_at >= $5)
             AND ($6::timestamptz IS NULL OR created_at <= $6)"#,
    )
    .bind(action.as_deref())
    .bind(query.actor_user_id)
    .bind(resource_type.as_deref())
    .bind(resource_id.as_deref())
    .bind(since)
    .bind(until)
    .fetch_one(&state.pool)
    .await?;

    let items = sqlx::query_as::<_, AuditEvent>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {AUDIT_COLS} FROM audit_events
           WHERE ($1::text IS NULL OR action = $1)
             AND ($2::uuid IS NULL OR actor_user_id = $2)
             AND ($3::text IS NULL OR resource_type = $3)
             AND ($4::text IS NULL OR resource_id = $4)
             AND ($5::timestamptz IS NULL OR created_at >= $5)
             AND ($6::timestamptz IS NULL OR created_at <= $6)
           ORDER BY created_at DESC, id DESC
           LIMIT $7 OFFSET $8"#
    )))
    .bind(action.as_deref())
    .bind(query.actor_user_id)
    .bind(resource_type.as_deref())
    .bind(resource_id.as_deref())
    .bind(since)
    .bind(until)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(Page::new(items, total, limit, offset)))
}
