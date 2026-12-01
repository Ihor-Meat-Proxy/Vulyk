//! `vulyk runs` — list/get/create/update/delete.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::json;

use crate::http::HttpClient;
use crate::project::{parse_json_body, print_value, resolve_project_id};

#[derive(Subcommand, Debug)]
pub enum RunsCmd {
    /// List runs in a project
    List {
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        limit: Option<i64>,
        #[arg(long)]
        offset: Option<i64>,
    },
    /// Get a run by id
    Get { run_id: String },
    /// Create a run in a project
    Create {
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        source: Option<String>,
        /// Start the run immediately
        #[arg(long, default_value_t = false)]
        start: bool,
        #[arg(long)]
        body: Option<String>,
        #[arg(long)]
        body_file: Option<PathBuf>,
    },
    /// Update a run by id
    Update {
        run_id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        body: Option<String>,
        #[arg(long)]
        body_file: Option<PathBuf>,
    },
    /// Delete a run by id
    Delete { run_id: String },
}

pub fn run(cmd: RunsCmd, client: &HttpClient, as_json: bool) -> Result<()> {
    match cmd {
        RunsCmd::List {
            project,
            project_id,
            project_key,
            status,
            limit,
            offset,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut query = Vec::new();
            if let Some(s) = status {
                query.push(("status", s));
            }
            if let Some(n) = limit {
                query.push(("limit", n.to_string()));
            }
            if let Some(n) = offset {
                query.push(("offset", n.to_string()));
            }
            let resp = client.get_json_query(&format!("/api/v1/projects/{pid}/runs"), &query)?;
            print_value(&resp, as_json)
        }
        RunsCmd::Get { run_id } => {
            let resp = client.get_json(&format!("/api/v1/runs/{run_id}"))?;
            print_value(&resp, as_json)
        }
        RunsCmd::Create {
            project,
            project_id,
            project_key,
            name,
            description,
            status,
            source,
            start,
            body,
            body_file,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut payload = parse_json_body(body.as_deref(), body_file.as_deref())?
                .unwrap_or_else(|| json!({}));
            let obj = payload
                .as_object_mut()
                .context("--body must be a JSON object")?;
            if let Some(n) = name {
                obj.insert("name".into(), json!(n));
            }
            if let Some(d) = description {
                obj.insert("description".into(), json!(d));
            }
            if let Some(s) = status {
                obj.insert("status".into(), json!(s));
            }
            if let Some(s) = source {
                obj.insert("source".into(), json!(s));
            } else if !obj.contains_key("source") {
                obj.insert("source".into(), json!("cli"));
            }
            if start {
                obj.insert("start".into(), json!(true));
            }
            if !obj.contains_key("name") {
                bail!("--name or a JSON body with name is required");
            }
            let resp = client.post_json(&format!("/api/v1/projects/{pid}/runs"), &payload)?;
            print_value(&resp, as_json)
        }
        RunsCmd::Update {
            run_id,
            name,
            description,
            status,
            body,
            body_file,
        } => {
            let mut payload = parse_json_body(body.as_deref(), body_file.as_deref())?
                .unwrap_or_else(|| json!({}));
            let obj = payload
                .as_object_mut()
                .context("--body must be a JSON object")?;
            if let Some(n) = name {
                obj.insert("name".into(), json!(n));
            }
            if let Some(d) = description {
                obj.insert("description".into(), json!(d));
            }
            if let Some(s) = status {
                obj.insert("status".into(), json!(s));
            }
            if obj.is_empty() {
                bail!("provide fields to update (--name, --status, …) or --body");
            }
            let resp = client.put_json(&format!("/api/v1/runs/{run_id}"), &payload)?;
            print_value(&resp, as_json)
        }
        RunsCmd::Delete { run_id } => {
            let _ = client.delete(&format!("/api/v1/runs/{run_id}"))?;
            if as_json {
                println!("{}", json!({"ok": true, "id": run_id}));
            } else {
                println!("deleted run {run_id}");
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn runs_clap_debug_assert() {
        #[derive(clap::Parser, Debug)]
        struct Wrap {
            #[command(subcommand)]
            cmd: RunsCmd,
        }
        Wrap::command().debug_assert();
    }
}
