#!/usr/bin/env bash
# affected.sh MOD BINS [BASE_REF] [--headless] [--rate N]:
# Fast per-change scenario runner: runs ONLY contract scenarios affected by the current git diff
# (drawn mode by default so real mouse input and photo checks execute; pass --headless to skip drawn steps).
set -euo pipefail
cd "$(dirname "$0")/../.."
MOD="${1:-rustpower_2}"
BINS="${2:?Usage: scripts/qa/affected.sh MOD BINS [BASE_REF] [extra run_part.py args...]}"
BASE_REF="${3:-HEAD}"
shift 2
[ $# -gt 0 ] && case "$1" in -*) ;; *) BASE_REF="$1"; shift ;; esac
PYTHON="$(scripts/fleet/python.sh 2>/dev/null || command -v python3 || command -v python)"
mkdir -p tmp/qa
exec "$PYTHON" scripts/qa/run_part.py "$MOD" "$BINS" 1/1 --affected "$BASE_REF" --name affected "$@"
