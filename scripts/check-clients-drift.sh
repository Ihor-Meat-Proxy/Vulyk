#!/usr/bin/env bash
# Deprecated alias: generated clients are no longer committed.
# Prefer ./scripts/check-clients-generate.sh (generate + smoke).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "${ROOT}/scripts/check-clients-generate.sh" "$@"
