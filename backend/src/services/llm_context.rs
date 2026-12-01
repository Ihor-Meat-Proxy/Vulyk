//! Shared LLM context assembler for generate-cases / context-preview (#245).
//!
//! Resolves requirements, existing cases, automation-repo files, and uploaded
//! project documents into ordered chunks with approximate token counts, then
//! applies a soft token budget (whitespace-split, same heuristic as diff-preview).

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{
    LlmContextItemKind, LlmContextPreviewItem, LlmContextSelection, ProjectDocument, TestCase,
    TestStep,
};
use crate::services::automation_repo_diff::approx_tokens;

pub const DEFAULT_CONTEXT_TOKEN_BUDGET: i64 = 8_000;
const MAX_CASE_STEPS: usize = 40;
const MAX_STEP_CHARS: usize = 400;
const MAX_REQUIREMENT_CHARS: usize = 4_000;
const MAX_DOCUMENT_CHARS: usize = 12_000;
const MAX_REPO_FILE_CHARS: usize = 8_000;

#[derive(Debug, Clone)]
pub struct ContextChunk {
    pub kind: LlmContextItemKind,
    pub id: Option<Uuid>,
    pub path: Option<String>,
    pub title: Option<String>,
    pub text: String,
    pub approx_tokens: i64,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub struct AssembledContext {
    pub chunks: Vec<ContextChunk>,
    pub selected: Vec<ContextChunk>,
    pub total_approx_tokens: i64,
    pub selected_approx_tokens: i64,
    pub token_budget: i64,
    /// Prompt body assembled from selected chunks (for generate-cases).
    pub prompt_text: String,
}

pub fn path_matches(path: &str, filters: &[String]) -> bool {
    if filters.is_empty() {
        return false;
    }
    filters.iter().any(|f| {
        let f = f.trim();
        if f.is_empty() {
            return false;
        }
        if f.ends_with('/') {
            path.starts_with(f) || path == f.trim_end_matches('/')
        } else if f.ends_with("/**") {
            let prefix = f.trim_end_matches("/**");
            path == prefix || path.starts_with(&format!("{prefix}/"))
        } else if f.contains('*') {
            // Lightweight glob: only trailing `*` supported (`src/*`).
            if let Some(prefix) = f.strip_suffix('*') {
                path.starts_with(prefix)
            } else {
                path == f
            }
        } else {
            path == f
        }
    })
}

fn truncate_chars(s: &str, max: usize) -> (String, bool) {
    if s.chars().count() <= max {
        return (s.to_string(), false);
    }
    let truncated: String = s.chars().take(max).collect();
    (format!("{truncated}\n…[truncated]"), true)
}

fn select_for_budget(chunks: &[ContextChunk], budget: i64) -> (Vec<ContextChunk>, i64) {
    let budget = budget.max(0);
    let mut used = 0i64;
    let mut out = Vec::new();
    for chunk in chunks {
        let cost = chunk.approx_tokens.max(1);
        if used + cost > budget && !out.is_empty() {
            continue;
        }
        if used + cost > budget && out.is_empty() {
            used += cost;
            out.push(chunk.clone());
            break;
        }
        used += cost;
        out.push(chunk.clone());
    }
    (out, used)
}

fn build_prompt(chunks: &[ContextChunk]) -> String {
    let mut parts = Vec::new();
    for c in chunks {
        match c.kind {
            LlmContextItemKind::RequirementsText => {
                parts.push(format!("## Requirements (free text)\n{}", c.text));
            }
            LlmContextItemKind::Requirement => {
                let title = c.title.as_deref().unwrap_or("Requirement");
                parts.push(format!("## Requirement: {title}\n{}", c.text));
            }
            LlmContextItemKind::Case => {
                let title = c.title.as_deref().unwrap_or("Case");
                let key = c.path.as_deref().unwrap_or("?");
                parts.push(format!("## Existing case {key} — {title}\n{}", c.text));
            }
            LlmContextItemKind::RepoFile => {
                let path = c.path.as_deref().unwrap_or("file");
                parts.push(format!("## Repo file: {path}\n{}", c.text));
            }
            LlmContextItemKind::Document => {
                let name = c.title.as_deref().unwrap_or("Document");
                parts.push(format!("## Document: {name}\n{}", c.text));
            }
        }
    }
    parts.join("\n\n")
}

pub fn preview_items(assembled: &AssembledContext) -> Vec<LlmContextPreviewItem> {
    let selected_keys: std::collections::HashSet<(
        LlmContextItemKind,
        Option<Uuid>,
        Option<String>,
    )> = assembled
        .selected
        .iter()
        .map(|c| (c.kind.clone(), c.id, c.path.clone()))
        .collect();
    assembled
        .chunks
        .iter()
        .map(|c| {
            let key = (c.kind.clone(), c.id, c.path.clone());
            LlmContextPreviewItem {
                kind: c.kind.clone(),
                id: c.id,
                path: c.path.clone(),
                title: c.title.clone(),
                approx_tokens: c.approx_tokens,
                selected: selected_keys.contains(&key),
                truncated: c.truncated,
            }
        })
        .collect()
}

/// Assemble ordered context chunks and apply the token budget.
pub async fn assemble(
    pool: &PgPool,
    project_id: Uuid,
    selection: &LlmContextSelection,
) -> AppResult<AssembledContext> {
    let budget = selection
        .token_budget
        .unwrap_or(DEFAULT_CONTEXT_TOKEN_BUDGET)
        .max(500);

    let mut chunks: Vec<ContextChunk> = Vec::new();

    // 1) Free-text requirements
    let req_text = selection.requirements_text.trim();
    if !req_text.is_empty() {
        let (text, truncated) = truncate_chars(req_text, MAX_REQUIREMENT_CHARS);
        let tokens = approx_tokens(&text);
        chunks.push(ContextChunk {
            kind: LlmContextItemKind::RequirementsText,
            id: None,
            path: None,
            title: Some("requirements_text".into()),
            text,
            approx_tokens: tokens,
            truncated,
        });
    }

    // 2) Linked requirements
    if !selection.requirement_ids.is_empty() {
        let rows: Vec<(Uuid, String, String, String)> = sqlx::query_as(
            r#"SELECT id, title, description, acceptance_criteria
               FROM requirements
               WHERE project_id = $1 AND id = ANY($2)
               ORDER BY title"#,
        )
        .bind(project_id)
        .bind(&selection.requirement_ids)
        .fetch_all(pool)
        .await?;
        for (id, title, description, acceptance) in rows {
            let mut body = description;
            if !acceptance.trim().is_empty() {
                body.push_str("\n\nAcceptance criteria:\n");
                body.push_str(&acceptance);
            }
            let (text, truncated) = truncate_chars(&body, MAX_REQUIREMENT_CHARS);
            let tokens = approx_tokens(&format!("{title}\n{text}"));
            chunks.push(ContextChunk {
                kind: LlmContextItemKind::Requirement,
                id: Some(id),
                path: None,
                title: Some(title),
                text,
                approx_tokens: tokens.max(1),
                truncated,
            });
        }
    }

    // 3) Existing cases (key / title / steps, capped)
    if !selection.case_ids.is_empty() {
        let cases: Vec<TestCase> = sqlx::query_as(
            r#"SELECT id, project_id, suite_id, key, title, description, precondition,
                      priority, status, version, external_key, automation_id, sort_order,
                      created_at, updated_at
               FROM test_cases
               WHERE project_id = $1 AND id = ANY($2)
               ORDER BY key"#,
        )
        .bind(project_id)
        .bind(&selection.case_ids)
        .fetch_all(pool)
        .await?;
        for case in cases {
            let steps: Vec<TestStep> = sqlx::query_as(
                r#"SELECT id, case_id, position, action, expected_result, data,
                          shared_step_id, called_case_id
                   FROM test_steps WHERE case_id = $1 ORDER BY position"#,
            )
            .bind(case.id)
            .fetch_all(pool)
            .await?;
            let mut text = format!(
                "Description: {}\nPrecondition: {}\nSteps:\n",
                case.description, case.precondition
            );
            let mut truncated = false;
            for (i, step) in steps.iter().enumerate() {
                if i >= MAX_CASE_STEPS {
                    text.push_str(&format!("  …(+{} more steps omitted)\n", steps.len() - i));
                    truncated = true;
                    break;
                }
                let (action, a_trunc) = truncate_chars(&step.action, MAX_STEP_CHARS);
                let (expected, e_trunc) = truncate_chars(&step.expected_result, MAX_STEP_CHARS);
                truncated |= a_trunc || e_trunc;
                text.push_str(&format!(
                    "  {}. {} => {}\n",
                    step.position + 1,
                    action,
                    expected
                ));
            }
            let tokens = approx_tokens(&format!("{} {}\n{text}", case.key, case.title));
            chunks.push(ContextChunk {
                kind: LlmContextItemKind::Case,
                id: Some(case.id),
                path: Some(case.key.clone()),
                title: Some(case.title.clone()),
                text,
                approx_tokens: tokens.max(1),
                truncated,
            });
        }
    }

    // 4) Automation repo files
    if let Some(repo_id) = selection.repo_id {
        let linked =
            crate::services::automation_repo::repo_linked_to_project(pool, project_id, repo_id)
                .await?;
        if !linked {
            return Err(AppError::BadRequest(
                "automation repo is not linked to this project".into(),
            ));
        }
        let repo_chunks = resolve_repo_files(pool, repo_id, selection).await?;
        chunks.extend(repo_chunks);
    }

    // 5) Uploaded project documents
    if !selection.document_ids.is_empty() {
        let docs: Vec<ProjectDocument> = sqlx::query_as(
            r#"SELECT id, project_id, name, content_type, content, size_bytes, created_at, created_by
               FROM project_documents
               WHERE project_id = $1 AND id = ANY($2)
               ORDER BY name"#,
        )
        .bind(project_id)
        .bind(&selection.document_ids)
        .fetch_all(pool)
        .await?;
        for doc in docs {
            let (text, truncated) = truncate_chars(&doc.content, MAX_DOCUMENT_CHARS);
            let tokens = approx_tokens(&text);
            chunks.push(ContextChunk {
                kind: LlmContextItemKind::Document,
                id: Some(doc.id),
                path: Some(doc.name.clone()),
                title: Some(doc.name),
                text,
                approx_tokens: tokens.max(1),
                truncated,
            });
        }
    }

    let total_approx_tokens: i64 = chunks.iter().map(|c| c.approx_tokens).sum();
    let (selected, selected_approx_tokens) = select_for_budget(&chunks, budget);
    let prompt_text = build_prompt(&selected);

    Ok(AssembledContext {
        chunks,
        selected,
        total_approx_tokens,
        selected_approx_tokens,
        token_budget: budget,
        prompt_text,
    })
}

async fn resolve_repo_files(
    pool: &PgPool,
    repo_id: Uuid,
    selection: &LlmContextSelection,
) -> AppResult<Vec<ContextChunk>> {
    #[derive(sqlx::FromRow)]
    struct FileRow {
        path: String,
        language: String,
        content: String,
    }

    // Explicit paths win over include/exclude / BM25.
    if !selection.file_paths.is_empty() {
        let rows: Vec<FileRow> = sqlx::query_as(
            r#"SELECT f.path, f.language, string_agg(c.content, E'\n' ORDER BY c.chunk_index) AS content
               FROM automation_repo_files f
               JOIN automation_repo_chunks c ON c.file_id = f.id
               WHERE f.repo_id = $1 AND f.path = ANY($2)
               GROUP BY f.path, f.language
               ORDER BY f.path"#,
        )
        .bind(repo_id)
        .bind(&selection.file_paths)
        .fetch_all(pool)
        .await?;
        return Ok(rows
            .into_iter()
            .map(|r| file_row_to_chunk(r.path, r.language, r.content))
            .collect());
    }

    if !selection.include_paths.is_empty() || !selection.exclude_paths.is_empty() {
        let rows: Vec<FileRow> = sqlx::query_as(
            r#"SELECT f.path, f.language, string_agg(c.content, E'\n' ORDER BY c.chunk_index) AS content
               FROM automation_repo_files f
               JOIN automation_repo_chunks c ON c.file_id = f.id
               WHERE f.repo_id = $1
               GROUP BY f.path, f.language
               ORDER BY f.path"#,
        )
        .bind(repo_id)
        .fetch_all(pool)
        .await?;
        let filtered: Vec<_> = rows
            .into_iter()
            .filter(|r| {
                if path_matches(&r.path, &selection.exclude_paths) {
                    return false;
                }
                if selection.include_paths.is_empty() {
                    true
                } else {
                    path_matches(&r.path, &selection.include_paths)
                }
            })
            .collect();
        return Ok(filtered
            .into_iter()
            .map(|r| file_row_to_chunk(r.path, r.language, r.content))
            .collect());
    }

    // BM25 retrieval when no path filters — reuse indexed retrieve_context.
    let query = selection
        .repo_query
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            let mut parts = Vec::new();
            if !selection.requirements_text.trim().is_empty() {
                parts.push(selection.requirements_text.trim().to_string());
            }
            if !parts.is_empty() {
                Some(parts.join(" "))
            } else {
                Some("test automation helpers fixtures pages".into())
            }
        })
        .unwrap_or_default();

    let (refs, _joined) = crate::services::automation_repo::retrieve_context(
        pool,
        repo_id,
        &query,
        Some(budget_usize(selection)),
    )
    .await?;

    // Re-load full joined content per selected path for preview/prompt.
    if refs.is_empty() {
        return Ok(vec![]);
    }
    let paths: Vec<String> = refs.into_iter().map(|r| r.path).collect();
    let rows: Vec<FileRow> = sqlx::query_as(
        r#"SELECT f.path, f.language, string_agg(c.content, E'\n' ORDER BY c.chunk_index) AS content
           FROM automation_repo_files f
           JOIN automation_repo_chunks c ON c.file_id = f.id
           WHERE f.repo_id = $1 AND f.path = ANY($2)
           GROUP BY f.path, f.language
           ORDER BY f.path"#,
    )
    .bind(repo_id)
    .bind(&paths)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| file_row_to_chunk(r.path, r.language, r.content))
        .collect())
}

fn budget_usize(selection: &LlmContextSelection) -> usize {
    selection
        .token_budget
        .unwrap_or(DEFAULT_CONTEXT_TOKEN_BUDGET)
        .max(500) as usize
}

fn file_row_to_chunk(path: String, language: String, content: String) -> ContextChunk {
    let (text, truncated) = truncate_chars(&content, MAX_REPO_FILE_CHARS);
    let labeled = format!("({language})\n{text}");
    let tokens = approx_tokens(&labeled);
    ContextChunk {
        kind: LlmContextItemKind::RepoFile,
        id: None,
        path: Some(path),
        title: Some(language),
        text: labeled,
        approx_tokens: tokens.max(1),
        truncated,
    }
}

/// Normalize / validate document content type for the text-only MVP.
pub fn normalize_document_content_type(raw: &str) -> AppResult<String> {
    let t = raw.trim().to_lowercase();
    match t.as_str() {
        "" | "text/plain" | "txt" | "plain" => Ok("text/plain".into()),
        "text/markdown" | "text/x-markdown" | "markdown" | "md" => Ok("text/markdown".into()),
        other => Err(AppError::BadRequest(format!(
            "unsupported content_type '{other}' (text/plain or text/markdown only)"
        ))),
    }
}

pub const MAX_DOCUMENT_BYTES: usize = 512 * 1024;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_prefix_and_exact() {
        assert!(path_matches("src/a.ts", &["src/".into()]));
        assert!(path_matches("src/a.ts", &["src/**".into()]));
        assert!(path_matches("src/a.ts", &["src/a.ts".into()]));
        assert!(!path_matches("lib/a.ts", &["src/".into()]));
        assert!(path_matches("tests/foo.spec.ts", &["tests/*".into()]));
    }

    #[test]
    fn budget_keeps_first_when_over() {
        let chunks = vec![
            ContextChunk {
                kind: LlmContextItemKind::Case,
                id: None,
                path: Some("A".into()),
                title: None,
                text: "a".into(),
                approx_tokens: 100,
                truncated: false,
            },
            ContextChunk {
                kind: LlmContextItemKind::Case,
                id: None,
                path: Some("B".into()),
                title: None,
                text: "b".into(),
                approx_tokens: 100,
                truncated: false,
            },
        ];
        let (sel, used) = select_for_budget(&chunks, 50);
        assert_eq!(sel.len(), 1);
        assert_eq!(sel[0].path.as_deref(), Some("A"));
        assert_eq!(used, 100);
    }
}
