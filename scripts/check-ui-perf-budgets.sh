#!/usr/bin/env bash
# Validate UI perf budget contract and optionally compare a timings JSON.
# Usage:
#   ./scripts/check-ui-perf-budgets.sh
#   PERF_UI_TIMINGS_JSON=e2e/test-results/ui-perf-timings.json ./scripts/check-ui-perf-budgets.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUDGETS="${ROOT}/scripts/ui-perf-budgets.json"
TIMINGS="${PERF_UI_TIMINGS_JSON:-}"

need() { command -v "$1" >/dev/null 2>&1 || { echo "missing $1" >&2; exit 1; }; }
need python3

python3 - "$BUDGETS" "${TIMINGS}" <<'PY'
import json, sys
from pathlib import Path

budgets_path = Path(sys.argv[1])
timings_path = sys.argv[2]

data = json.loads(budgets_path.read_text())
metrics = data.get("metrics") or {}
required = ("cases_list_open_ms", "cases_filter_ms", "run_report_5k_fail_ms")
missing = [k for k in required if k not in metrics]
if missing:
    print(f"FAIL: ui-perf-budgets.json missing metrics: {', '.join(missing)}", flush=True)
    sys.exit(1)

ok = True
for key in required:
    entry = metrics[key]
    try:
        baseline = float(entry["baseline_ms"])
        budget = float(entry["budget_ms"])
    except (KeyError, TypeError, ValueError) as err:
        print(f"FAIL: {key}: {err}", flush=True)
        ok = False
        continue
    if budget < baseline:
        print(
            f"FAIL: {key} budget_ms {budget:.0f} < baseline_ms {baseline:.0f}",
            flush=True,
        )
        ok = False
    else:
        print(
            f"OK contract {key}: baseline={baseline:.0f}ms budget={budget:.0f}ms",
            flush=True,
        )

if not ok:
    sys.exit(1)

if not timings_path:
    print("OK: UI perf budget contract valid (no timings to compare)", flush=True)
    sys.exit(0)

timings = json.loads(Path(timings_path).read_text())
for key in required:
    budget = float(metrics[key]["budget_ms"])
    if key not in timings:
        print(f"FAIL: timings missing {key}", flush=True)
        ok = False
        continue
    try:
        actual = float(timings[key])
    except (TypeError, ValueError):
        print(f"FAIL: timings[{key}] not a number: {timings[key]!r}", flush=True)
        ok = False
        continue
    if actual > budget:
        print(f"FAIL {key}: {actual:.1f}ms > budget {budget:.0f}ms", flush=True)
        ok = False
    else:
        print(f"PASS {key}: {actual:.1f}ms <= {budget:.0f}ms", flush=True)

sys.exit(0 if ok else 1)
PY
