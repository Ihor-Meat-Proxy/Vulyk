use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::{ImportCaseDraft, ImportReport};
use crate::services::case_keys::allocate_case_key;

/// Persist preview drafts into suites + cases + steps for a project.
/// Case keys are always allocated from the project counter; original keys are stored as external_key.
pub async fn persist_cases(
    pool: &PgPool,
    project_id: Uuid,
    importer_id: &str,
    drafts: &[ImportCaseDraft],
) -> AppResult<ImportReport> {
    let mut created_cases = 0usize;
    let mut created_suites = 0usize;
    let mut skipped = 0usize;
    let mut warnings = Vec::new();
    let mut case_ids = Vec::new();

    for (idx, draft) in drafts.iter().enumerate() {
        if draft.title.trim().is_empty() {
            skipped += 1;
            warnings.push(format!("row {idx}: skipped empty title"));
            continue;
        }

        let (suite_id, suites_added) = resolve_suite(pool, project_id, draft).await?;
        created_suites += suites_added;

        let external_key = draft
            .external_id
            .clone()
            .or_else(|| draft.key.clone())
            .filter(|k| !k.trim().is_empty());
        let automation_id = draft
            .automation_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let mut tx = pool.begin().await?;
        let (key, _) = allocate_case_key(&mut tx, project_id).await?;

        let inserted: Result<(Uuid,), sqlx::Error> = sqlx::query_as(
            r#"INSERT INTO test_cases
               (project_id, suite_id, key, title, description, precondition, priority, status,
                external_key, automation_id)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
               RETURNING id"#,
        )
        .bind(project_id)
        .bind(suite_id)
        .bind(&key)
        .bind(draft.title.trim())
        .bind(&draft.description)
        .bind(&draft.precondition)
        .bind(if draft.priority.is_empty() {
            "medium"
        } else {
            draft.priority.as_str()
        })
        .bind(if draft.status.is_empty() {
            "draft"
        } else {
            draft.status.as_str()
        })
        .bind(external_key.as_deref())
        .bind(automation_id)
        .fetch_one(&mut *tx)
        .await;

        let case_id = match inserted {
            Ok((id,)) => id,
            Err(sqlx::Error::Database(err)) if err.constraint().is_some() => {
                tx.rollback().await.ok();
                skipped += 1;
                warnings.push(format!(
                    "row {idx}: insert conflict for allocated key {key}, skipped"
                ));
                continue;
            }
            Err(e) => return Err(e.into()),
        };

        for (pos, step) in draft.steps.iter().enumerate() {
            sqlx::query(
                r#"INSERT INTO test_steps (case_id, position, action, expected_result, data)
                   VALUES ($1, $2, $3, $4, $5)"#,
            )
            .bind(case_id)
            .bind(pos as i32)
            .bind(&step.action)
            .bind(&step.expected_result)
            .bind(&step.data)
            .execute(&mut *tx)
            .await?;
        }

        if !draft.tags.is_empty() {
            let tag_ids =
                crate::services::cases::resolve_tag_ids(&mut tx, project_id, &[], &draft.tags)
                    .await?;
            crate::services::cases::replace_case_tags(&mut tx, case_id, &tag_ids).await?;
        }

        tx.commit().await?;

        if !draft.custom_fields.is_empty() {
            let mut pairs = Vec::new();
            for (field_key, value) in &draft.custom_fields {
                let field_id: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM custom_field_definitions WHERE key = $1 AND active",
                )
                .bind(field_key)
                .fetch_optional(pool)
                .await?;
                if let Some(fid) = field_id {
                    pairs.push((fid, value.clone()));
                } else {
                    warnings.push(format!(
                        "row {idx}: unknown custom field key '{field_key}', skipped"
                    ));
                }
            }
            if !pairs.is_empty() {
                if let Err(e) = crate::services::custom_fields::set_case_values(
                    pool, project_id, case_id, &pairs,
                )
                .await
                {
                    warnings.push(format!("row {idx}: custom fields: {e}"));
                }
            }
        }

        created_cases += 1;
        case_ids.push(case_id);
    }

    Ok(ImportReport {
        importer_id: importer_id.to_string(),
        created_cases,
        created_suites,
        skipped,
        warnings,
        case_ids,
    })
}

async fn resolve_suite(
    pool: &PgPool,
    project_id: Uuid,
    draft: &ImportCaseDraft,
) -> AppResult<(Option<Uuid>, usize)> {
    let path: Vec<String> = if !draft.suite_path.is_empty() {
        draft
            .suite_path
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else if let Some(name) = draft
        .suite_name
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        vec![name.to_string()]
    } else {
        return Ok((None, 0));
    };

    let mut parent: Option<Uuid> = None;
    let mut created = 0usize;
    for segment in path {
        let existing: Option<(Uuid,)> = if let Some(pid) = parent {
            sqlx::query_as(
                "SELECT id FROM suites WHERE project_id = $1 AND parent_id = $2 AND name = $3 LIMIT 1",
            )
            .bind(project_id)
            .bind(pid)
            .bind(&segment)
            .fetch_optional(pool)
            .await?
        } else {
            sqlx::query_as(
                "SELECT id FROM suites WHERE project_id = $1 AND parent_id IS NULL AND name = $2 LIMIT 1",
            )
            .bind(project_id)
            .bind(&segment)
            .fetch_optional(pool)
            .await?
        };

        if let Some((id,)) = existing {
            parent = Some(id);
            continue;
        }

        let (id,): (Uuid,) = sqlx::query_as(
            r#"INSERT INTO suites (project_id, parent_id, name, sort_order)
               VALUES ($1, $2, $3, 0) RETURNING id"#,
        )
        .bind(project_id)
        .bind(parent)
        .bind(&segment)
        .fetch_one(pool)
        .await?;
        created += 1;
        parent = Some(id);
    }
    Ok((parent, created))
}
