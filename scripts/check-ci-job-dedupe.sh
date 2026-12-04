#!/usr/bin/env bash
# Fail when seed/e2e-key or cargo-machete gates are duplicated across workflows (#434).
# Deduping is OK; removing the remaining gate is not.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

fail=0

# Count executable invocations (ignore bash -n, chmod, comments, job names).
count_exec() {
  local file="$1"
  local needle="$2"
  local matches
  matches="$(
    { grep -E "^[[:space:]]+(run:[[:space:]]+)?${needle}([[:space:]]|\$)" "$file" || true; } \
      | { grep -vE 'bash -n|chmod |name:|#' || true; } \
      | wc -l \
      | tr -d ' '
  )"
  echo "$matches"
}

seed_ci="$(count_exec .github/workflows/ci.yml '\./scripts/check-seed-keys\.sh')"
e2e_ci="$(count_exec .github/workflows/ci.yml '\./scripts/check-e2e-case-keys\.sh')"
if [[ "$seed_ci" -ne 1 ]]; then
  echo "error: expected exactly 1 executable ./scripts/check-seed-keys.sh step in ci.yml, found $seed_ci" >&2
  fail=1
fi
if [[ "$e2e_ci" -ne 1 ]]; then
  echo "error: expected exactly 1 executable ./scripts/check-e2e-case-keys.sh step in ci.yml, found $e2e_ci" >&2
  fail=1
fi

machete_fast="$(count_exec .github/workflows/ci-fast-gates.yml 'cargo machete')"
machete_quality="$(count_exec .github/workflows/quality.yml 'cargo machete')"
if [[ "$machete_fast" -lt 1 ]]; then
  echo "error: cargo machete must remain in ci-fast-gates.yml (found $machete_fast)" >&2
  fail=1
fi
if [[ "$machete_quality" -ne 0 ]]; then
  echo "error: cargo machete must not be duplicated in quality.yml (found $machete_quality); keep the fast-gates job only (#434)" >&2
  fail=1
fi

# #435: retired alias must stay gone; canonical name is check-clients-generate.sh.
if [[ -e scripts/check-clients-drift.sh ]]; then
  echo "error: deprecated scripts/check-clients-drift.sh must not exist; use check-clients-generate.sh (#435)" >&2
  fail=1
fi
if ! grep -q 'check-clients-generate\.sh' .github/workflows/ci-fast-gates.yml; then
  echo "error: ci-fast-gates.yml must reference check-clients-generate.sh" >&2
  fail=1
fi
if grep -q 'check-clients-drift\.sh' .github/workflows/ci-fast-gates.yml scripts/check-shell-docker.sh 2>/dev/null; then
  echo "error: callers must not reference check-clients-drift.sh (#435)" >&2
  fail=1
fi

if [[ "$fail" -ne 0 ]]; then
  exit 1
fi
echo "OK: CI job dedupe (seed/e2e-key once in ci.yml; machete only in ci-fast-gates.yml; clients-generate canonical)"
