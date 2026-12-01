#!/usr/bin/env bash
# Fail if committed clients/** drift from regenerating against docs/api/openapi.json.
#
# Mirrors scripts/check-openapi-drift.sh: regenerate into a temp tree and diff.
# Deterministic: same generator pin + preprocess as ./scripts/generate-clients.sh.
#
# Env:
#   SKIP_CLIENTS_DRIFT=1   exit 0 immediately (emergency bypass)
#   OPENAPI_GENERATOR_VERSION / OPENAPI_GENERATOR_JAR / OPENAPI_GENERATOR_DOCKER_IMAGE
#                          forwarded to generate-clients.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

if [[ "${SKIP_CLIENTS_DRIFT:-}" == "1" ]]; then
  echo "OK: clients drift skipped (SKIP_CLIENTS_DRIFT=1)"
  exit 0
fi

COMMITTED_ROOT="clients"
SPEC="docs/api/openapi.json"

if [[ ! -f "${SPEC}" ]]; then
  echo "error: missing committed OpenAPI at ${SPEC}" >&2
  echo "  run: ./scripts/generate-openapi.sh" >&2
  exit 1
fi

if [[ ! -d "${COMMITTED_ROOT}/typescript" ]] \
  || [[ ! -d "${COMMITTED_ROOT}/python" ]] \
  || [[ ! -d "${COMMITTED_ROOT}/java" ]]; then
  echo "error: missing generated clients under ${COMMITTED_ROOT}/{typescript,python,java}" >&2
  echo "  run: ./scripts/generate-clients.sh" >&2
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
OUT="${TMP_DIR}/clients"

echo "==> regenerate clients into ${OUT}"
CLIENTS_OUT="${OUT}" "${ROOT}/scripts/generate-clients.sh"

# Compare language trees only (ignore tooling cache and top-level docs we maintain by hand).
compare_tree() {
  local lang="$1"
  local left="${COMMITTED_ROOT}/${lang}"
  local right="${OUT}/${lang}"
  if [[ ! -d "${right}" ]]; then
    echo "error: generator did not produce ${right}" >&2
    exit 1
  fi
  # Exclude ephemeral / install artifacts if present.
  diff -ru \
    --exclude='.tools' \
    --exclude='node_modules' \
    --exclude='dist' \
    --exclude='package-lock.json' \
    --exclude='.venv' \
    --exclude='__pycache__' \
    --exclude='target' \
    --exclude='.gradle' \
    --exclude='*.pyc' \
    "${left}" "${right}"
}

echo "==> diff typescript / python / java against committed trees"
FAILED=0
for lang in typescript python java; do
  if ! compare_tree "${lang}"; then
    FAILED=1
  fi
done

# Also keep the pin file in sync when present on both sides.
if [[ -f "${COMMITTED_ROOT}/.openapi-generator-version" ]]; then
  if ! diff -u \
    "${COMMITTED_ROOT}/.openapi-generator-version" \
    "${OUT}/.openapi-generator-version"; then
    FAILED=1
  fi
fi

if [[ "${FAILED}" -ne 0 ]]; then
  echo "error: generated API client drift detected." >&2
  echo "  regenerate and commit with:" >&2
  echo "    ./scripts/generate-clients.sh" >&2
  exit 1
fi

echo "OK: committed clients match OpenAPI Generator output (pin $(tr -d '[:space:]' <"${COMMITTED_ROOT}/.openapi-generator-version" 2>/dev/null || echo unknown))"
