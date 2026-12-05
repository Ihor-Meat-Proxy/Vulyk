//! AI case generation provenance + review queue helpers (issue #246).

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{
    CaseFieldDiff, CaseGenerationSource, CreateStep, Page, ReviewQueueBulkItem,
    ReviewQueueBulkResponse, ReviewQueueItem, SimilarCaseNeighbor, SimilarCasesResponse, TestCase,
    TestStep, PAGE_DEFAULT_LIMIT, PAGE_MAX_LIMIT,
};
use crate::services::call_to_test;
use crate::services::case_keys::retire_case_key;
use crate::services::cases::{load_steps, replace_steps};

/// Threshold at / above which a neighbor is flagged as a likely duplicate.
pub const DUPLICATE_SCORE_THRESHOLD: f64 = 0.85;

const LOAD_GENERATION_SQL: &str =
    "SELECT case_id, source, repo_id, provider, pull_number, pull_url, \
     base_ref, head_ref, commit_sha, included_paths, meta, \
     llm_provider, llm_model, llm_config_id, created_at \
     FROM case_generation_sources WHERE case_id = $1";

const UPSERT_GENERATION_SQL: &str = r#"INSERT INTO case_generation_sources
    (case_id, source, repo_id, provider, pull_number, pull_url,
     base_ref, head_ref, commit_sha, included_paths, meta,
     llm_provider, llm_model, llm_config_id)
   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
   ON CONFLICT (case_id) DO UPDATE SET
     source = EXCLUDED.source,
     repo_id = EXCLUDED.repo_id,
     provider = EXCLUDED.provider,
     pull_number = EXCLUDED.pull_number,
     pull_url = EXCLUDED.pull_url,
     base_ref = EXCLUDED.base_ref,
     head_ref = EXCLUDED.head_ref,
     commit_sha = EXCLUDED.commit_sha,
     included_paths = EXCLUDED.included_paths,
     meta = EXCLUDED.meta,
     llm_provider = EXCLUDED.llm_provider,
     llm_model = EXCLUDED.llm_model,
     llm_config_id = EXCLUDED.llm_config_id
   RETURNING case_id, source, repo_id, provider, pull_number, pull_url,
             base_ref, head_ref, commit_sha, included_paths, meta,
             llm_provider, llm_model, llm_config_id, created_at"#;

#[derive(Debug, Clone)]
pub struct GenerationAttribution {
    pub source: String,
    pub repo_id: Option<Uuid>,
    /// Git host for diff provenance; leave empty for non-diff sources.
    pub provider: String,
    pub pull_number: Option<i32>,
    pub pull_url: Option<String>,
    pub base_ref: String,
    pub head_ref: String,
    pub commit_sha: Option<String>,
    pub included_paths: Vec<String>,
    pub meta: serde_json::Value,
    pub llm_provider: String,
    pub llm_model: String,
    pub llm_config_id: Option<Uuid>,
}

impl GenerationAttribution {
    pub fn requirements(llm_provider: &str, llm_model: &str, llm_config_id: Option<Uuid>) -> Self {
        Self {
            source: "requirements".into(),
            repo_id: None,
            provider: String::new(),
            pull_number: None,
            pull_url: None,
            base_ref: String::new(),
            head_ref: String::new(),
            commit_sha: None,
            included_paths: vec![],
            meta: serde_json::json!({}),
            llm_provider: llm_provider.to_string(),
            llm_model: llm_model.to_string(),
            llm_config_id,
        }
    }

    pub fn chat(llm_provider: &str, llm_model: &str, llm_config_id: Option<Uuid>) -> Self {
        Self {
            source: "chat".into(),
            repo_id: None,
            provider: String::new(),
            pull_number: None,
            pull_url: None,
            base_ref: String::new(),
            head_ref: String::new(),
            commit_sha: None,
            included_paths: vec![],
            meta: serde_json::json!({}),
            llm_provider: llm_provider.to_string(),
            llm_model: llm_model.to_string(),
            llm_config_id,
        }
    }
}

pub async fn upsert_generation_source(
    pool: &PgPool,
    case_id: Uuid,
    attr: &GenerationAttribution,
) -> AppResult<CaseGenerationSource> {
    let mut tx = pool.begin().await?;
    let row = upsert_generation_source_tx(&mut tx, case_id, attr).await?;
    tx.commit().await?;
    Ok(row)
}

pub async fn upsert_generation_source_tx(
    tx: &mut Transaction<'_, Postgres>,
    case_id: Uuid,
    attr: &GenerationAttribution,
) -> AppResult<CaseGenerationSource> {
    let row = sqlx::query_as::<_, CaseGenerationSource>(UPSERT_GENERATION_SQL)
        .bind(case_id)
        .bind(&attr.source)
        .bind(attr.repo_id)
        .bind(&attr.provider)
        .bind(attr.pull_number)
        .bind(&attr.pull_url)
        .bind(&attr.base_ref)
        .bind(&attr.head_ref)
        .bind(&attr.commit_sha)
        .bind(&attr.included_paths)
        .bind(&attr.meta)
        .bind(&attr.llm_provider)
        .bind(&attr.llm_model)
        .bind(attr.llm_config_id)
        .fetch_one(&mut **tx)
        .await?;
    Ok(row)
}

pub async fn load_generation_source(
    pool: &PgPool,
    case_id: Uuid,
) -> AppResult<Option<CaseGenerationSource>> {
    Ok(
        sqlx::query_as::<_, CaseGenerationSource>(LOAD_GENERATION_SQL)
            .bind(case_id)
            .fetch_optional(pool)
            .await?,
    )
}

fn clamp_page(limit: Option<i64>, offset: Option<i64>) -> (i64, i64) {
    let limit = limit.unwrap_or(PAGE_DEFAULT_LIMIT).clamp(1, PAGE_MAX_LIMIT);
    let offset = offset.unwrap_or(0).max(0);
    (limit, offset)
}

fn validate_source_filter(source: Option<&str>) -> AppResult<Option<String>> {
    match source.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s) if matches!(s, "requirements" | "diff" | "chat" | "other") => {
            Ok(Some(s.to_string()))
        }
        Some(s) => Err(AppError::BadRequest(format!(
            "invalid source '{s}'; expected requirements|diff|chat|other"
        ))),
    }
}

pub async fn list_review_queue(
    pool: &PgPool,
    project_id: Uuid,
    source: Option<&str>,
    model: Option<&str>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> AppResult<Page<ReviewQueueItem>> {
    let source = validate_source_filter(source)?;
    let model = model
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let (limit, offset) = clamp_page(limit, offset);

    let total: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint
           FROM test_cases tc
           JOIN case_generation_sources cgs ON cgs.case_id = tc.id
           WHERE tc.project_id = $1
             AND tc.status = 'draft'
             AND ($2::text IS NULL OR cgs.source = $2)
             AND ($3::text IS NULL OR cgs.llm_model = $3)"#,
    )
    .bind(project_id)
    .bind(source.as_deref())
    .bind(model.as_deref())
    .fetch_one(pool)
    .await?;

    let cases: Vec<TestCase> = sqlx::query_as(
        r#"SELECT tc.id, tc.project_id, tc.suite_id, tc.key, tc.title, tc.description,
                  tc.precondition, tc.priority, tc.status, tc.version, tc.external_key,
                  tc.automation_id, tc.sort_order, tc.created_at, tc.updated_at
           FROM test_cases tc
           JOIN case_generation_sources cgs ON cgs.case_id = tc.id
           WHERE tc.project_id = $1
             AND tc.status = 'draft'
             AND ($2::text IS NULL OR cgs.source = $2)
             AND ($3::text IS NULL OR cgs.llm_model = $3)
           ORDER BY cgs.created_at DESC, tc.id ASC
           LIMIT $4 OFFSET $5"#,
    )
    .bind(project_id)
    .bind(source.as_deref())
    .bind(model.as_deref())
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let mut items = Vec::with_capacity(cases.len());
    for case in cases {
        let generation = load_generation_source(pool, case.id)
            .await?
            .ok_or_else(|| AppError::Internal("missing generation provenance".into()))?;
        let steps = load_steps(pool, case.id).await?;
        items.push(ReviewQueueItem {
            case,
            steps,
            generation,
        });
    }

    Ok(Page::new(items, total, limit, offset))
}

fn field_diff(field: &str, left: &str, right: &str) -> CaseFieldDiff {
    CaseFieldDiff {
        field: field.into(),
        left: left.to_string(),
        right: right.to_string(),
        changed: left != right,
    }
}

fn steps_blob(steps: &[TestStep]) -> String {
    steps
        .iter()
        .map(|s| format!("{}. {} => {}", s.position, s.action, s.expected_result))
        .collect::<Vec<_>>()
        .join("\n")
}

fn build_field_diffs(
    left: &TestCase,
    left_steps: &[TestStep],
    right: &TestCase,
    right_steps: &[TestStep],
) -> Vec<CaseFieldDiff> {
    vec![
        field_diff("title", &left.title, &right.title),
        field_diff("description", &left.description, &right.description),
        field_diff("precondition", &left.precondition, &right.precondition),
        field_diff("priority", &left.priority, &right.priority),
        field_diff("status", &left.status, &right.status),
        field_diff("steps", &steps_blob(left_steps), &steps_blob(right_steps)),
    ]
}

/// Score existing cases against free-text title/description (same formula as review Similar).
///
/// `exclude_id` skips a known case (the subject when reviewing). Pass `None` when
/// checking a draft that is not persisted yet. When `with_field_diffs` is set, diffs
/// are computed against that left-hand case + its steps.
pub async fn find_similar_neighbors_for_text(
    pool: &PgPool,
    project_id: Uuid,
    title: &str,
    description: &str,
    exclude_id: Option<Uuid>,
    limit: Option<i64>,
    with_field_diffs: Option<(&TestCase, &[TestStep])>,
) -> AppResult<Vec<SimilarCaseNeighbor>> {
    let limit = limit.unwrap_or(10).clamp(1, 50);
    let exclude = exclude_id.unwrap_or_else(Uuid::nil);

    // Combine FTS rank with pg_trgm title similarity; prefer closer titles.
    #[derive(sqlx::FromRow)]
    struct NeighborRow {
        id: Uuid,
        project_id: Uuid,
        suite_id: Option<Uuid>,
        key: String,
        title: String,
        description: String,
        precondition: String,
        priority: String,
        status: String,
        version: i32,
        external_key: Option<String>,
        automation_id: Option<String>,
        sort_order: i32,
        created_at: chrono::DateTime<chrono::Utc>,
        updated_at: chrono::DateTime<chrono::Utc>,
        score: f64,
    }

    let rows: Vec<NeighborRow> = sqlx::query_as(
        r#"SELECT tc.id, tc.project_id, tc.suite_id, tc.key, tc.title, tc.description,
                  tc.precondition, tc.priority, tc.status, tc.version, tc.external_key,
                  tc.automation_id, tc.sort_order, tc.created_at, tc.updated_at,
                  GREATEST(
                    similarity(tc.title, $3),
                    COALESCE(ts_rank(tc.search_vector, plainto_tsquery('english', $3)), 0)::float4,
                    similarity(COALESCE(tc.description, ''), COALESCE($4, ''))
                  )::float8 AS score
           FROM test_cases tc
           WHERE tc.project_id = $1
             AND tc.id <> $2
             AND (
               similarity(tc.title, $3) > 0.2
               OR tc.search_vector @@ plainto_tsquery('english', $3)
               OR (
                 char_length(btrim($3)) >= 3
                 AND (
                   tc.title ILIKE '%' || $3 || '%'
                   OR tc.description ILIKE '%' || $3 || '%'
                 )
               )
             )
           ORDER BY score DESC, tc.updated_at DESC
           LIMIT $5"#,
    )
    .bind(project_id)
    .bind(exclude)
    .bind(title)
    .bind(description)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let mut neighbors = Vec::with_capacity(rows.len());
    for row in rows {
        let neighbor = TestCase {
            id: row.id,
            project_id: row.project_id,
            suite_id: row.suite_id,
            key: row.key,
            title: row.title,
            description: row.description,
            precondition: row.precondition,
            priority: row.priority,
            status: row.status,
            version: row.version,
            external_key: row.external_key,
            automation_id: row.automation_id,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
            custom_fields: vec![],
        };
        let title_exact = neighbor.title.eq_ignore_ascii_case(title);
        let score = row.score.clamp(0.0, 1.0);
        let duplicate_warning = title_exact || score >= DUPLICATE_SCORE_THRESHOLD;
        let field_diffs = if let Some((left, left_steps)) = with_field_diffs {
            let neighbor_steps = load_steps(pool, neighbor.id).await?;
            build_field_diffs(left, left_steps, &neighbor, &neighbor_steps)
        } else {
            vec![]
        };
        neighbors.push(SimilarCaseNeighbor {
            case: neighbor,
            score,
            duplicate_warning,
            field_diffs,
        });
    }

    Ok(neighbors)
}

pub async fn find_similar_cases(
    pool: &PgPool,
    project_id: Uuid,
    case_id: Uuid,
    limit: Option<i64>,
) -> AppResult<SimilarCasesResponse> {
    let case = sqlx::query_as::<_, TestCase>(
        r#"SELECT id, project_id, suite_id, key, title, description, precondition,
                  priority, status, version, external_key, automation_id, sort_order,
                  created_at, updated_at
           FROM test_cases WHERE project_id = $1 AND id = $2"#,
    )
    .bind(project_id)
    .bind(case_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("case".into()))?;
    let case_steps = load_steps(pool, case.id).await?;
    let neighbors = find_similar_neighbors_for_text(
        pool,
        project_id,
        &case.title,
        &case.description,
        Some(case_id),
        limit,
        Some((&case, &case_steps)),
    )
    .await?;
    Ok(SimilarCasesResponse { case_id, neighbors })
}

pub async fn bulk_review_queue(
    pool: &PgPool,
    project_id: Uuid,
    action: &str,
    items: &[ReviewQueueBulkItem],
) -> AppResult<ReviewQueueBulkResponse> {
    if items.is_empty() {
        return Err(AppError::BadRequest("items required".into()));
    }
    let case_ids: Vec<Uuid> = items.iter().map(|i| i.case_id).collect();

    // Only AI-draft cases in this project may be reviewed through this endpoint.
    let eligible: Vec<Uuid> = sqlx::query_scalar(
        r#"SELECT tc.id
           FROM test_cases tc
           JOIN case_generation_sources cgs ON cgs.case_id = tc.id
           WHERE tc.project_id = $1
             AND tc.status = 'draft'
             AND tc.id = ANY($2)"#,
    )
    .bind(project_id)
    .bind(&case_ids)
    .fetch_all(pool)
    .await?;
    if eligible.is_empty() {
        return Err(AppError::BadRequest(
            "no draft AI-generated cases matched the given ids".into(),
        ));
    }
    let eligible_set: std::collections::HashSet<Uuid> = eligible.iter().copied().collect();

    let mut tx = pool.begin().await?;
    let affected = match action {
        "accept" => {
            for item in items {
                if !eligible_set.contains(&item.case_id) {
                    continue;
                }
                apply_optional_patch(&mut tx, project_id, item).await?;
                sqlx::query(
                    r#"UPDATE test_cases
                       SET status = 'ready', version = version + 1, updated_at = NOW()
                       WHERE project_id = $1 AND id = $2 AND status = 'draft'"#,
                )
                .bind(project_id)
                .bind(item.case_id)
                .execute(&mut *tx)
                .await?;
            }
            eligible.len() as i64
        }
        "reject" => {
            // Delete drafts rather than deprecate: reject means "discard from the
            // review queue", and these rows were never accepted into the suite.
            call_to_test::ensure_not_called_outside_set(&mut *tx, &eligible).await?;
            let keys: Vec<(String,)> =
                sqlx::query_as("SELECT key FROM test_cases WHERE project_id = $1 AND id = ANY($2)")
                    .bind(project_id)
                    .bind(&eligible)
                    .fetch_all(&mut *tx)
                    .await?;
            for (key,) in &keys {
                retire_case_key(&mut tx, project_id, key).await?;
            }
            let res = sqlx::query("DELETE FROM test_cases WHERE project_id = $1 AND id = ANY($2)")
                .bind(project_id)
                .bind(&eligible)
                .execute(&mut *tx)
                .await?;
            res.rows_affected() as i64
        }
        other => {
            return Err(AppError::BadRequest(format!(
                "invalid action '{other}'; expected accept|reject"
            )));
        }
    };
    tx.commit().await?;

    Ok(ReviewQueueBulkResponse {
        action: action.to_string(),
        affected,
        case_ids: eligible,
    })
}

async fn apply_optional_patch(
    tx: &mut Transaction<'_, Postgres>,
    project_id: Uuid,
    item: &ReviewQueueBulkItem,
) -> AppResult<()> {
    let needs_text = item.title.is_some()
        || item.description.is_some()
        || item.precondition.is_some()
        || item.priority.is_some();
    if needs_text {
        let existing = sqlx::query_as::<_, TestCase>(
            r#"SELECT id, project_id, suite_id, key, title, description, precondition,
                      priority, status, version, external_key, automation_id, sort_order,
                      created_at, updated_at
               FROM test_cases WHERE project_id = $1 AND id = $2
               FOR UPDATE"#,
        )
        .bind(project_id)
        .bind(item.case_id)
        .fetch_one(&mut **tx)
        .await?;
        let title = item.title.clone().unwrap_or(existing.title);
        let description = item.description.clone().unwrap_or(existing.description);
        let precondition = item.precondition.clone().unwrap_or(existing.precondition);
        let priority = item.priority.clone().unwrap_or(existing.priority);
        sqlx::query(
            r#"UPDATE test_cases
               SET title = $3, description = $4, precondition = $5, priority = $6,
                   version = version + 1, updated_at = NOW()
               WHERE project_id = $1 AND id = $2"#,
        )
        .bind(project_id)
        .bind(item.case_id)
        .bind(title)
        .bind(description)
        .bind(precondition)
        .bind(priority)
        .execute(&mut **tx)
        .await?;
    }
    if let Some(steps) = &item.steps {
        let create: Vec<CreateStep> = steps.clone();
        replace_steps(tx, item.case_id, &create).await?;
    }
    Ok(())
}
