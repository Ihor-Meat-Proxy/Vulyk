//! Parameters and datasets / data-driven tests (#237).

use std::collections::HashMap;

use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{
    BindCaseDataset, CaseDatasetBinding, CreateDataset, CreateDatasetParameter, CreateDatasetRow,
    Dataset, DatasetDetail, DatasetParameter, DatasetRowView, DatasetSummary, UpdateDataset,
};

const NAME_UNIQUE: &str = "datasets_project_id_name_key";

fn map_name_conflict(err: sqlx::Error) -> AppError {
    match &err {
        sqlx::Error::Database(db) if db.constraint() == Some(NAME_UNIQUE) => {
            AppError::Conflict("a dataset with this name already exists".into())
        }
        _ => err.into(),
    }
}

fn normalize_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("name required".into()));
    }
    Ok(name.to_string())
}

fn normalize_param_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("parameter name required".into()));
    }
    Ok(name.to_string())
}

fn validate_parameters(parameters: &[CreateDatasetParameter]) -> AppResult<Vec<String>> {
    let mut names = Vec::with_capacity(parameters.len());
    let mut seen = std::collections::HashSet::new();
    for (idx, p) in parameters.iter().enumerate() {
        let name = normalize_param_name(&p.name)
            .map_err(|_| AppError::BadRequest(format!("parameter {} name required", idx + 1)))?;
        if !seen.insert(name.clone()) {
            return Err(AppError::BadRequest(format!(
                "duplicate parameter name: {name}"
            )));
        }
        names.push(name);
    }
    Ok(names)
}

/// Replace `{{param}}` placeholders using dataset row values (after call-to-test expansion).
pub fn interpolate_params(template: &str, values: &HashMap<String, String>) -> String {
    if values.is_empty() || !template.contains("{{") {
        return template.to_string();
    }
    let mut out = template.to_string();
    for (name, value) in values {
        let needle = format!("{{{{{name}}}}}");
        out = out.replace(&needle, value);
    }
    out
}

pub async fn list(pool: &sqlx::PgPool, project_id: Uuid) -> AppResult<Vec<DatasetSummary>> {
    let rows = sqlx::query_as::<_, DatasetSummary>(
        r#"SELECT d.id, d.project_id, d.name, d.description, d.created_at, d.updated_at,
                  (SELECT COUNT(*) FROM dataset_parameters p WHERE p.dataset_id = d.id) AS parameter_count,
                  (SELECT COUNT(*) FROM dataset_rows r WHERE r.dataset_id = d.id) AS row_count,
                  (SELECT COUNT(*) FROM case_datasets cd WHERE cd.dataset_id = d.id) AS usage_count
           FROM datasets d
           WHERE d.project_id = $1
           ORDER BY d.name"#,
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn fetch<'e, E>(executor: E, project_id: Uuid, id: Uuid) -> AppResult<Dataset>
where
    E: sqlx::PgExecutor<'e>,
{
    sqlx::query_as::<_, Dataset>(
        r#"SELECT id, project_id, name, description, created_at, updated_at
           FROM datasets WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(id)
    .fetch_optional(executor)
    .await?
    .ok_or_else(|| AppError::NotFound("dataset".into()))
}

pub async fn load_parameters<'e, E>(
    executor: E,
    dataset_id: Uuid,
) -> AppResult<Vec<DatasetParameter>>
where
    E: sqlx::PgExecutor<'e>,
{
    Ok(sqlx::query_as::<_, DatasetParameter>(
        r#"SELECT id, dataset_id, name, position
           FROM dataset_parameters WHERE dataset_id = $1 ORDER BY position"#,
    )
    .bind(dataset_id)
    .fetch_all(executor)
    .await?)
}

pub async fn load_rows(
    pool: &sqlx::PgPool,
    dataset_id: Uuid,
    parameters: &[DatasetParameter],
) -> AppResult<Vec<DatasetRowView>> {
    let rows: Vec<(Uuid, Uuid, i32, Option<String>)> = sqlx::query_as(
        r#"SELECT id, dataset_id, position, label
           FROM dataset_rows WHERE dataset_id = $1 ORDER BY position"#,
    )
    .bind(dataset_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for (id, ds_id, position, label) in rows {
        let value_rows: Vec<(Uuid, String)> = sqlx::query_as(
            r#"SELECT parameter_id, value FROM dataset_row_values WHERE row_id = $1"#,
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        let by_param: HashMap<Uuid, String> = value_rows.into_iter().collect();
        let mut values = HashMap::new();
        for p in parameters {
            values.insert(
                p.name.clone(),
                by_param.get(&p.id).cloned().unwrap_or_default(),
            );
        }
        out.push(DatasetRowView {
            id,
            dataset_id: ds_id,
            position,
            label,
            values,
        });
    }
    Ok(out)
}

async fn usage_count<'e, E>(executor: E, dataset_id: Uuid) -> AppResult<i64>
where
    E: sqlx::PgExecutor<'e>,
{
    Ok(
        sqlx::query_scalar("SELECT COUNT(*)::bigint FROM case_datasets WHERE dataset_id = $1")
            .bind(dataset_id)
            .fetch_one(executor)
            .await?,
    )
}

pub async fn get_detail(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    id: Uuid,
) -> AppResult<DatasetDetail> {
    let dataset = fetch(pool, project_id, id).await?;
    let parameters = load_parameters(pool, id).await?;
    let rows = load_rows(pool, id, &parameters).await?;
    let usage_count = usage_count(pool, id).await?;
    Ok(DatasetDetail {
        dataset,
        parameters,
        rows,
        usage_count,
    })
}

async fn replace_parameters_and_rows(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    dataset_id: Uuid,
    parameters: &[CreateDatasetParameter],
    rows: &[CreateDatasetRow],
) -> AppResult<()> {
    let param_names = validate_parameters(parameters)?;

    // Values reference parameters; wipe values → rows → parameters then rebuild.
    sqlx::query(
        r#"DELETE FROM dataset_row_values
           WHERE row_id IN (SELECT id FROM dataset_rows WHERE dataset_id = $1)"#,
    )
    .bind(dataset_id)
    .execute(&mut **tx)
    .await?;
    sqlx::query("DELETE FROM dataset_rows WHERE dataset_id = $1")
        .bind(dataset_id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("DELETE FROM dataset_parameters WHERE dataset_id = $1")
        .bind(dataset_id)
        .execute(&mut **tx)
        .await?;

    let mut param_ids: Vec<(String, Uuid)> = Vec::with_capacity(param_names.len());
    for (idx, name) in param_names.iter().enumerate() {
        let id: Uuid = sqlx::query_scalar(
            r#"INSERT INTO dataset_parameters (dataset_id, name, position)
               VALUES ($1, $2, $3) RETURNING id"#,
        )
        .bind(dataset_id)
        .bind(name)
        .bind(idx as i32)
        .fetch_one(&mut **tx)
        .await?;
        param_ids.push((name.clone(), id));
    }

    for (idx, row) in rows.iter().enumerate() {
        let row_id: Uuid = sqlx::query_scalar(
            r#"INSERT INTO dataset_rows (dataset_id, position, label)
               VALUES ($1, $2, $3) RETURNING id"#,
        )
        .bind(dataset_id)
        .bind(idx as i32)
        .bind(
            row.label
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
        )
        .fetch_one(&mut **tx)
        .await?;
        for (name, param_id) in &param_ids {
            let value = row.values.get(name).map(|s| s.as_str()).unwrap_or("");
            sqlx::query(
                r#"INSERT INTO dataset_row_values (row_id, parameter_id, value)
                   VALUES ($1, $2, $3)"#,
            )
            .bind(row_id)
            .bind(param_id)
            .bind(value)
            .execute(&mut **tx)
            .await?;
        }
    }
    Ok(())
}

pub async fn create(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    body: &CreateDataset,
) -> AppResult<DatasetDetail> {
    let name = normalize_name(&body.name)?;
    validate_parameters(&body.parameters)?;

    let mut tx = pool.begin().await?;
    let dataset = sqlx::query_as::<_, Dataset>(
        r#"INSERT INTO datasets (project_id, name, description)
           VALUES ($1, $2, $3)
           RETURNING id, project_id, name, description, created_at, updated_at"#,
    )
    .bind(project_id)
    .bind(&name)
    .bind(body.description.trim())
    .fetch_one(&mut *tx)
    .await
    .map_err(map_name_conflict)?;
    replace_parameters_and_rows(&mut tx, dataset.id, &body.parameters, &body.rows).await?;
    tx.commit().await?;

    get_detail(pool, project_id, dataset.id).await
}

pub async fn update(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    id: Uuid,
    body: &UpdateDataset,
) -> AppResult<DatasetDetail> {
    let mut tx = pool.begin().await?;
    let existing = fetch(&mut *tx, project_id, id).await?;
    let name = match body.name.as_deref() {
        Some(name) => normalize_name(name)?,
        None => existing.name,
    };
    let description = body
        .description
        .as_deref()
        .map(|d| d.trim().to_string())
        .unwrap_or(existing.description);

    if let Some(ref parameters) = body.parameters {
        validate_parameters(parameters)?;
    }

    sqlx::query(
        r#"UPDATE datasets SET name = $3, description = $4, updated_at = NOW()
           WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(id)
    .bind(&name)
    .bind(&description)
    .execute(&mut *tx)
    .await
    .map_err(map_name_conflict)?;

    if body.parameters.is_some() || body.rows.is_some() {
        let parameters = match &body.parameters {
            Some(p) => p.clone(),
            None => {
                let existing_params = load_parameters(&mut *tx, id).await?;
                existing_params
                    .into_iter()
                    .map(|p| CreateDatasetParameter { name: p.name })
                    .collect()
            }
        };
        let rows = match &body.rows {
            Some(r) => r.clone(),
            None => {
                // Keep existing row values; remap onto the parameter set we will write.
                let row_meta: Vec<(Uuid, Option<String>)> = sqlx::query_as(
                    r#"SELECT id, label FROM dataset_rows
                       WHERE dataset_id = $1 ORDER BY position"#,
                )
                .bind(id)
                .fetch_all(&mut *tx)
                .await?;
                let mut kept = Vec::with_capacity(row_meta.len());
                for (row_id, label) in row_meta {
                    let value_rows: Vec<(String, String)> = sqlx::query_as(
                        r#"SELECT p.name, v.value
                           FROM dataset_row_values v
                           INNER JOIN dataset_parameters p ON p.id = v.parameter_id
                           WHERE v.row_id = $1"#,
                    )
                    .bind(row_id)
                    .fetch_all(&mut *tx)
                    .await?;
                    let mut values: HashMap<String, String> = value_rows.into_iter().collect();
                    for p in &parameters {
                        values.entry(p.name.clone()).or_default();
                    }
                    kept.push(CreateDatasetRow { label, values });
                }
                kept
            }
        };
        replace_parameters_and_rows(&mut tx, id, &parameters, &rows).await?;
    }

    tx.commit().await?;
    get_detail(pool, project_id, id).await
}

pub async fn delete(pool: &sqlx::PgPool, project_id: Uuid, id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    fetch(&mut *tx, project_id, id).await?;
    let usage = usage_count(&mut *tx, id).await?;
    if usage > 0 {
        return Err(AppError::Conflict(format!(
            "dataset is in use by {usage} case(s)"
        )));
    }
    // Also block if plan overrides still reference it (usage_count is cases only).
    let plan_usage: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::bigint FROM test_plan_cases WHERE dataset_id = $1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    if plan_usage > 0 {
        return Err(AppError::Conflict(format!(
            "dataset is in use by {plan_usage} plan case(s)"
        )));
    }
    // Historical run items / results keep RESTRICT FKs so uniqueness stays intact.
    let run_refs: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM run_items ri
           INNER JOIN dataset_rows dr ON dr.id = ri.dataset_row_id
           WHERE dr.dataset_id = $1"#,
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if run_refs > 0 {
        return Err(AppError::Conflict(format!(
            "dataset is referenced by {run_refs} run item(s)"
        )));
    }
    let result_refs: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM test_results tr
           INNER JOIN dataset_rows dr ON dr.id = tr.dataset_row_id
           WHERE dr.dataset_id = $1"#,
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if result_refs > 0 {
        return Err(AppError::Conflict(format!(
            "dataset is referenced by {result_refs} result(s)"
        )));
    }
    sqlx::query("DELETE FROM datasets WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn bind_case(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    case_id: Uuid,
    body: &BindCaseDataset,
) -> AppResult<CaseDatasetBinding> {
    crate::services::cases::ensure_case_in_project(pool, project_id, case_id).await?;
    let dataset = fetch(pool, project_id, body.dataset_id).await?;
    sqlx::query(
        r#"INSERT INTO case_datasets (case_id, dataset_id)
           VALUES ($1, $2)
           ON CONFLICT (case_id) DO UPDATE SET dataset_id = EXCLUDED.dataset_id"#,
    )
    .bind(case_id)
    .bind(dataset.id)
    .execute(pool)
    .await?;
    Ok(CaseDatasetBinding {
        case_id,
        dataset_id: Some(dataset.id),
        dataset_name: Some(dataset.name),
    })
}

pub async fn unbind_case(pool: &sqlx::PgPool, project_id: Uuid, case_id: Uuid) -> AppResult<()> {
    crate::services::cases::ensure_case_in_project(pool, project_id, case_id).await?;
    sqlx::query("DELETE FROM case_datasets WHERE case_id = $1")
        .bind(case_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_case_binding(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    case_id: Uuid,
) -> AppResult<CaseDatasetBinding> {
    crate::services::cases::ensure_case_in_project(pool, project_id, case_id).await?;
    let row: Option<(Uuid, String)> = sqlx::query_as(
        r#"SELECT d.id, d.name
           FROM case_datasets cd
           INNER JOIN datasets d ON d.id = cd.dataset_id
           WHERE cd.case_id = $1 AND d.project_id = $2"#,
    )
    .bind(case_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    Ok(match row {
        Some((id, name)) => CaseDatasetBinding {
            case_id,
            dataset_id: Some(id),
            dataset_name: Some(name),
        },
        None => CaseDatasetBinding {
            case_id,
            dataset_id: None,
            dataset_name: None,
        },
    })
}

/// Resolve effective dataset for a case in a run: plan override → case binding.
pub async fn resolve_dataset_for_case(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    case_id: Uuid,
    plan_id: Option<Uuid>,
) -> AppResult<Option<Uuid>> {
    if let Some(plan_id) = plan_id {
        let plan_ds: Option<Uuid> = sqlx::query_scalar(
            r#"SELECT dataset_id FROM test_plan_cases
               WHERE plan_id = $1 AND case_id = $2"#,
        )
        .bind(plan_id)
        .bind(case_id)
        .fetch_optional(&mut **tx)
        .await?
        .flatten();
        if plan_ds.is_some() {
            return Ok(plan_ds);
        }
    }
    let case_ds: Option<Uuid> =
        sqlx::query_scalar(r#"SELECT dataset_id FROM case_datasets WHERE case_id = $1"#)
            .bind(case_id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(case_ds)
}

/// Row ids for a dataset ordered by position (empty = treat as no expansion).
pub async fn dataset_row_ids(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    dataset_id: Uuid,
) -> AppResult<Vec<Uuid>> {
    Ok(
        sqlx::query_scalar(
            r#"SELECT id FROM dataset_rows WHERE dataset_id = $1 ORDER BY position"#,
        )
        .bind(dataset_id)
        .fetch_all(&mut **tx)
        .await?,
    )
}

/// Parameter name → value map for a dataset row.
pub async fn row_values_map(
    pool: &sqlx::PgPool,
    row_id: Uuid,
) -> AppResult<HashMap<String, String>> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"SELECT p.name, v.value
           FROM dataset_row_values v
           INNER JOIN dataset_parameters p ON p.id = v.parameter_id
           WHERE v.row_id = $1
           ORDER BY p.position"#,
    )
    .bind(row_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn row_values_map_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    row_id: Uuid,
) -> AppResult<HashMap<String, String>> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"SELECT p.name, v.value
           FROM dataset_row_values v
           INNER JOIN dataset_parameters p ON p.id = v.parameter_id
           WHERE v.row_id = $1
           ORDER BY p.position"#,
    )
    .bind(row_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows.into_iter().collect())
}

pub fn values_to_json(values: &HashMap<String, String>) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in values {
        map.insert(k.clone(), json!(v));
    }
    Value::Object(map)
}

/// Insert run_items for selected cases, expanding dataset-bound cases into one
/// item per dataset row, and optionally crossing with run matrix cells (#238).
///
/// `run_configuration_ids`:
/// - empty → insert with `configuration_id` NULL (backward compatible)
/// - non-empty → one item per (case × row_or_null × run_configuration)
///
/// Cases without a dataset stay 1:1 on the dataset axis (`dataset_row_id` NULL).
pub async fn insert_expanded_run_items(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    run_id: Uuid,
    case_ids: &[Uuid],
    plan_id: Option<Uuid>,
    run_configuration_ids: &[Uuid],
) -> AppResult<i32> {
    let config_slots: Vec<Option<Uuid>> = if run_configuration_ids.is_empty() {
        vec![None]
    } else {
        run_configuration_ids.iter().copied().map(Some).collect()
    };

    let mut sort_order: i32 = 0;
    for case_id in case_ids {
        let dataset_id = resolve_dataset_for_case(tx, *case_id, plan_id).await?;
        let row_ids = if let Some(ds) = dataset_id {
            dataset_row_ids(tx, ds).await?
        } else {
            Vec::new()
        };
        let row_slots: Vec<Option<Uuid>> = if row_ids.is_empty() {
            vec![None]
        } else {
            row_ids.into_iter().map(Some).collect()
        };

        for row_id in &row_slots {
            for configuration_id in &config_slots {
                sqlx::query(
                    r#"INSERT INTO run_items
                         (run_id, case_id, sort_order, dataset_row_id, configuration_id)
                       VALUES ($1, $2, $3, $4, $5)
                       ON CONFLICT (run_id, case_id, dataset_row_id, configuration_id)
                       DO NOTHING"#,
                )
                .bind(run_id)
                .bind(case_id)
                .bind(sort_order)
                .bind(row_id)
                .bind(configuration_id)
                .execute(&mut **tx)
                .await?;
                sort_order += 1;
            }
        }
    }
    Ok(sort_order)
}
