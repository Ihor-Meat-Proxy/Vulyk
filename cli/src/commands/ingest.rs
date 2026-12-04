//! `vulyk ingest` — upload results into a run or pipeline ingest.

use std::fs;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Args;
use serde_json::{json, Value};

use crate::http::HttpClient;
use crate::project::{print_value, resolve_format, resolve_project_id, wait_for_job};

#[derive(Args, Debug)]
pub struct IngestArgs {
    /// Path to JUnit XML or Vulyk / Playwright / pytest JSON results
    #[arg(short, long)]
    pub file: PathBuf,
    /// Result format: auto | junit | vulyk_json | playwright_json | pytest_json | cucumber_json | ctrf
    #[arg(long, default_value = "auto")]
    pub format: String,
    /// Target run id (created when omitted with --create-run, or unused with --pipeline)
    #[arg(long, env = "VULYK_RUN_ID")]
    pub run_id: Option<String>,
    /// Project id or key
    #[arg(long, env = "VULYK_PROJECT")]
    pub project: Option<String>,
    #[arg(long, env = "VULYK_PROJECT_ID")]
    pub project_id: Option<String>,
    #[arg(long, env = "VULYK_PROJECT_KEY")]
    pub project_key: Option<String>,
    /// Create a new run when run_id is unset (ignored with --pipeline)
    #[arg(long, default_value_t = false)]
    pub create_run: bool,
    /// Name for a newly created run
    #[arg(long, env = "VULYK_RUN_NAME")]
    pub run_name: Option<String>,
    /// Use project pipeline ingest (`POST …/projects/{id}/ingest`)
    #[arg(long, default_value_t = false)]
    pub pipeline: bool,
    /// Campaign name for pipeline ingest
    #[arg(long)]
    pub campaign: Option<String>,
    /// Iteration name for pipeline ingest
    #[arg(long)]
    pub iteration: Option<String>,
    /// CI provider hint (github, gitlab, jenkins, …)
    #[arg(long)]
    pub provider: Option<String>,
    /// Pipeline URL stored on the suite run
    #[arg(long)]
    pub pipeline_url: Option<String>,
    /// Branch name for pipeline ingest
    #[arg(long)]
    pub branch: Option<String>,
    /// Force async ingest job
    #[arg(long, default_value_t = false)]
    pub async_mode: bool,
    /// Poll job until complete when async
    #[arg(long, default_value_t = true)]
    pub wait: bool,
    /// Dry-run unmatched auto-create
    #[arg(long, default_value_t = false)]
    pub dry_run: bool,
}

pub fn run(args: IngestArgs, client: &HttpClient, as_json: bool) -> Result<()> {
    let content =
        fs::read_to_string(&args.file).with_context(|| format!("read {}", args.file.display()))?;
    let format = resolve_format(&args.format, &args.file, &content)?;

    if args.pipeline {
        let project_id = resolve_project_id(
            client,
            args.project.clone(),
            args.project_id.clone(),
            args.project_key.clone(),
        )?;
        let mut body = json!({
            "format": format,
            "content": content,
            "async_mode": args.async_mode,
            "dry_run": args.dry_run,
        });
        let obj = body.as_object_mut().unwrap();
        if let Some(v) = args.campaign {
            obj.insert("campaign".into(), json!(v));
        }
        if let Some(v) = args.iteration {
            obj.insert("iteration".into(), json!(v));
        }
        if let Some(v) = args.provider {
            obj.insert("provider".into(), json!(v));
        }
        if let Some(v) = args.pipeline_url {
            obj.insert("pipeline_url".into(), json!(v));
        }
        if let Some(v) = args.branch {
            obj.insert("branch".into(), json!(v));
        }
        let resp: Value =
            client.post_json(&format!("/api/v1/projects/{project_id}/ingest"), &body)?;
        print_value(&resp, as_json)?;
        maybe_wait(client, &resp, args.wait, as_json)?;
        return Ok(());
    }

    let run_id = if let Some(id) = args.run_id {
        id
    } else {
        if !args.create_run {
            bail!("--run-id is required unless --create-run or --pipeline is set");
        }
        let project_id =
            resolve_project_id(client, args.project, args.project_id, args.project_key)?;
        let name = args.run_name.unwrap_or_else(|| {
            format!(
                "CLI ingest {}",
                args.file
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("results")
            )
        });
        let run: Value = client.post_json(
            &format!("/api/v1/projects/{project_id}/runs"),
            &json!({
                "name": name,
                "status": "running",
                "source": "cli",
            }),
        )?;
        extract_run_id(&run).context("create run response missing id")?
    };

    let body = json!({
        "format": format,
        "content": content,
        "async_mode": args.async_mode,
        "dry_run": args.dry_run,
        "source": format,
    });

    let resp: Value = client.post_json(&format!("/api/v1/runs/{run_id}/ingest"), &body)?;
    print_value(&resp, as_json)?;
    maybe_wait(client, &resp, args.wait, as_json)?;
    Ok(())
}

fn extract_run_id(run: &Value) -> Option<String> {
    run.get("id")
        .and_then(|v| v.as_str())
        .or_else(|| {
            run.get("run")
                .and_then(|r| r.get("id"))
                .and_then(|v| v.as_str())
        })
        .map(|s| s.to_string())
}

fn maybe_wait(client: &HttpClient, resp: &Value, wait: bool, as_json: bool) -> Result<()> {
    if !wait {
        return Ok(());
    }
    let Some(job_id) = resp.get("job_id").and_then(|v| v.as_str()) else {
        return Ok(());
    };
    let final_job = wait_for_job(client, job_id)?;
    print_value(&final_job, as_json)?;
    let status = final_job
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if status == "failed" {
        bail!(
            "ingest job failed: {}",
            final_job
                .get("last_error")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
        );
    }
    Ok(())
}
