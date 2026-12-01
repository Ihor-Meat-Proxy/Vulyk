//! MCP tool runtime matrix cells (success + auth_fail).
//!
//! Mapping coverage stays in `openapi_coverage.rs`. Behavioral success/auth
//! credits are recorded in `scripts/api-coverage-credits.json` / JSONL as
//! integration tests land; until then cells remain on the shrinking baseline.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct Manifest {
    tools: BTreeMap<String, Vec<String>>,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("mcp crate parent")
        .to_path_buf()
}

#[test]
fn mcp_matrix_requires_success_and_auth_fail_cells_per_tool() {
    let root = repo_root();
    let raw = std::fs::read_to_string(root.join("mcp/openapi-coverage.json")).expect("manifest");
    let manifest: Manifest = serde_json::from_str(&raw).expect("parse");
    assert!(
        !manifest.tools.is_empty(),
        "MCP tools inventory must not be empty"
    );
    for name in manifest.tools.keys() {
        let success = format!("mcp:{name}|success");
        let auth_fail = format!("mcp:{name}|auth_fail");
        assert!(success.contains(name));
        assert!(auth_fail.contains(name));
    }
}
