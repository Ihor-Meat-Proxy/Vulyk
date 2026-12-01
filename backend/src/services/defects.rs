//! Project defects / create-from-failure (#242).

use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::integrations::{self, DefectDraft, IntegrationConfig};
use crate::models::{
    CreateDefectRequest, Defect, DefectView, Integration, LinkDefectRequest, ListDefectsQuery,
    UpdateDefectRequest,
};
use crate::routes::AppState;
use crate::services::external_links::{self, ExternalLinkWrite};

const DEFECT_COLS: &str = "id, project_id, integration_id, result_id, case_id, external_key, external_url, title, status, metadata, created_at, updated_at";

fn config_from(integration: &Integration) -> IntegrationConfig {
    IntegrationConfig {
        base_url: integration.base_url.clone(),
        config: integration.config.clone(),
        secrets: integration.secrets.clone(),
    }
}

async fn load_integration(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    id: Uuid,
) -> AppResult<Integration> {
    sqlx::query_as::<_, Integration>(
        r#"SELECT id, project_id, kind, name, base_url, config, secrets, enabled,
                  created_at, updated_at
           FROM integrations WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("integration".into()))
}

async fn enrich_view(pool: &sqlx::PgPool, defect: Defect) -> AppResult<DefectView> {
    let row = sqlx::query(
        r#"SELECT
             c.key AS case_key,
             c.title AS case_title,
             i.name AS integration_name,
             i.kind AS integration_kind
           FROM (SELECT $1::uuid AS case_id, $2::uuid AS integration_id) x
           LEFT JOIN test_cases c ON c.id = x.case_id
           LEFT JOIN integrations i ON i.id = x.integration_id"#,
    )
    .bind(defect.case_id)
    .bind(defect.integration_id)
    .fetch_one(pool)
    .await?;

    Ok(DefectView {
        id: defect.id,
        project_id: defect.project_id,
        integration_id: defect.integration_id,
        result_id: defect.result_id,
        case_id: defect.case_id,
        external_key: defect.external_key,
        external_url: defect.external_url,
        title: defect.title,
        status: defect.status,
        metadata: defect.metadata,
        created_at: defect.created_at,
        updated_at: defect.updated_at,
        case_key: row.try_get("case_key").ok(),
        case_title: row.try_get("case_title").ok(),
        integration_name: row.try_get("integration_name").ok(),
        integration_kind: row.try_get("integration_kind").ok(),
    })
}

pub async fn list_defects(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    query: &ListDefectsQuery,
) -> AppResult<Vec<DefectView>> {
    let rows = sqlx::query(
        r#"SELECT d.id, d.project_id, d.integration_id, d.result_id, d.case_id,
                  d.external_key, d.external_url, d.title, d.status, d.metadata,
                  d.created_at, d.updated_at,
                  c.key AS case_key, c.title AS case_title,
                  i.name AS integration_name, i.kind AS integration_kind
           FROM defects d
           LEFT JOIN test_cases c ON c.id = d.case_id
           LEFT JOIN integrations i ON i.id = d.integration_id
           WHERE d.project_id = $1
             AND ($2::text IS NULL OR d.status = $2)
             AND ($3::uuid IS NULL OR d.case_id = $3)
             AND ($4::uuid IS NULL OR d.result_id = $4)
             AND ($5::uuid IS NULL OR d.integration_id = $5)
             AND (
               $6::text IS NULL OR $6 = '' OR
               d.title ILIKE '%' || $6 || '%' OR
               COALESCE(d.external_key, '') ILIKE '%' || $6 || '%'
             )
           ORDER BY d.created_at DESC
           LIMIT $7 OFFSET $8"#,
    )
    .bind(project_id)
    .bind(query.status.as_deref())
    .bind(query.case_id)
    .bind(query.result_id)
    .bind(query.integration_id)
    .bind(query.q.as_deref().unwrap_or(""))
    .bind(query.limit())
    .bind(query.offset())
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| DefectView {
            id: row.get("id"),
            project_id: row.get("project_id"),
            integration_id: row.get("integration_id"),
            result_id: row.get("result_id"),
            case_id: row.get("case_id"),
            external_key: row.get("external_key"),
            external_url: row.get("external_url"),
            title: row.get("title"),
            status: row.get("status"),
            metadata: row.get("metadata"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            case_key: row.try_get("case_key").ok(),
            case_title: row.try_get("case_title").ok(),
            integration_name: row.try_get("integration_name").ok(),
            integration_kind: row.try_get("integration_kind").ok(),
        })
        .collect())
}

pub async fn get_defect(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    defect_id: Uuid,
) -> AppResult<DefectView> {
    let defect = sqlx::query_as::<_, Defect>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {DEFECT_COLS} FROM defects WHERE project_id = $1 AND id = $2"#
    )))
    .bind(project_id)
    .bind(defect_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("defect".into()))?;
    enrich_view(pool, defect).await
}

pub async fn create_defect(
    state: &AppState,
    project_id: Uuid,
    body: &CreateDefectRequest,
) -> AppResult<DefectView> {
    if body.title.trim().is_empty() {
        return Err(AppError::BadRequest("title is required".into()));
    }
    let integration = load_integration(&state.pool, project_id, body.integration_id).await?;
    if !integration.enabled {
        return Err(AppError::BadRequest("integration is disabled".into()));
    }
    let adapter = integrations::adapter_for(&integration.kind)?;
    let cfg = config_from(&integration);

    let mut case_key = None;
    let mut result_status = None;
    let mut steps = body.steps_to_reproduce.clone();
    let mut case_id = body.case_id;

    if let Some(result_id) = body.result_id {
        #[derive(sqlx::FromRow)]
        struct ResultContextRow {
            status: String,
            case_id: Option<Uuid>,
            key: Option<String>,
            message: Option<String>,
        }
        let row: Option<ResultContextRow> = sqlx::query_as(
            r#"SELECT r.status, r.case_id, c.key, r.message
               FROM test_results r
               LEFT JOIN test_cases c ON c.id = r.case_id
               JOIN test_runs tr ON tr.id = r.run_id
               WHERE r.id = $1 AND tr.project_id = $2"#,
        )
        .bind(result_id)
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await?;
        let Some(ctx) = row else {
            return Err(AppError::BadRequest(
                "result_id does not belong to this project".into(),
            ));
        };
        result_status = Some(ctx.status);
        case_key = ctx.key;
        if case_id.is_none() {
            case_id = ctx.case_id;
        }
        if steps.is_empty() {
            steps = ctx.message.unwrap_or_default();
        }
    } else if let Some(cid) = case_id {
        let key: Option<(String,)> =
            sqlx::query_as("SELECT key FROM test_cases WHERE id = $1 AND project_id = $2")
                .bind(cid)
                .bind(project_id)
                .fetch_optional(&state.pool)
                .await?;
        if key.is_none() {
            return Err(AppError::BadRequest(
                "case_id does not belong to this project".into(),
            ));
        }
        case_key = key.map(|k| k.0);
    }

    let remote = adapter
        .create_defect(
            &cfg,
            DefectDraft {
                title: body.title.trim().to_string(),
                description: body.description.clone(),
                steps_to_reproduce: steps,
                case_key,
                result_status,
            },
        )
        .await?;

    let defect = sqlx::query_as::<_, Defect>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO defects
           (project_id, integration_id, result_id, case_id, external_key, external_url, title, status, metadata)
           VALUES ($1, $2, $3, $4, $5, $6, $7, 'open', $8)
           RETURNING {DEFECT_COLS}"#
    )))
    .bind(project_id)
    .bind(body.integration_id)
    .bind(body.result_id)
    .bind(case_id)
    .bind(&remote.external_key)
    .bind(&remote.url)
    .bind(body.title.trim())
    .bind(remote.raw)
    .fetch_one(&state.pool)
    .await
    .map_err(|err| match &err {
        sqlx::Error::Database(db)
            if db.constraint() == Some("defects_project_integration_external_key_uidx") =>
        {
            AppError::Conflict("a defect with this external key already exists".into())
        }
        _ => err.into(),
    })?;

    dual_write_defect_link(
        &state.pool,
        &defect,
        &integration.kind,
        Some(remote.external_id),
    )
    .await?;

    crate::services::outbound_webhooks::enqueue_event(
        &state.pool,
        project_id,
        crate::services::outbound_webhooks::EVENT_DEFECT_CREATED,
        json!({
            "id": defect.id,
            "title": defect.title,
            "external_key": defect.external_key,
            "external_url": defect.external_url,
            "status": defect.status,
            "integration_id": defect.integration_id,
            "case_id": defect.case_id,
            "result_id": defect.result_id,
        }),
    )
    .await;

    enrich_view(&state.pool, defect).await
}

pub async fn link_defect(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    body: &LinkDefectRequest,
) -> AppResult<DefectView> {
    if body.title.trim().is_empty() {
        return Err(AppError::BadRequest("title is required".into()));
    }
    let key = body
        .external_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let url = body.external_url.trim().to_string();
    if key.is_none() && url.is_empty() {
        return Err(AppError::BadRequest(
            "external_key or external_url is required".into(),
        ));
    }
    let mut provider = String::new();
    if let Some(integration_id) = body.integration_id {
        let integration = load_integration(pool, project_id, integration_id).await?;
        provider = integration.kind;
    }
    if let Some(case_id) = body.case_id {
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM test_cases WHERE id = $1 AND project_id = $2)",
        )
        .bind(case_id)
        .bind(project_id)
        .fetch_one(pool)
        .await?;
        if !ok {
            return Err(AppError::BadRequest(
                "case_id does not belong to this project".into(),
            ));
        }
    }
    if let Some(result_id) = body.result_id {
        let ok: bool = sqlx::query_scalar(
            r#"SELECT EXISTS(
                 SELECT 1 FROM test_results r
                 JOIN test_runs tr ON tr.id = r.run_id
                 WHERE r.id = $1 AND tr.project_id = $2
               )"#,
        )
        .bind(result_id)
        .bind(project_id)
        .fetch_one(pool)
        .await?;
        if !ok {
            return Err(AppError::BadRequest(
                "result_id does not belong to this project".into(),
            ));
        }
    }

    let status = body
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("open");

    let defect = sqlx::query_as::<_, Defect>(sqlx::AssertSqlSafe(format!(
        r#"INSERT INTO defects
           (project_id, integration_id, result_id, case_id, external_key, external_url, title, status, metadata)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
           RETURNING {DEFECT_COLS}"#
    )))
    .bind(project_id)
    .bind(body.integration_id)
    .bind(body.result_id)
    .bind(body.case_id)
    .bind(&key)
    .bind(&url)
    .bind(body.title.trim())
    .bind(status)
    .bind(json!({ "linked": true }))
    .fetch_one(pool)
    .await
    .map_err(|err| match &err {
        sqlx::Error::Database(db)
            if db.constraint() == Some("defects_project_integration_external_key_uidx") =>
        {
            AppError::Conflict("a defect with this external key already exists".into())
        }
        _ => err.into(),
    })?;

    dual_write_defect_link(pool, &defect, &provider, key.clone()).await?;

    crate::services::outbound_webhooks::enqueue_event(
        pool,
        project_id,
        crate::services::outbound_webhooks::EVENT_DEFECT_CREATED,
        json!({
            "id": defect.id,
            "title": defect.title,
            "external_key": defect.external_key,
            "external_url": defect.external_url,
            "status": defect.status,
            "integration_id": defect.integration_id,
            "case_id": defect.case_id,
            "result_id": defect.result_id,
            "linked": true,
        }),
    )
    .await;

    enrich_view(pool, defect).await
}

pub async fn update_defect(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    defect_id: Uuid,
    body: &UpdateDefectRequest,
) -> AppResult<DefectView> {
    let current = sqlx::query_as::<_, Defect>(sqlx::AssertSqlSafe(format!(
        r#"SELECT {DEFECT_COLS} FROM defects WHERE project_id = $1 AND id = $2"#
    )))
    .bind(project_id)
    .bind(defect_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("defect".into()))?;

    let title = body
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(current.title.as_str());
    let status = body
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(current.status.as_str());
    let metadata: Value = body.metadata.clone().unwrap_or(current.metadata);

    let defect = sqlx::query_as::<_, Defect>(sqlx::AssertSqlSafe(format!(
        r#"UPDATE defects
           SET title = $3, status = $4, metadata = $5, updated_at = NOW()
           WHERE project_id = $1 AND id = $2
           RETURNING {DEFECT_COLS}"#
    )))
    .bind(project_id)
    .bind(defect_id)
    .bind(title)
    .bind(status)
    .bind(metadata)
    .fetch_one(pool)
    .await?;

    external_links::sync_defect_link_fields(
        pool,
        project_id,
        defect_id,
        &defect.title,
        &defect.status,
        &defect.metadata,
    )
    .await?;

    enrich_view(pool, defect).await
}

async fn dual_write_defect_link(
    pool: &sqlx::PgPool,
    defect: &Defect,
    provider: &str,
    external_id: Option<String>,
) -> AppResult<()> {
    let external_id = external_id.or_else(|| defect.external_key.clone());
    external_links::upsert_entity_link(
        pool,
        &ExternalLinkWrite {
            project_id: defect.project_id,
            integration_id: defect.integration_id,
            entity_type: "defect",
            entity_id: defect.id,
            provider: provider.to_string(),
            external_id,
            external_key: defect.external_key.clone(),
            external_url: defect.external_url.clone(),
            title: defect.title.clone(),
            status: defect.status.clone(),
            metadata: defect.metadata.clone(),
        },
    )
    .await
}
