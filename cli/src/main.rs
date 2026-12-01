//! Vulyk CLI — cases, runs, ingest, export, and report helpers.

mod commands;
mod http;
mod project;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::cases::CasesCmd;
use commands::export::ExportCmd;
use commands::ingest::IngestArgs;
use commands::report::ReportArgs;
use commands::runs::RunsCmd;
use http::HttpClient;

#[derive(Parser, Debug)]
#[command(
    name = "vulyk",
    about = "Vulyk test management CLI",
    version = env!("CARGO_PKG_VERSION")
)]
struct Cli {
    /// API base URL
    #[arg(
        long,
        env = "VULYK_API_URL",
        default_value = "http://127.0.0.1:8080",
        global = true
    )]
    api_url: String,
    /// Bearer token (personal API token, CI token, or JWT)
    #[arg(long, env = "VULYK_API_TOKEN", global = true)]
    token: Option<String>,
    /// Compact JSON on stdout (pretty-print when unset)
    #[arg(long, global = true, default_value_t = false)]
    json: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Print version information
    Version,
    /// Manage test cases
    Cases {
        #[command(subcommand)]
        cmd: CasesCmd,
    },
    /// Manage test runs
    Runs {
        #[command(subcommand)]
        cmd: RunsCmd,
    },
    /// Upload JUnit / Vulyk / Playwright / pytest results
    Ingest(IngestArgs),
    /// Compatibility alias for `ingest` (run ingest without --pipeline)
    Report(ReportArgs),
    /// Download case PDFs, bulk ZIP, or report CSV/PDF
    Export {
        #[command(subcommand)]
        cmd: ExportCmd,
    },
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Version => {
            commands::version::run();
            Ok(())
        }
        other => {
            let client = HttpClient::new(&cli.api_url, cli.token.as_deref())?;
            match other {
                Commands::Cases { cmd } => commands::cases::run(cmd, &client, cli.json),
                Commands::Runs { cmd } => commands::runs::run(cmd, &client, cli.json),
                Commands::Ingest(args) => commands::ingest::run(args, &client, cli.json),
                Commands::Report(args) => commands::report::run(args, &client, cli.json),
                Commands::Export { cmd } => commands::export::run(cmd, &client),
                Commands::Version => unreachable!(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn clap_debug_assert() {
        Cli::command().debug_assert();
    }

    #[test]
    fn help_lists_new_commands() {
        let mut cmd = Cli::command();
        let help = cmd.render_long_help().to_string();
        for name in ["cases", "runs", "ingest", "export", "report", "version"] {
            assert!(help.contains(name), "expected `{name}` in help:\n{help}");
        }
    }

    #[test]
    fn cases_help_lists_verbs() {
        let mut cmd = Cli::command();
        let cases = cmd.find_subcommand_mut("cases").expect("cases");
        let help = cases.render_long_help().to_string();
        for name in ["list", "get", "create", "update", "delete", "search"] {
            assert!(help.contains(name), "cases help missing `{name}`:\n{help}");
        }
    }

    #[test]
    fn export_help_lists_verbs() {
        let mut cmd = Cli::command();
        let export = cmd.find_subcommand_mut("export").expect("export");
        let help = export.render_long_help().to_string();
        for name in ["case", "cases", "report"] {
            assert!(help.contains(name), "export help missing `{name}`:\n{help}");
        }
    }

    #[test]
    fn parse_cases_list_project() {
        let cli = Cli::try_parse_from([
            "vulyk",
            "--api-url",
            "http://example.test",
            "cases",
            "list",
            "--project",
            "DEMO",
        ])
        .expect("parse");
        assert_eq!(cli.api_url, "http://example.test");
        match cli.command {
            Commands::Cases {
                cmd: CasesCmd::List {
                    project: Some(p), ..
                },
            } => assert_eq!(p, "DEMO"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn parse_ingest_pipeline() {
        let cli = Cli::try_parse_from([
            "vulyk",
            "ingest",
            "--file",
            "report.xml",
            "--pipeline",
            "--project-key",
            "DEMO",
        ])
        .expect("parse");
        match cli.command {
            Commands::Ingest(args) => {
                assert!(args.pipeline);
                assert_eq!(args.project_key.as_deref(), Some("DEMO"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}
