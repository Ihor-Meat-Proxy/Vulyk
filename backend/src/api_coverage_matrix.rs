//! Operation × status-code (+ auth / MCP) coverage matrix.
//!
//! Required cells come from OpenAPI documented responses, protected-op auth
//! checks, and MCP tools. Credits are append-only JSONL under
//! `API_COVERAGE_OUTPUT_DIR`. Uncovered cells must appear in
//! `scripts/api-coverage-baseline.json` (shrinking allowlist).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::api_coverage::{ApiOperation, CoverageManifest};

static CREDIT_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MatrixCell {
    pub id: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditEvent {
    pub cell: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixBaseline {
    pub schema_version: u8,
    #[serde(default)]
    pub generated_note: String,
    pub cells: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatrixCellReport {
    pub id: String,
    pub kind: String,
    pub state: &'static str,
    pub sources: Vec<String>,
    pub baseline_note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatrixSummary {
    pub required: usize,
    pub credited: usize,
    pub baseline_remaining: usize,
    pub uncovered_without_baseline: usize,
    pub stale_baseline: usize,
    pub coverage_percent: f64,
    pub effective_percent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatrixReport {
    pub schema_version: u8,
    pub generated_by: &'static str,
    pub summary: MatrixSummary,
    pub cells: Vec<MatrixCellReport>,
}

pub fn status_cell_id(op_key: &str, status: u16) -> String {
    format!("{op_key}|status:{status}")
}

pub fn auth_cell_id(op_key: &str) -> String {
    format!("{op_key}|auth")
}

pub fn mcp_success_cell_id(tool: &str) -> String {
    format!("mcp:{tool}|success")
}

pub fn mcp_auth_fail_cell_id(tool: &str) -> String {
    format!("mcp:{tool}|auth_fail")
}

pub fn required_api_cells(
    operations: &[ApiOperation],
    manifest: &CoverageManifest,
) -> BTreeSet<MatrixCell> {
    let mut cells = BTreeSet::new();
    for op in operations {
        let key = op.key();
        for status in &op.documented_statuses {
            cells.insert(MatrixCell {
                id: status_cell_id(&key, *status),
                kind: "api_status".into(),
            });
        }
        if !manifest.public_operations.contains_key(&key) {
            cells.insert(MatrixCell {
                id: auth_cell_id(&key),
                kind: "api_auth".into(),
            });
        }
    }
    cells
}

pub fn required_mcp_cells(tool_names: &[String]) -> BTreeSet<MatrixCell> {
    let mut cells = BTreeSet::new();
    for tool in tool_names {
        cells.insert(MatrixCell {
            id: mcp_success_cell_id(tool),
            kind: "mcp_success".into(),
        });
        cells.insert(MatrixCell {
            id: mcp_auth_fail_cell_id(tool),
            kind: "mcp_auth_fail".into(),
        });
    }
    cells
}

pub fn default_baseline_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/api-coverage-baseline.json")
}

pub fn default_static_credits_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/api-coverage-credits.json")
}

pub fn load_baseline(path: &Path) -> Result<MatrixBaseline, String> {
    let contents =
        fs::read_to_string(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let baseline: MatrixBaseline = serde_json::from_str(&contents)
        .map_err(|error| format!("parse {}: {error}", path.display()))?;
    if baseline.schema_version != 1 {
        return Err(format!(
            "{}: unsupported schema_version {}",
            path.display(),
            baseline.schema_version
        ));
    }
    for (cell, note) in &baseline.cells {
        if note.trim().is_empty() {
            return Err(format!("baseline cell has empty justification: {cell}"));
        }
    }
    Ok(baseline)
}

#[derive(Debug, Deserialize)]
struct StaticCreditsFile {
    schema_version: u8,
    #[serde(default)]
    credits: BTreeMap<String, Vec<String>>,
}

pub fn load_static_credits(path: &Path) -> Result<BTreeMap<String, Vec<String>>, String> {
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let contents =
        fs::read_to_string(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let file: StaticCreditsFile = serde_json::from_str(&contents)
        .map_err(|error| format!("parse {}: {error}", path.display()))?;
    if file.schema_version != 1 {
        return Err(format!(
            "{}: unsupported schema_version {}",
            path.display(),
            file.schema_version
        ));
    }
    Ok(file.credits)
}

pub fn credits_jsonl_path(output_dir: &Path) -> PathBuf {
    output_dir.join("credits.jsonl")
}

pub fn credit(cell: &str, source: &str) {
    let Ok(output_dir) = std::env::var("API_COVERAGE_OUTPUT_DIR") else {
        return;
    };
    let path = credits_jsonl_path(Path::new(&output_dir));
    let _guard = CREDIT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = fs::create_dir_all(&output_dir);
    let event = CreditEvent {
        cell: cell.to_string(),
        source: source.to_string(),
    };
    if let Ok(line) = serde_json::to_string(&event) {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(file, "{line}");
        }
    }
}

pub fn credit_status(op_key: &str, status: u16, source: &str) {
    credit(&status_cell_id(op_key, status), source);
}

pub fn credit_auth(op_key: &str, source: &str) {
    credit(&auth_cell_id(op_key), source);
}

pub fn credit_mcp_success(tool: &str, source: &str) {
    credit(&mcp_success_cell_id(tool), source);
}

pub fn credit_mcp_auth_fail(tool: &str, source: &str) {
    credit(&mcp_auth_fail_cell_id(tool), source);
}

pub fn load_jsonl_credits(path: &Path) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let Ok(contents) = fs::read_to_string(path) else {
        return out;
    };
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(event) = serde_json::from_str::<CreditEvent>(line) else {
            continue;
        };
        out.entry(event.cell).or_default().push(event.source);
    }
    out
}

pub fn merge_credits(
    runtime: BTreeMap<String, Vec<String>>,
    static_credits: BTreeMap<String, Vec<String>>,
) -> BTreeMap<String, Vec<String>> {
    let mut merged = runtime;
    for (cell, sources) in static_credits {
        merged.entry(cell).or_default().extend(sources);
    }
    for sources in merged.values_mut() {
        sources.sort();
        sources.dedup();
    }
    merged
}

pub fn evaluate_matrix(
    required: &BTreeSet<MatrixCell>,
    credits: &BTreeMap<String, Vec<String>>,
    baseline: &MatrixBaseline,
) -> Result<MatrixReport, Vec<String>> {
    let required_ids: BTreeSet<String> = required.iter().map(|c| c.id.clone()).collect();
    let mut errors = Vec::new();

    // Runtime sweeps may observe statuses that OpenAPI does not document yet;
    // those credits are ignored until the operation documents them.
    for cell in baseline.cells.keys() {
        if !required_ids.contains(cell) {
            errors.push(format!("baseline lists unknown matrix cell: {cell}"));
        }
    }

    let credited_ids: BTreeSet<String> = credits
        .keys()
        .filter(|cell| required_ids.contains(*cell))
        .cloned()
        .collect();
    let uncovered: BTreeSet<String> = required_ids.difference(&credited_ids).cloned().collect();
    let baseline_ids: BTreeSet<String> = baseline.cells.keys().cloned().collect();
    let missing = uncovered
        .difference(&baseline_ids)
        .cloned()
        .collect::<Vec<_>>();
    let stale = baseline_ids
        .difference(&uncovered)
        .cloned()
        .collect::<Vec<_>>();

    for cell in &missing {
        errors.push(format!(
            "uncovered matrix cell missing from baseline: {cell}"
        ));
    }
    for cell in &stale {
        errors.push(format!(
            "stale baseline cell (already credited or removed): {cell}"
        ));
    }

    let kind_by_id: BTreeMap<_, _> = required
        .iter()
        .map(|c| (c.id.clone(), c.kind.clone()))
        .collect();
    let mut cells = Vec::new();
    for id in &required_ids {
        let sources = credits.get(id).cloned().unwrap_or_default();
        let (state, baseline_note) = if !sources.is_empty() {
            ("credited", None)
        } else if let Some(note) = baseline.cells.get(id) {
            ("baseline", Some(note.clone()))
        } else {
            ("missing", None)
        };
        cells.push(MatrixCellReport {
            id: id.clone(),
            kind: kind_by_id
                .get(id)
                .cloned()
                .unwrap_or_else(|| "unknown".into()),
            state,
            sources,
            baseline_note,
        });
    }

    let required_n = required_ids.len();
    let credited_n = credited_ids.intersection(&required_ids).count();
    let baseline_remaining = uncovered.intersection(&baseline_ids).count();
    let coverage_percent = if required_n == 0 {
        100.0
    } else {
        credited_n as f64 * 100.0 / required_n as f64
    };
    let effective_covered = credited_n + baseline_remaining;
    let effective_percent = if required_n == 0 {
        100.0
    } else {
        effective_covered as f64 * 100.0 / required_n as f64
    };

    let report = MatrixReport {
        schema_version: 1,
        generated_by: "api_coverage_matrix",
        summary: MatrixSummary {
            required: required_n,
            credited: credited_n,
            baseline_remaining,
            uncovered_without_baseline: missing.len(),
            stale_baseline: stale.len(),
            coverage_percent,
            effective_percent,
        },
        cells,
    };

    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(report)
}

pub fn matrix_markdown(report: &MatrixReport) -> String {
    let mut by_kind: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for cell in &report.cells {
        let entry = by_kind.entry(cell.kind.as_str()).or_insert((0, 0, 0));
        entry.0 += 1;
        match cell.state {
            "credited" => entry.1 += 1,
            "baseline" => entry.2 += 1,
            _ => {}
        }
    }
    let mut out = format!(
        "# API/MCP coverage matrix\n\n\
         - Required cells: **{}**\n\
         - Credited: **{}** ({:.2}%)\n\
         - Baseline remaining: **{}**\n\
         - Effective (credited ∪ baseline): **{:.2}%**\n\n\
         | Kind | Required | Credited | Baseline |\n\
         | --- | ---: | ---: | ---: |\n",
        report.summary.required,
        report.summary.credited,
        report.summary.coverage_percent,
        report.summary.baseline_remaining,
        report.summary.effective_percent,
    );
    for (kind, (req, cred, base)) in by_kind {
        out.push_str(&format!("| {kind} | {req} | {cred} | {base} |\n"));
    }
    out.push_str(
        "\nUncovered cells must shrink via credits in the same PR that removes baseline rows.\n",
    );
    out
}

pub fn mcp_tool_names_from_manifest(path: &Path) -> Result<Vec<String>, String> {
    let contents =
        fs::read_to_string(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&contents)
        .map_err(|error| format!("parse {}: {error}", path.display()))?;
    let tools = value
        .get("tools")
        .and_then(|v| v.as_object())
        .ok_or_else(|| format!("{}: missing tools object", path.display()))?;
    Ok(tools.keys().cloned().collect())
}

pub fn default_mcp_manifest_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mcp/openapi-coverage.json")
}
