//! Configuration groups / matrix runs (#238).

use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{
    Configuration, ConfigurationDetail, ConfigurationGroup, ConfigurationGroupDetail,
    ConfigurationGroupSummary, CreateConfiguration, CreateConfigurationGroup, RunConfiguration,
    RunConfigurationView, UpdateConfiguration, UpdateConfigurationGroup,
};

const GROUP_NAME_UNIQUE: &str = "configuration_groups_project_id_name_key";
const CONFIG_NAME_UNIQUE: &str = "configurations_group_id_name_key";

/// Soft cap on cases × dataset rows × config combos for one CreateRun.
pub const MAX_MATRIX_ITEMS: i64 = 5000;

fn map_group_conflict(err: sqlx::Error) -> AppError {
    match &err {
        sqlx::Error::Database(db) if db.constraint() == Some(GROUP_NAME_UNIQUE) => {
            AppError::Conflict("a configuration group with this name already exists".into())
        }
        _ => err.into(),
    }
}

fn map_config_conflict(err: sqlx::Error) -> AppError {
    match &err {
        sqlx::Error::Database(db) if db.constraint() == Some(CONFIG_NAME_UNIQUE) => {
            AppError::Conflict("a configuration with this name already exists in this group".into())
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

fn normalize_var_key(key: &str) -> AppResult<String> {
    let key = key.trim();
    if key.is_empty() {
        return Err(AppError::BadRequest("variable key required".into()));
    }
    Ok(key.to_string())
}

fn validate_variables(variables: &HashMap<String, String>) -> AppResult<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for (k, v) in variables {
        let key = normalize_var_key(k)?;
        if out.insert(key.clone(), v.clone()).is_some() {
            return Err(AppError::BadRequest(format!(
                "duplicate variable key: {key}"
            )));
        }
    }
    Ok(out)
}

pub async fn list_groups(
    pool: &sqlx::PgPool,
    project_id: Uuid,
) -> AppResult<Vec<ConfigurationGroupSummary>> {
    let rows: Vec<(Uuid, Uuid, String, String, i32, i64)> = sqlx::query_as(
        r#"SELECT g.id, g.project_id, g.name, g.description, g.position,
                  (SELECT COUNT(*)::bigint FROM configurations c WHERE c.group_id = g.id)
                    AS configuration_count
           FROM configuration_groups g
           WHERE g.project_id = $1
           ORDER BY g.position, g.name"#,
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, project_id, name, description, position, configuration_count)| {
                ConfigurationGroupSummary {
                    group: ConfigurationGroup {
                        id,
                        project_id,
                        name,
                        description,
                        position,
                    },
                    configuration_count,
                }
            },
        )
        .collect())
}

async fn fetch_group<'e, E>(
    executor: E,
    project_id: Uuid,
    id: Uuid,
) -> AppResult<ConfigurationGroup>
where
    E: sqlx::PgExecutor<'e>,
{
    sqlx::query_as::<_, ConfigurationGroup>(
        r#"SELECT id, project_id, name, description, position
           FROM configuration_groups WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(id)
    .fetch_optional(executor)
    .await?
    .ok_or_else(|| AppError::NotFound("configuration group".into()))
}

async fn load_variables<'e, E>(
    executor: E,
    configuration_id: Uuid,
) -> AppResult<HashMap<String, String>>
where
    E: sqlx::PgExecutor<'e>,
{
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"SELECT key, value FROM configuration_variables
           WHERE configuration_id = $1 ORDER BY key"#,
    )
    .bind(configuration_id)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().collect())
}

async fn load_configs_for_group(
    pool: &sqlx::PgPool,
    group_id: Uuid,
) -> AppResult<Vec<ConfigurationDetail>> {
    let configs = sqlx::query_as::<_, Configuration>(
        r#"SELECT id, group_id, name, description, position
           FROM configurations WHERE group_id = $1
           ORDER BY position, name"#,
    )
    .bind(group_id)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(configs.len());
    for configuration in configs {
        let variables = load_variables(pool, configuration.id).await?;
        out.push(ConfigurationDetail {
            configuration,
            variables,
        });
    }
    Ok(out)
}

pub async fn get_group_detail(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    id: Uuid,
) -> AppResult<ConfigurationGroupDetail> {
    let group = fetch_group(pool, project_id, id).await?;
    let configurations = load_configs_for_group(pool, id).await?;
    Ok(ConfigurationGroupDetail {
        group,
        configurations,
    })
}

pub async fn create_group(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    body: &CreateConfigurationGroup,
) -> AppResult<ConfigurationGroupDetail> {
    let name = normalize_name(&body.name)?;
    let position = body.position.unwrap_or(0);
    let group = sqlx::query_as::<_, ConfigurationGroup>(
        r#"INSERT INTO configuration_groups (project_id, name, description, position)
           VALUES ($1, $2, $3, $4)
           RETURNING id, project_id, name, description, position"#,
    )
    .bind(project_id)
    .bind(&name)
    .bind(&body.description)
    .bind(position)
    .fetch_one(pool)
    .await
    .map_err(map_group_conflict)?;
    Ok(ConfigurationGroupDetail {
        group,
        configurations: Vec::new(),
    })
}

pub async fn update_group(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    id: Uuid,
    body: &UpdateConfigurationGroup,
) -> AppResult<ConfigurationGroupDetail> {
    let existing = fetch_group(pool, project_id, id).await?;
    let name = match &body.name {
        Some(n) => normalize_name(n)?,
        None => existing.name.clone(),
    };
    let description = body
        .description
        .clone()
        .unwrap_or_else(|| existing.description.clone());
    let position = body.position.unwrap_or(existing.position);
    sqlx::query(
        r#"UPDATE configuration_groups
           SET name = $3, description = $4, position = $5
           WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(id)
    .bind(&name)
    .bind(&description)
    .bind(position)
    .execute(pool)
    .await
    .map_err(map_group_conflict)?;
    get_group_detail(pool, project_id, id).await
}

async fn group_in_use<'e, E>(executor: E, group_id: Uuid) -> AppResult<i64>
where
    E: sqlx::PgExecutor<'e>,
{
    Ok(sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint
           FROM run_configuration_members m
           INNER JOIN configurations c ON c.id = m.configuration_id
           WHERE c.group_id = $1"#,
    )
    .bind(group_id)
    .fetch_one(executor)
    .await?)
}

pub async fn delete_group(pool: &sqlx::PgPool, project_id: Uuid, id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    fetch_group(&mut *tx, project_id, id).await?;
    let refs = group_in_use(&mut *tx, id).await?;
    if refs > 0 {
        return Err(AppError::Conflict(format!(
            "configuration group is referenced by {refs} run configuration member(s)"
        )));
    }
    sqlx::query("DELETE FROM configuration_groups WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

async fn fetch_config_in_project<'e, E>(
    executor: E,
    project_id: Uuid,
    group_id: Uuid,
    id: Uuid,
) -> AppResult<Configuration>
where
    E: sqlx::PgExecutor<'e>,
{
    sqlx::query_as::<_, Configuration>(
        r#"SELECT c.id, c.group_id, c.name, c.description, c.position
           FROM configurations c
           INNER JOIN configuration_groups g ON g.id = c.group_id
           WHERE g.project_id = $1 AND c.group_id = $2 AND c.id = $3"#,
    )
    .bind(project_id)
    .bind(group_id)
    .bind(id)
    .fetch_optional(executor)
    .await?
    .ok_or_else(|| AppError::NotFound("configuration".into()))
}

async fn replace_variables(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    configuration_id: Uuid,
    variables: &HashMap<String, String>,
) -> AppResult<()> {
    let normalized = validate_variables(variables)?;
    sqlx::query("DELETE FROM configuration_variables WHERE configuration_id = $1")
        .bind(configuration_id)
        .execute(&mut **tx)
        .await?;
    for (key, value) in normalized {
        sqlx::query(
            r#"INSERT INTO configuration_variables (configuration_id, key, value)
               VALUES ($1, $2, $3)"#,
        )
        .bind(configuration_id)
        .bind(&key)
        .bind(&value)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub async fn list_configurations(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    group_id: Uuid,
) -> AppResult<Vec<ConfigurationDetail>> {
    fetch_group(pool, project_id, group_id).await?;
    load_configs_for_group(pool, group_id).await
}

pub async fn get_configuration(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    group_id: Uuid,
    id: Uuid,
) -> AppResult<ConfigurationDetail> {
    let configuration = fetch_config_in_project(pool, project_id, group_id, id).await?;
    let variables = load_variables(pool, id).await?;
    Ok(ConfigurationDetail {
        configuration,
        variables,
    })
}

pub async fn create_configuration(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    group_id: Uuid,
    body: &CreateConfiguration,
) -> AppResult<ConfigurationDetail> {
    let mut tx = pool.begin().await?;
    fetch_group(&mut *tx, project_id, group_id).await?;
    let name = normalize_name(&body.name)?;
    let position = body.position.unwrap_or(0);
    let configuration = sqlx::query_as::<_, Configuration>(
        r#"INSERT INTO configurations (group_id, name, description, position)
           VALUES ($1, $2, $3, $4)
           RETURNING id, group_id, name, description, position"#,
    )
    .bind(group_id)
    .bind(&name)
    .bind(&body.description)
    .bind(position)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_config_conflict)?;
    replace_variables(&mut tx, configuration.id, &body.variables).await?;
    tx.commit().await?;
    get_configuration(pool, project_id, group_id, configuration.id).await
}

pub async fn update_configuration(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    group_id: Uuid,
    id: Uuid,
    body: &UpdateConfiguration,
) -> AppResult<ConfigurationDetail> {
    let mut tx = pool.begin().await?;
    let existing = fetch_config_in_project(&mut *tx, project_id, group_id, id).await?;
    let name = match &body.name {
        Some(n) => normalize_name(n)?,
        None => existing.name.clone(),
    };
    let description = body
        .description
        .clone()
        .unwrap_or_else(|| existing.description.clone());
    let position = body.position.unwrap_or(existing.position);
    sqlx::query(
        r#"UPDATE configurations
           SET name = $2, description = $3, position = $4
           WHERE id = $1"#,
    )
    .bind(id)
    .bind(&name)
    .bind(&description)
    .bind(position)
    .execute(&mut *tx)
    .await
    .map_err(map_config_conflict)?;
    if let Some(ref vars) = body.variables {
        replace_variables(&mut tx, id, vars).await?;
    }
    tx.commit().await?;
    get_configuration(pool, project_id, group_id, id).await
}

async fn config_in_use<'e, E>(executor: E, configuration_id: Uuid) -> AppResult<i64>
where
    E: sqlx::PgExecutor<'e>,
{
    Ok(sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM run_configuration_members
           WHERE configuration_id = $1"#,
    )
    .bind(configuration_id)
    .fetch_one(executor)
    .await?)
}

pub async fn delete_configuration(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    group_id: Uuid,
    id: Uuid,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    fetch_config_in_project(&mut *tx, project_id, group_id, id).await?;
    let refs = config_in_use(&mut *tx, id).await?;
    if refs > 0 {
        return Err(AppError::Conflict(format!(
            "configuration is referenced by {refs} run configuration member(s)"
        )));
    }
    sqlx::query("DELETE FROM configurations WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

#[derive(Debug, Clone)]
struct SelectedConfig {
    id: Uuid,
    name: String,
    variables: HashMap<String, String>,
}

/// Load selected library configs, verify they belong to the project, group by
/// group_id, and return the cartesian product of alternatives across groups.
async fn resolve_matrix_combos(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    project_id: Uuid,
    configuration_ids: &[Uuid],
) -> AppResult<Vec<Vec<SelectedConfig>>> {
    if configuration_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows: Vec<(Uuid, Uuid, i32, String, String)> = sqlx::query_as(
        r#"SELECT c.id, c.group_id, g.position, c.name, g.name
           FROM configurations c
           INNER JOIN configuration_groups g ON g.id = c.group_id
           WHERE g.project_id = $1 AND c.id = ANY($2)"#,
    )
    .bind(project_id)
    .bind(configuration_ids)
    .fetch_all(&mut **tx)
    .await?;

    if rows.len() != configuration_ids.len() {
        let found: std::collections::HashSet<Uuid> = rows.iter().map(|r| r.0).collect();
        let missing: Vec<_> = configuration_ids
            .iter()
            .filter(|id| !found.contains(id))
            .collect();
        return Err(AppError::BadRequest(format!(
            "configuration(s) not found in this project: {}",
            missing
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }

    // Deduplicate ids while preserving first occurrence.
    let mut seen = std::collections::HashSet::new();
    let mut unique_rows = Vec::new();
    for row in rows {
        if seen.insert(row.0) {
            unique_rows.push(row);
        }
    }

    let mut by_group: BTreeMap<(i32, Uuid), Vec<SelectedConfig>> = BTreeMap::new();
    for (id, group_id, group_position, name, _group_name) in unique_rows {
        let variables = load_variables(&mut **tx, id).await?;
        by_group
            .entry((group_position, group_id))
            .or_default()
            .push(SelectedConfig {
                id,
                name,
                variables,
            });
    }

    // Cartesian product across groups (ordered by group position).
    let groups: Vec<Vec<SelectedConfig>> = by_group.into_values().collect();
    if groups.is_empty() {
        return Ok(Vec::new());
    }
    let mut combos: Vec<Vec<SelectedConfig>> = vec![Vec::new()];
    for group in groups {
        let mut next = Vec::new();
        for prefix in &combos {
            for cfg in &group {
                let mut combo = prefix.clone();
                combo.push(cfg.clone());
                next.push(combo);
            }
        }
        combos = next;
    }
    Ok(combos)
}

fn combo_label(combo: &[SelectedConfig]) -> String {
    combo
        .iter()
        .map(|c| c.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn combo_values(combo: &[SelectedConfig]) -> HashMap<String, String> {
    // Later groups override earlier keys of the same name.
    let mut values = HashMap::new();
    for cfg in combo {
        for (k, v) in &cfg.variables {
            values.insert(k.clone(), v.clone());
        }
    }
    values
}

pub fn values_to_json(values: &HashMap<String, String>) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in values {
        map.insert(k.clone(), json!(v));
    }
    Value::Object(map)
}

pub fn json_to_values(value: &Value) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Some(obj) = value.as_object() {
        for (k, v) in obj {
            out.insert(
                k.clone(),
                v.as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| v.to_string()),
            );
        }
    }
    out
}

/// Materialize run_configurations (+ members) for the selected library configs.
/// Returns the created run_configuration ids (one per cartesian combo).
pub async fn materialize_run_matrix(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    project_id: Uuid,
    run_id: Uuid,
    configuration_ids: &[Uuid],
) -> AppResult<Vec<Uuid>> {
    let combos = resolve_matrix_combos(tx, project_id, configuration_ids).await?;
    let mut out = Vec::with_capacity(combos.len());
    for combo in combos {
        let label = combo_label(&combo);
        let values = values_to_json(&combo_values(&combo));
        let rc_id: Uuid = sqlx::query_scalar(
            r#"INSERT INTO run_configurations (run_id, label, values)
               VALUES ($1, $2, $3) RETURNING id"#,
        )
        .bind(run_id)
        .bind(&label)
        .bind(&values)
        .fetch_one(&mut **tx)
        .await?;
        for cfg in &combo {
            sqlx::query(
                r#"INSERT INTO run_configuration_members (run_configuration_id, configuration_id)
                   VALUES ($1, $2)"#,
            )
            .bind(rc_id)
            .bind(cfg.id)
            .execute(&mut **tx)
            .await?;
        }
        out.push(rc_id);
    }
    Ok(out)
}

/// Estimate final run_item count (cases × dataset rows × config combos).
pub async fn estimate_matrix_item_count(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    case_ids: &[Uuid],
    plan_id: Option<Uuid>,
    combo_count: usize,
) -> AppResult<i64> {
    let combos = combo_count.max(1) as i64;
    let mut total: i64 = 0;
    for case_id in case_ids {
        let dataset_id =
            crate::services::datasets::resolve_dataset_for_case(tx, *case_id, plan_id).await?;
        let rows = if let Some(ds) = dataset_id {
            let ids = crate::services::datasets::dataset_row_ids(tx, ds).await?;
            ids.len().max(1) as i64
        } else {
            1
        };
        total = total.saturating_add(rows.saturating_mul(combos));
        if total > MAX_MATRIX_ITEMS {
            return Ok(total);
        }
    }
    Ok(total)
}

pub async fn list_run_configurations(
    pool: &sqlx::PgPool,
    run_id: Uuid,
) -> AppResult<Vec<RunConfigurationView>> {
    let rows = sqlx::query_as::<_, RunConfiguration>(
        r#"SELECT id, run_id, label, values
           FROM run_configurations WHERE run_id = $1
           ORDER BY label, id"#,
    )
    .bind(run_id)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for run_configuration in rows {
        let configuration_ids: Vec<Uuid> = sqlx::query_scalar(
            r#"SELECT configuration_id FROM run_configuration_members
               WHERE run_configuration_id = $1
               ORDER BY configuration_id"#,
        )
        .bind(run_configuration.id)
        .fetch_all(pool)
        .await?;
        out.push(RunConfigurationView {
            run_configuration,
            configuration_ids,
        });
    }
    Ok(out)
}

pub async fn load_run_configuration_values(
    pool: &sqlx::PgPool,
    run_configuration_id: Uuid,
) -> AppResult<HashMap<String, String>> {
    let values: Value =
        sqlx::query_scalar(r#"SELECT values FROM run_configurations WHERE id = $1"#)
            .bind(run_configuration_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| AppError::NotFound("run configuration".into()))?;
    Ok(json_to_values(&values))
}

pub async fn load_run_configuration_values_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    run_configuration_id: Uuid,
) -> AppResult<HashMap<String, String>> {
    let values: Value =
        sqlx::query_scalar(r#"SELECT values FROM run_configurations WHERE id = $1"#)
            .bind(run_configuration_id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| AppError::NotFound("run configuration".into()))?;
    Ok(json_to_values(&values))
}

/// Merge interpolation maps: apply `config` first, then `dataset` overrides
/// keys of the same name (dataset is case-specific).
pub fn merge_interpolation_values(
    config: &HashMap<String, String>,
    dataset: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut out = config.clone();
    for (k, v) in dataset {
        out.insert(k.clone(), v.clone());
    }
    out
}
