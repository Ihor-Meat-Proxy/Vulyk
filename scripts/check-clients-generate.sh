#!/usr/bin/env bash
# Generate TypeScript / Python / Java API clients from docs/api/openapi.json and
# run lightweight smoke checks. Generated trees are not committed (see .gitignore).
#
# Env:
#   SKIP_CLIENTS_GENERATE=1   exit 0 immediately (emergency bypass)
#   OPENAPI_GENERATOR_VERSION / OPENAPI_GENERATOR_JAR / OPENAPI_GENERATOR_DOCKER_IMAGE
#                          forwarded to generate-clients.sh
#   CLIENTS_OUT            output root (default: clients/)
#   SKIP_JAVA_SMOKE=1      skip Maven compile (when Maven is unavailable)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

if [[ "${SKIP_CLIENTS_GENERATE:-}" == "1" ]]; then
  echo "OK: clients generate skipped (SKIP_CLIENTS_GENERATE=1)"
  exit 0
fi

SPEC="docs/api/openapi.json"
CLIENTS_ROOT="${CLIENTS_OUT:-${ROOT}/clients}"

if [[ ! -f "${SPEC}" ]]; then
  echo "error: missing committed OpenAPI at ${SPEC}" >&2
  echo "  run: ./scripts/generate-openapi.sh" >&2
  exit 1
fi

echo "==> generate clients under ${CLIENTS_ROOT}"
CLIENTS_OUT="${CLIENTS_ROOT}" "${ROOT}/scripts/generate-clients.sh"

need_tree() {
  local lang="$1"
  if [[ ! -d "${CLIENTS_ROOT}/${lang}" ]]; then
    echo "error: generator did not produce ${CLIENTS_ROOT}/${lang}" >&2
    exit 1
  fi
}

need_tree typescript
need_tree python
need_tree java

echo "==> smoke TypeScript (tsc --noEmit)"
if ! command -v npm >/dev/null 2>&1; then
  echo "error: npm required for TypeScript smoke" >&2
  exit 1
fi
(
  cd "${CLIENTS_ROOT}/typescript"
  npm install --ignore-scripts --no-fund --no-audit
  npx --yes tsc --noEmit
)

echo "==> smoke Python (compileall)"
python3 -m compileall -q "${CLIENTS_ROOT}/python/vulyk_client"

if [[ "${SKIP_JAVA_SMOKE:-}" == "1" ]]; then
  echo "==> smoke Java skipped (SKIP_JAVA_SMOKE=1)"
elif command -v mvn >/dev/null 2>&1; then
  echo "==> smoke Java (mvn -q -DskipTests compile)"
  (
    cd "${CLIENTS_ROOT}/java"
    mvn -q -DskipTests compile
  )
else
  echo "error: mvn required for Java smoke (set SKIP_JAVA_SMOKE=1 to bypass)" >&2
  exit 1
fi

PIN_FILE="${CLIENTS_ROOT}/.openapi-generator-version"
PIN="$(tr -d '[:space:]' <"${PIN_FILE}" 2>/dev/null || echo unknown)"
echo "OK: clients generated and smoked under ${CLIENTS_ROOT} (generator pin ${PIN})"
