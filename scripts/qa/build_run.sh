#!/usr/bin/env bash
# build_run.sh MOD TAG NAME=REGEX...: build MOD's package (native_build.sh), then run each REGEX of scenarios in a game of
# its own, all at once, and print what failed. TAG "-" skips the build. At most 3 NAMEs: each is a whole game.
set -u; cd "$(dirname "$0")/../.."
MOD=$1 TAG=$2; shift 2
LOG="tmp/qa/${MOD}_build.log"
[ "$TAG" = - ] || bash scripts/qa/native_build.sh "$MOD" "$TAG" > "$LOG" 2>&1 || { grep -E '^error|-->' "$LOG" | head -20; exit 1; }
BINS=$(cat "tmp/qa/bins_$MOD.txt"); echo "build ${BINS##*-}"
for PAIR; do
  python scripts/qa/run_part.py "$MOD" "$BINS" 1/1 --name "${PAIR%%=*}" --only "${PAIR#*=}" --headless --rate 60 > "tmp/qa/run_${PAIR%%=*}.out" 2>&1 &
done; wait
for PAIR; do echo "== ${PAIR%%=*}"; grep -E '^\s+FAIL 10|FAILED:|PASSED:' "tmp/qa/run_${PAIR%%=*}.out" | cut -c1-330; done
