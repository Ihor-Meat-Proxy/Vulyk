#!/usr/bin/env bash
# OpenAPI inventory, Axum parity, and per-operation API coverage gate.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUTPUT_DIR="${API_COVERAGE_OUTPUT_DIR:-${ROOT}/target/api-coverage}"

cd "${ROOT}"
mkdir -p "${OUTPUT_DIR}"

echo "==> OpenAPI/Axum source parity"
cargo test -p vulyk-api api_coverage::tests --lib

echo "==> API operation runtime coverage + matrix credits"
# Serial threads so credits.jsonl is complete before the matrix report test.
rm -f "${OUTPUT_DIR}/credits.jsonl"
API_COVERAGE_OUTPUT_DIR="${OUTPUT_DIR}" \
  cargo test -p vulyk-api --test api_coverage -- --nocapture --test-threads=1

echo "==> MCP tool coverage inventory"
cargo test -p vulyk-mcp --test openapi_coverage --test tool_coverage -- --nocapture

test -s "${OUTPUT_DIR}/api-coverage-report.json"
test -s "${OUTPUT_DIR}/api-coverage-summary.md"
test -s "${OUTPUT_DIR}/matrix-report.json"
test -s "${OUTPUT_DIR}/matrix-summary.md"
python3 -c '
import json
import os
import pathlib
import sys

report = json.loads(pathlib.Path(sys.argv[1]).read_text())
summary = report["summary"]
total = summary["total_operations"]
if not total:
    raise SystemExit("API coverage report contains no operations")
if summary["route_covered"] != total:
    raise SystemExit("API route coverage is incomplete")
if summary["auth_covered_or_na"] != total:
    raise SystemExit("API auth coverage is incomplete")
if summary["success_contract_covered"] != total:
    raise SystemExit("one or more operations have no documented 2xx/3xx response")
if summary["coverage_percent"] != 100.0:
    raise SystemExit(f"API coverage is {summary['"'"'coverage_percent'"'"']}%, expected 100%")
if os.environ.get("CI") and not summary["database_sweeps_run"]:
    raise SystemExit("CI must run the database-backed API coverage sweeps")
print(f"OK: {total} OpenAPI operations covered (class gate 100%)")

matrix = json.loads(pathlib.Path(sys.argv[2]).read_text())
ms = matrix["summary"]
if ms["uncovered_without_baseline"] or ms["stale_baseline"]:
    raise SystemExit(
        f"matrix hygiene failed: missing={ms['"'"'uncovered_without_baseline'"'"']} "
        f"stale={ms['"'"'stale_baseline'"'"']}"
    )
if ms["effective_percent"] != 100.0:
    raise SystemExit(f"matrix effective coverage is {ms['"'"'effective_percent'"'"']}%, expected 100%")
print(
    f"OK: matrix {ms['"'"'credited'"'"']}/{ms['"'"'required'"'"']} credited "
    f"({ms['"'"'coverage_percent'"'"']:.2f}%), "
    f"baseline remaining {ms['"'"'baseline_remaining'"'"']}, effective 100%"
)
' "${OUTPUT_DIR}/api-coverage-report.json" "${OUTPUT_DIR}/matrix-report.json"

echo "Reports:"
echo "  ${OUTPUT_DIR}/api-coverage-report.json"
echo "  ${OUTPUT_DIR}/api-coverage-summary.md"
echo "  ${OUTPUT_DIR}/matrix-report.json"
echo "  ${OUTPUT_DIR}/matrix-summary.md"
