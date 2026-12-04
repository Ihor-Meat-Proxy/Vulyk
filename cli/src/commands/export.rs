//! `vulyk export` — download case PDFs, bulk ZIP, or report CSV/PDF.

use std::fs;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;

use crate::http::HttpClient;
use crate::project::resolve_project_id;

#[derive(Subcommand, Debug)]
pub enum ExportCmd {
    /// Export a single case as PDF
    Case {
        /// Case id or key
        case: String,
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        /// Output file path
        #[arg(long, short = 'o')]
        out: PathBuf,
        /// Locale hint for PDF labels
        #[arg(long)]
        locale: Option<String>,
    },
    /// Export multiple cases as PDF or ZIP of PDFs
    Cases {
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        /// Comma-separated case UUIDs
        #[arg(long)]
        case_ids: String,
        #[arg(long, short = 'o')]
        out: PathBuf,
        #[arg(long)]
        locale: Option<String>,
        /// Max recent results per case (API default applies when omitted)
        #[arg(long)]
        results: Option<i64>,
    },
    /// Export a project report (CSV or PDF)
    Report {
        #[arg(long, env = "VULYK_PROJECT")]
        project: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_ID")]
        project_id: Option<String>,
        #[arg(long, env = "VULYK_PROJECT_KEY")]
        project_key: Option<String>,
        /// Report kind: dashboard|coverage|trends|flaky|run|run_results
        #[arg(long, default_value = "dashboard")]
        report: String,
        /// Output format: csv, pdf, or ctrf (ctrf requires --report run --run-id)
        #[arg(long, default_value = "csv")]
        format: String,
        /// Required when report=run or run_results, or format=ctrf
        #[arg(long)]
        run_id: Option<String>,
        #[arg(long, short = 'o')]
        out: PathBuf,
    },
}

pub fn run(cmd: ExportCmd, client: &HttpClient) -> Result<()> {
    match cmd {
        ExportCmd::Case {
            case,
            project,
            project_id,
            project_key,
            out,
            locale,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let mut query = Vec::new();
            if let Some(l) = locale {
                query.push(("locale", l));
            }
            let bytes = client.download_query(
                &format!("/api/v1/projects/{pid}/cases/{case}/export.pdf"),
                &query,
            )?;
            write_out(&out, &bytes)?;
            eprintln!("wrote {} ({} bytes)", out.display(), bytes.len());
            Ok(())
        }
        ExportCmd::Cases {
            project,
            project_id,
            project_key,
            case_ids,
            out,
            locale,
            results,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            let ids: Vec<String> = case_ids
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if ids.is_empty() {
                bail!("--case-ids must list at least one UUID");
            }
            let mut body = serde_json::json!({ "case_ids": ids });
            let obj = body.as_object_mut().unwrap();
            if let Some(l) = locale {
                obj.insert("locale".into(), serde_json::json!(l));
            }
            if let Some(r) = results {
                obj.insert("results".into(), serde_json::json!(r));
            }
            let bytes =
                client.post_download(&format!("/api/v1/projects/{pid}/cases/export"), &body)?;
            write_out(&out, &bytes)?;
            eprintln!("wrote {} ({} bytes)", out.display(), bytes.len());
            Ok(())
        }
        ExportCmd::Report {
            project,
            project_id,
            project_key,
            report,
            format,
            run_id,
            out,
        } => {
            let pid = resolve_project_id(client, project, project_id, project_key)?;
            if (matches!(report.as_str(), "run" | "run_results") || format == "ctrf")
                && run_id.is_none()
            {
                bail!("--run-id is required when --report is run/run_results or --format ctrf");
            }
            if format == "ctrf" && report != "run" {
                bail!("--format ctrf requires --report run");
            }
            let mut query = vec![("report", report), ("format", format)];
            if let Some(id) = run_id {
                query.push(("run_id", id));
            }
            let bytes =
                client.download_query(&format!("/api/v1/projects/{pid}/reports/export"), &query)?;
            write_out(&out, &bytes)?;
            eprintln!("wrote {} ({} bytes)", out.display(), bytes.len());
            Ok(())
        }
    }
}

fn write_out(path: &PathBuf, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create dir {}", parent.display()))?;
        }
    }
    fs::write(path, bytes).with_context(|| format!("write {}", path.display()))
}
