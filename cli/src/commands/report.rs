//! `vulyk report` — compatibility alias for run ingest.

use anyhow::Result;
use clap::Args;

use crate::commands::ingest::{self, IngestArgs};
use crate::http::HttpClient;

/// Same flags as `ingest` without `--pipeline` (kept for existing scripts).
#[derive(Args, Debug)]
pub struct ReportArgs {
    #[arg(short, long)]
    pub file: std::path::PathBuf,
    #[arg(long, default_value = "auto")]
    pub format: String,
    #[arg(long, env = "VULYK_RUN_ID")]
    pub run_id: Option<String>,
    #[arg(long, env = "VULYK_PROJECT")]
    pub project: Option<String>,
    #[arg(long, env = "VULYK_PROJECT_ID")]
    pub project_id: Option<String>,
    #[arg(long, env = "VULYK_PROJECT_KEY")]
    pub project_key: Option<String>,
    #[arg(long, default_value_t = false)]
    pub create_run: bool,
    #[arg(long, env = "VULYK_RUN_NAME")]
    pub run_name: Option<String>,
    #[arg(long, default_value_t = false)]
    pub async_mode: bool,
    #[arg(long, default_value_t = true)]
    pub wait: bool,
}

pub fn run(args: ReportArgs, client: &HttpClient, as_json: bool) -> Result<()> {
    ingest::run(
        IngestArgs {
            file: args.file,
            format: args.format,
            run_id: args.run_id,
            project: args.project,
            project_id: args.project_id,
            project_key: args.project_key,
            create_run: args.create_run,
            run_name: args.run_name,
            pipeline: false,
            campaign: None,
            iteration: None,
            provider: None,
            pipeline_url: None,
            branch: None,
            async_mode: args.async_mode,
            wait: args.wait,
            dry_run: false,
        },
        client,
        as_json,
    )
}
