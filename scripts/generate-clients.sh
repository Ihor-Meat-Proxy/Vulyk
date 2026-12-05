#!/usr/bin/env bash
# Generate TypeScript, Python, and Java API clients from the committed OpenAPI
# document (docs/api/openapi.json). Does not require a running API.
#
# Generator pin: openapitools/openapi-generator-cli:v7.28.0
# Prefer Docker when available; otherwise download/use the matching CLI JAR
# under clients/.tools/ (gitignored).
#
# Usage:
#   ./scripts/generate-clients.sh
#   ./scripts/generate-clients.sh typescript   # one language
#   CLIENTS_OUT=/tmp/clients-out ./scripts/generate-clients.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

OPENAPI_GENERATOR_VERSION="${OPENAPI_GENERATOR_VERSION:-7.28.0}"
DOCKER_IMAGE="${OPENAPI_GENERATOR_DOCKER_IMAGE:-openapitools/openapi-generator-cli:v${OPENAPI_GENERATOR_VERSION}}"
SPEC_IN="${OPENAPI_SPEC:-docs/api/openapi.json}"
CLIENTS_ROOT="${CLIENTS_OUT:-${ROOT}/clients}"
TOOLS_DIR="${CLIENTS_ROOT}/.tools"
JAR_PATH="${OPENAPI_GENERATOR_JAR:-${TOOLS_DIR}/openapi-generator-cli-${OPENAPI_GENERATOR_VERSION}.jar}"
JAR_URL="https://repo1.maven.org/maven2/org/openapitools/openapi-generator-cli/${OPENAPI_GENERATOR_VERSION}/openapi-generator-cli-${OPENAPI_GENERATOR_VERSION}.jar"

VERSION="$(tr -d '[:space:]' <VERSION)"
GIT_USER_ID="${OPENAPI_GIT_USER_ID:-Ihor-Meat-Proxy}"
GIT_REPO_ID="${OPENAPI_GIT_REPO_ID:-Vulyk}"

ONLY_LANG="${1:-}"

if [[ ! -f "${SPEC_IN}" ]]; then
  echo "error: missing OpenAPI at ${SPEC_IN}" >&2
  echo "  run: ./scripts/generate-openapi.sh" >&2
  exit 1
fi

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "error: missing '$1' ($2)" >&2
    exit 1
  fi
}

need_cmd python3 "python3"
need_cmd java "Java 11+ runtime for openapi-generator-cli JAR fallback"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
SPEC_CODEGEN="${TMP_DIR}/openapi.codegen.json"

echo "==> preprocess OpenAPI for codegen"
python3 "${ROOT}/scripts/openapi_codegen_preprocess.py" \
  -i "${SPEC_IN}" \
  -o "${SPEC_CODEGEN}"

# Map host paths into the Docker mount layout (/local = ROOT, /tmp/ogen = TMP_DIR).
docker_path() {
  local p="$1"
  case "${p}" in
    "${TMP_DIR}"/*) printf '/tmp/ogen/%s' "${p#"${TMP_DIR}"/}" ;;
    "${ROOT}"/*) printf '/local/%s' "${p#"${ROOT}"/}" ;;
    /*)
      echo "error: path outside mounted dirs: ${p}" >&2
      return 1
      ;;
    *) printf '/local/%s' "${p}" ;;
  esac
}

run_generator() {
  local args=("$@")
  if command -v docker >/dev/null 2>&1; then
    local docker_args=()
    local i=0
    while [[ ${i} -lt ${#args[@]} ]]; do
      local a="${args[$i]}"
      if [[ "${a}" == "-o" || "${a}" == "-i" ]]; then
        docker_args+=("${a}")
        i=$((i + 1))
        docker_args+=("$(docker_path "${args[$i]}")")
      else
        docker_args+=("${a}")
      fi
      i=$((i + 1))
    done
    docker run --rm \
      -u "$(id -u):$(id -g)" \
      -v "${ROOT}:/local" \
      -v "${TMP_DIR}:/tmp/ogen" \
      -w /local \
      "${DOCKER_IMAGE}" \
      generate \
      -i "/tmp/ogen/openapi.codegen.json" \
      "${docker_args[@]}"
    return
  fi

  if [[ ! -f "${JAR_PATH}" ]]; then
    echo "==> download openapi-generator-cli ${OPENAPI_GENERATOR_VERSION}"
    mkdir -p "$(dirname "${JAR_PATH}")"
    curl -fsSL -o "${JAR_PATH}.partial" "${JAR_URL}"
    mv "${JAR_PATH}.partial" "${JAR_PATH}"
  fi
  java -jar "${JAR_PATH}" generate \
    -i "${SPEC_CODEGEN}" \
    "${args[@]}"
}

strip_generated_secrets() {
  local out_dir="$1"
  if [[ ! -d "${out_dir}" ]]; then
    return 0
  fi
  find "${out_dir}" \( \
    -name '.env' -o -name '.env.*' -o -name 'apiKey*' -o -name '*credentials*.json' \
  \) -type f -print -delete 2>/dev/null || true

  # Drop nested CI / publish helpers the generator scaffolds (not used here).
  rm -rf "${out_dir}/.github" "${out_dir}/.travis.yml" "${out_dir}/git_push.sh"

  python3 - "${out_dir}" <<'PY'
import re, sys
from pathlib import Path
root = Path(sys.argv[1])
patterns = [
    (re.compile(r"YOUR_API_KEY"), "<VULYK_API_TOKEN>"),
    (re.compile(r"special-key"), "<VULYK_API_TOKEN>"),
    (re.compile(r"BEARER TOKEN"), "<VULYK_API_TOKEN>"),
    (re.compile(r'("api_key"\s*:\s*)"[^"]*"'), r'\1"<VULYK_API_TOKEN>"'),
]
exts = {".md", ".py", ".ts", ".java", ".json", ".kt", ".xml"}
for path in root.rglob("*"):
    if not path.is_file() or path.suffix not in exts:
        continue
    try:
        text = path.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        continue
    orig = text
    for cre, repl in patterns:
        text = cre.sub(repl, text)
    if text != orig:
        path.write_text(text, encoding="utf-8")
PY
}

gen_typescript() {
  local out="${CLIENTS_ROOT}/typescript"
  echo "==> generate TypeScript (typescript-fetch) -> ${out}"
  rm -rf "${out}"
  mkdir -p "${out}"
  run_generator \
    -g typescript-fetch \
    -o "${out}" \
    --skip-validate-spec \
    --git-user-id "${GIT_USER_ID}" \
    --git-repo-id "${GIT_REPO_ID}" \
    --additional-properties="npmName=@vulyk/client,npmVersion=${VERSION},supportsES6=true,typescriptThreePlus=true,withInterfaces=true,enumPropertyNaming=original,modelPropertyNaming=original,hideGenerationTimestamp=true,licenseName=AGPL-3.0-only" \
    --global-property=apiTests=false,modelTests=false
  strip_generated_secrets "${out}"
  if [[ -f "${out}/README.md" ]]; then
    mv "${out}/README.md" "${out}/GENERATOR.md"
  fi
  python3 "${ROOT}/scripts/clients_postprocess.py" \
    typescript-package "${out}/package.json" "${VERSION}"
  # Multipart $ref schemas with binary file skip model emit but leave imports.
  python3 "${ROOT}/scripts/clients_postprocess.py" \
    typescript-strip-dangling-models "${out}/src/apis"
}

gen_python() {
  local out="${CLIENTS_ROOT}/python"
  echo "==> generate Python -> ${out}"
  rm -rf "${out}"
  mkdir -p "${out}"
  run_generator \
    -g python \
    -o "${out}" \
    --skip-validate-spec \
    --git-user-id "${GIT_USER_ID}" \
    --git-repo-id "${GIT_REPO_ID}" \
    --additional-properties="packageName=vulyk_client,projectName=vulyk-client,packageVersion=${VERSION},hideGenerationTimestamp=true,library=urllib3" \
    --global-property=apiTests=false,modelTests=false
  strip_generated_secrets "${out}"
  if [[ -f "${out}/README.md" ]]; then
    mv "${out}/README.md" "${out}/GENERATOR.md"
  fi
  if [[ -f "${out}/pyproject.toml" ]]; then
    python3 "${ROOT}/scripts/clients_postprocess.py" \
      python-pyproject "${out}/pyproject.toml" "${VERSION}"
  fi
}

gen_java() {
  local out="${CLIENTS_ROOT}/java"
  echo "==> generate Java (okhttp-gson) -> ${out}"
  rm -rf "${out}"
  mkdir -p "${out}"
  run_generator \
    -g java \
    -o "${out}" \
    --library okhttp-gson \
    --skip-validate-spec \
    --git-user-id "${GIT_USER_ID}" \
    --git-repo-id "${GIT_REPO_ID}" \
    --additional-properties="groupId=io.github.vulyk,artifactId=vulyk-client,artifactVersion=${VERSION},apiPackage=io.github.vulyk.client.api,modelPackage=io.github.vulyk.client.model,invokerPackage=io.github.vulyk.client,hideGenerationTimestamp=true,serializationLibrary=gson,dateLibrary=java8,licenseName=GNU Affero General Public License v3.0,licenseUrl=https://www.gnu.org/licenses/agpl-3.0.html" \
    --global-property=apiTests=false,modelTests=false
  strip_generated_secrets "${out}"
  if [[ -f "${out}/README.md" ]]; then
    mv "${out}/README.md" "${out}/GENERATOR.md"
  fi
  api_client="${out}/src/main/java/io/github/vulyk/client/ApiClient.java"
  if [[ -f "${api_client}" ]]; then
    python3 "${ROOT}/scripts/clients_postprocess.py" java-api-client "${api_client}"
  fi
}

case "${ONLY_LANG}" in
  "")
    gen_typescript
    gen_python
    gen_java
    ;;
  typescript|ts)
    gen_typescript
    ;;
  python|py)
    gen_python
    ;;
  java)
    gen_java
    ;;
  *)
    echo "error: unknown language '${ONLY_LANG}' (use typescript|python|java)" >&2
    exit 1
    ;;
esac

mkdir -p "${CLIENTS_ROOT}"
printf '%s\n' "${OPENAPI_GENERATOR_VERSION}" >"${CLIENTS_ROOT}/.openapi-generator-version"

echo "OK: clients generated under ${CLIENTS_ROOT} (version ${VERSION}, generator ${OPENAPI_GENERATOR_VERSION})"
echo "    regenerate after OpenAPI changes: ./scripts/generate-clients.sh"
