#!/usr/bin/env bash
# Fail if the main frontend JS bundle grows more than 10% vs a base ref,
# or exceeds absolute raw/gzip ceilings (post route-level code splitting).
#
# Env:
#   BUNDLE_BASE_REF   git ref to compare (default: origin/main)
#   BUNDLE_GROWTH_MAX fraction allowed growth (default: 0.10)
#   BUNDLE_MAX_BYTES  absolute raw ceiling for main index-*.js (default below)
#   BUNDLE_MAX_GZIP_BYTES absolute gzip ceiling (default below)
#   BUNDLE_SKIP_BASE_BUILD=1  compare against BUNDLE_BASE_BYTES instead
#   BUNDLE_BASE_BYTES         baseline raw byte size (when skipping rebuild)
#   BUNDLE_SKIP_ABSOLUTE=1    skip absolute ceilings (growth-only)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

BASE_REF="${BUNDLE_BASE_REF:-origin/main}"
MAX_GROWTH="${BUNDLE_GROWTH_MAX:-0.10}"
# After React.lazy route splitting (#536): main entry must stay far below the
# pre-split ~1.67 MB / ~450 KB gzip monolith. Measured ~366 KB / ~103 KB gzip;
# defaults leave ~60-90% headroom for shared deps without allowing a monolith.
MAX_BYTES="${BUNDLE_MAX_BYTES:-700000}"
MAX_GZIP_BYTES="${BUNDLE_MAX_GZIP_BYTES:-200000}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "error: missing '$1'" >&2
    exit 1
  fi
}

need_cmd npm
need_cmd node
need_cmd git

measure_main_bundle() {
  local dist_dir="$1"
  node - "$dist_dir" <<'NODE'
const fs = require('fs')
const path = require('path')
const zlib = require('zlib')
const dir = path.join(process.argv[2], 'assets')
if (!fs.existsSync(dir)) {
  console.error('missing assets dir:', dir)
  process.exit(1)
}
const files = fs.readdirSync(dir)
  .filter((f) => /^index-.*\.js$/.test(f))
  .map((f) => {
    const p = path.join(dir, f)
    const buf = fs.readFileSync(p)
    return {
      f,
      bytes: buf.length,
      gzip: zlib.gzipSync(buf, { level: 9 }).length,
    }
  })
  .sort((a, b) => b.bytes - a.bytes)
if (!files.length) {
  console.error('no index-*.js bundle in', dir)
  process.exit(1)
}
const main = files[0]
process.stdout.write(`${main.bytes} ${main.gzip}`)
process.stderr.write(
  `main bundle ${main.f}: ${main.bytes} bytes raw / ${main.gzip} bytes gzip\n`,
)
NODE
}

build_frontend() {
  local workdir="$1"
  (
    if [[ ! -d "${workdir}/frontend/node_modules" ]]; then
      (cd "${workdir}" && ./scripts/npm-ci-secure.sh frontend --silent)
    fi
    cd "${workdir}/frontend"
    npm run build
  )
}

echo "==> build current frontend"
build_frontend "${ROOT}"
read -r CURRENT_BYTES CURRENT_GZIP <<<"$(measure_main_bundle "${ROOT}/frontend/dist")"
echo "current: ${CURRENT_BYTES} bytes raw / ${CURRENT_GZIP} bytes gzip"

if [[ "${BUNDLE_SKIP_ABSOLUTE:-}" != "1" ]]; then
  python3 - "${CURRENT_BYTES}" "${CURRENT_GZIP}" "${MAX_BYTES}" "${MAX_GZIP_BYTES}" <<'PY'
import sys
cur, gzip_b, max_raw, max_gzip = (int(x) for x in sys.argv[1:])
ok = True
if cur > max_raw:
    print(
        f"error: main JS raw size {cur} exceeds absolute budget {max_raw} bytes",
        file=sys.stderr,
    )
    ok = False
if gzip_b > max_gzip:
    print(
        f"error: main JS gzip size {gzip_b} exceeds absolute budget {max_gzip} bytes",
        file=sys.stderr,
    )
    ok = False
if not ok:
    raise SystemExit(1)
print(
    f"OK: absolute budget "
    f"(raw <={max_raw}, gzip <={max_gzip})"
)
PY
fi

if [[ "${BUNDLE_SKIP_BASE_BUILD:-}" == "1" ]]; then
  if [[ -z "${BUNDLE_BASE_BYTES:-}" ]]; then
    echo "error: BUNDLE_SKIP_BASE_BUILD requires BUNDLE_BASE_BYTES" >&2
    exit 2
  fi
  BASE_BYTES="${BUNDLE_BASE_BYTES}"
  echo "base (provided): ${BASE_BYTES} bytes"
else
  if ! git rev-parse --verify "${BASE_REF}" >/dev/null 2>&1; then
    echo "OK: base ref ${BASE_REF} missing; skipping growth gate (first run)"
    exit 0
  fi
  BASE_SHA="$(git rev-parse "${BASE_REF}")"
  HEAD_SHA="$(git rev-parse HEAD)"
  if [[ "${BASE_SHA}" == "${HEAD_SHA}" ]]; then
    echo "OK: HEAD is ${BASE_REF}; no growth to compare"
    exit 0
  fi

  WORKTREE="$(mktemp -d /tmp/vulyk-bundle-base.XXXXXX)"
  cleanup() { git worktree remove --force "${WORKTREE}" 2>/dev/null || rm -rf "${WORKTREE}"; }
  trap cleanup EXIT

  echo "==> build baseline frontend (${BASE_REF} @ ${BASE_SHA})"
  git worktree add --detach "${WORKTREE}" "${BASE_SHA}"
  # Reuse node_modules from current tree when lockfile matches.
  if [[ -f "${ROOT}/frontend/package-lock.json" ]] \
    && cmp -s "${ROOT}/frontend/package-lock.json" "${WORKTREE}/frontend/package-lock.json" \
    && [[ -d "${ROOT}/frontend/node_modules" ]]; then
    ln -s "${ROOT}/frontend/node_modules" "${WORKTREE}/frontend/node_modules"
  fi
  build_frontend "${WORKTREE}"
  read -r BASE_BYTES _BASE_GZIP <<<"$(measure_main_bundle "${WORKTREE}/frontend/dist")"
  echo "base: ${BASE_BYTES} bytes"
fi

python3 - "${CURRENT_BYTES}" "${BASE_BYTES}" "${MAX_GROWTH}" <<'PY'
import sys
cur, base, max_g = int(sys.argv[1]), int(sys.argv[2]), float(sys.argv[3])
if base <= 0:
    raise SystemExit("base bundle size must be > 0")
growth = (cur - base) / base
pct = growth * 100
print(f"growth: {pct:+.2f}% (limit {max_g*100:.0f}%)")
if growth > max_g + 1e-12:
    raise SystemExit(
        f"error: main JS bundle grew {pct:.2f}% "
        f"({base} -> {cur} bytes); limit is {max_g*100:.0f}%"
    )
print("OK: bundle size within budget")
PY
