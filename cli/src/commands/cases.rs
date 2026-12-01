//! `vulyk cases` — list/get/create/update/delete/search.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};

use crate::http::HttpClient;
use crate::project::{parse_json_body, print_value, resolve_project_id};

#[derive(Subcommand, Debug)]
pub enum CasesCmd {
    /// List cases in a project
    List {
        /// Project id or key
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        #[arg(long)]
        suite_id: Option<String>,
        #[arg(long)]
        q: Option<String>,
        #[arg(long)]
        tag: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        priority: Option<String>,
        #[arg(long)]
        limit: Option<i64>,
        #[arg(long)]
        offset: Option<i64>,
    },
    /// Get a case by id or key
    Get {
        /// Case id or key
        case: String,
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
    },
    /// Create a case (`--title` and/or `--body` / `--body-file`)
    Create {
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        priority: Option<String>,
        #[arg(long)]
        suite_id: Option<String>,
        /// Inline JSON body (merged over flag fields)
        #[arg(long)]
        body: Option<String>,
        #[arg(long)]
        body_file: Option<PathBuf>,
    },
    /// Update a case by id
    Update {
        /// Case id
        case_id: String,
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        priority: Option<String>,
        #[arg(long)]
        suite_id: Option<String>,
        #[arg(long)]
        body: Option<String>,
        #[arg(long)]
        body_file: Option<PathBuf>,
    },
    /// Delete a case by id
    Delete {
        case_id: String,
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
    },
    /// Search cases (`GET …/cases/search`)
    Search {
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        #[arg(long, short = 'q')]
        query: Option<String>,
        #[arg(long)]
        limit: Option<i64>,
        #[arg(long)]
        offset: Option<i64>,
    },
}

pub fn run(cmd: CasesCmd, client: &HttpClient, as_json: bool) -> Result<()> {
    match cmd {
        CasesCmd::List {
            project,
            project_id,
            project_key,
            suite_id,
            q,
            tag,
            status,
            priority,
            limit,
            offset,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut query = Vec::new();
            push_opt(&mut query, "suite_id", suite_id);
            push_opt(&mut query, "q", q);
            push_opt(&mut query, "tag", tag);
            push_opt(&mut query, "status", status);
            push_opt(&mut query, "priority", priority);
            push_num(&mut query, "limit", limit);
            push_num(&mut query, "offset", offset);
            let resp = client.get_json_query(&format!("/api/v1/projects/{pid}/cases"), &query)?;
            print_value(&resp, as_json)
        }
        CasesCmd::Get {
            case,
            project,
            project_id,
            project_key,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let resp = if crate::project::looks_like_uuid(&case) {
                client.get_json(&format!("/api/v1/projects/{pid}/cases/{case}"))?
            } else {
                let v: Value = client.get_json(&format!("/api/v1/cases/by-key/{case}"))?;
                let case_project = v.get("project_id").and_then(|x| x.as_str()).unwrap_or("");
                if case_project != pid {
                    bail!("case '{case}' belongs to a different project");
                }
                v
            };
            print_value(&resp, as_json)
        }
        CasesCmd::Create {
            project,
            project_id,
            project_key,
            title,
            description,
            status,
            priority,
            suite_id,
            body,
            body_file,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut payload = parse_json_body(body.as_deref(), body_file.as_deref())?
                .unwrap_or_else(|| json!({}));
            let obj = payload
                .as_object_mut()
                .context("--body must be a JSON object")?;
            if let Some(t) = title {
                obj.insert("title".into(), json!(t));
            }
            if let Some(d) = description {
                obj.insert("description".into(), json!(d));
            }
            if let Some(s) = status {
                obj.insert("status".into(), json!(s));
            }
            if let Some(p) = priority {
                obj.insert("priority".into(), json!(p));
            }
            if let Some(s) = suite_id {
                obj.insert("suite_id".into(), json!(s));
            }
            if !obj.contains_key("title") {
                bail!("--title or a JSON body with title is required");
            }
            let resp = client.post_json(&format!("/api/v1/projects/{pid}/cases"), &payload)?;
            print_value(&resp, as_json)
        }
        CasesCmd::Update {
            case_id,
            project,
            project_id,
            project_key,
            title,
            description,
            status,
            priority,
            suite_id,
            body,
            body_file,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut payload = parse_json_body(body.as_deref(), body_file.as_deref())?
                .unwrap_or_else(|| json!({}));
            let obj = payload
                .as_object_mut()
                .context("--body must be a JSON object")?;
            if let Some(t) = title {
                obj.insert("title".into(), json!(t));
            }
            if let Some(d) = description {
                obj.insert("description".into(), json!(d));
            }
            if let Some(s) = status {
                obj.insert("status".into(), json!(s));
            }
            if let Some(p) = priority {
                obj.insert("priority".into(), json!(p));
            }
            if let Some(s) = suite_id {
                obj.insert("suite_id".into(), json!(s));
            }
            if obj.is_empty() {
                bail!("provide fields to update (--title, --status, …) or --body");
            }
            let resp =
                client.put_json(&format!("/api/v1/projects/{pid}/cases/{case_id}"), &payload)?;
            print_value(&resp, as_json)
        }
        CasesCmd::Delete {
            case_id,
            project,
            project_id,
            project_key,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let _ = client.delete(&format!("/api/v1/projects/{pid}/cases/{case_id}"))?;
            if as_json {
                println!("{}", json!({"ok": true, "id": case_id}));
            } else {
                println!("deleted case {case_id}");
            }
            Ok(())
        }
        CasesCmd::Search {
            project,
            project_id,
            project_key,
            query,
            limit,
            offset,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut q = Vec::new();
            push_opt(&mut q, "q", query);
            push_num(&mut q, "limit", limit);
            push_num(&mut q, "offset", offset);
            let resp =
                client.get_json_query(&format!("/api/v1/projects/{pid}/cases/search"), &q)?;
            print_value(&resp, as_json)
        }
    }
}

fn push_opt(query: &mut Vec<(&str, String)>, key: &'static str, value: Option<String>) {
    if let Some(v) = value {
        query.push((key, v));
    }
}

fn push_num(query: &mut Vec<(&str, String)>, key: &'static str, value: Option<i64>) {
    if let Some(v) = value {
        query.push((key, v.to_string()));
    }
}
