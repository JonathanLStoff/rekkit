#!/usr/bin/env bash
# suite.sh BINS [PREFIX] [MOD] [JOBS]: full headless scenario suite in 12 parts (once per batch).
# ONLY=names.txt suite.sh ...: only those scenarios (`suite_report.py OLDPREFIX --names` writes a run's failed ones).
# WITH=a,b suite.sh BINS ...: beside those mods, in a game built with them all (native_build.sh MOD+a+b).
set -euo pipefail
cd "$(dirname "$0")/../.."
BINS="${1:?Usage: scripts/qa/suite.sh BINS [PREFIX] [MOD] [JOBS]}"
PREFIX="${2:-suite}"
MOD="${3:-rustpower_2}"
JOBS="${4:-3}"
PYTHON="$(scripts/fleet/python.sh 2>/dev/null || command -v python3 || command -v python)"
mkdir -p tmp/qa
# Two part games beside the suite are fine (a worker's run_part); three mean another suite.
running_parts=0
if command -v powershell >/dev/null 2>&1; then
  running_parts="$(powershell -NoProfile -Command "@(Get-CimInstance Win32_Process -Filter \"Name='horizon-client.exe'\" | ? CommandLine -match 'E2E_part_').Count" | tr -d '\r')"
elif command -v pgrep >/dev/null 2>&1; then
  running_parts="$(pgrep -fc 'horizon-client.*E2E_part_' 2>/dev/null || echo 0)"
fi
if [ "${running_parts:-0}" -gt 2 ]; then
  echo "suite.sh: another suite's games are running; two suites at once use up the memory" >&2
  exit 75
fi
for n in $(seq 12); do rm -f "tmp/qa/part_$PREFIX$n.json" "tmp/qa/$PREFIX$n.log" "tmp/qa/trace_$PREFIX$n".jsonl "tmp/qa/trace_$PREFIX$n"[a-z].jsonl; done  # else an old run's results are counted
part() {
  "$PYTHON" scripts/qa/run_part.py "$MOD" "$BINS" "$1/12" --headless --rate 60 ${ONLY:+--only "@$ONLY"} ${WITH:+--with "$WITH"} --name "$PREFIX$1" > "tmp/qa/$PREFIX$1.log" 2>&1
}
run() {
  # Games that start together can lose a race for the resource packs and die at launch: one more try.
  part "$1"
  if grep -q "before opening the control socket" "tmp/qa/$PREFIX$1.log"; then part "$1"; fi
}
export -f part run
export PYTHON MOD BINS PREFIX ONLY="${ONLY:-}" WITH="${WITH:-}"
seq 12 | xargs -P "$JOBS" -I{} bash -c "run {}" || true  # the report says what failed
for i in $(seq 12); do
  grep -H '^  FAIL\|hangs\|Traceback\|actions run' "tmp/qa/${PREFIX}${i}.log" | cut -c1-380 || true
done
