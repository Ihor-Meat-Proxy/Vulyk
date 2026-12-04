#!/usr/bin/env bash
# Regression (#437): install.sh must dispatch modes via cmd_* helpers,
# not a long MODE if-chain in Main. Fails on the pre-refactor layout.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
pass() { printf 'ok: %s\n' "$*"; }

INSTALL="${ROOT}/scripts/install.sh"
[[ -f "${INSTALL}" ]] || die "missing ${INSTALL}"

# Modes the operator docs / usage advertise (hyphens map to underscores in cmd_*).
MODES=(
  compose
  prod
  dev
  setup
  check
  helm-template
  perf-smoke
  upgrade
  backup
  restore
  rollback
  config-export
  config-import
)

for mode in "${MODES[@]}"; do
  fn="cmd_${mode//-/_}"
  grep -qE "^${fn}\\(\\) \\{" "${INSTALL}" \
    || die "missing ${fn}() - extract mode body out of Main (#437)"
done
pass "each mode has a cmd_* function"

# After the Main marker, forbid per-mode if-chains (the structural smell).
# Allow RELEASE_VERSION / unknown-mode validation only.
main_if_count="$(
  awk '
    /^# Main$/ { main=1; next }
    main && /if \[\[ "\$\{MODE\}" ==/ { c++ }
    END { print c+0 }
  ' "${INSTALL}"
)"
[[ "${main_if_count}" -eq 0 ]] \
  || die "Main still has ${main_if_count} MODE if-chain(s); use case -> cmd_* (#437)"
pass "Main has no MODE if-chain"

# Require a case dispatch that calls cmd_* (not only the validate-only case).
grep -qE 'case "\$\{MODE\}" in' "${INSTALL}" || die 'missing MODE case'
awk '
  /^# Main$/ { main=1; next }
  main && /case "\$\{MODE\}" in/ { cases++ }
  main && /cmd_[a-z_]+/ { calls++ }
  END {
    if (cases < 1) exit 2
    if (calls < 8) exit 3
  }
' "${INSTALL}" || {
  rc=$?
  if [[ $rc -eq 2 ]]; then die "Main missing MODE case dispatch"; fi
  if [[ $rc -eq 3 ]]; then die "Main case must invoke cmd_* helpers"; fi
  die "awk failed"
}
pass "Main dispatches via case -> cmd_*"

# Upgrade path must stay intact (stopped-API-tolerant preflight + env sync).
grep -q 'cmd_upgrade()' "${INSTALL}" || die "cmd_upgrade missing"
grep -q 'merge_env_defaults_for_upgrade' "${INSTALL}" || die "upgrade env sync missing"
grep -q 'api_reported_version' "${INSTALL}" || die "api_reported_version missing"
pass "upgrade helpers still present"

echo "OK: install.sh mode dispatch structure (#437)"
