#!/usr/bin/env bash
# suite.sh BINS [PREFIX] [MOD] [JOBS]: full headless scenario suite in 12 parts (once per batch).
set -euo pipefail
cd "$(dirname "$0")/../.."
BINS="${1:?Usage: scripts/qa/suite.sh BINS [PREFIX] [MOD] [JOBS]}"
PREFIX="${2:-suite}"
MOD="${3:-redpower_2}"
JOBS="${4:-3}"
PYTHON="$(scripts/fleet/python.sh 2>/dev/null || command -v python3 || command -v python)"
mkdir -p tmp/qa
seq 12 | xargs -P "$JOBS" -I{} sh -c "\"$PYTHON\" scripts/qa/run_part.py \"$MOD\" \"$BINS\" {}/12 --headless --rate 60 --name \"${PREFIX}{}\" > \"tmp/qa/${PREFIX}{}.log\" 2>&1"
for i in $(seq 12); do
  grep -H '^  FAIL\|hangs\|Traceback\|actions run' "tmp/qa/${PREFIX}${i}.log" | cut -c1-380 || true
done
