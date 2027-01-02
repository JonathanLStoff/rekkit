#!/usr/bin/env bash
# rerun.sh BINS LIST.json RATE NAME [--drawn] [MOD]: rerun scenarios of LIST ([[blocks], name] pairs) in 3 parallel games.
set -euo pipefail
cd "$(dirname "$0")/../.."
BINS="${1:?Usage: scripts/qa/rerun.sh BINS LIST.json RATE NAME [--drawn] [MOD]}"
LIST="$2"
RATE="$3"
NAME="$4"
MODE="--headless"
MOD="rustpower_2"
shift 4
while [ $# -gt 0 ]; do
  case "$1" in
    --drawn) MODE=""; shift ;;
    *) MOD="$1"; shift ;;
  esac
done
PYTHON="$(scripts/fleet/python.sh 2>/dev/null || command -v python3 || command -v python)"
mkdir -p tmp/qa
for i in 0 1 2; do
  RE=$("$PYTHON" -c "import json,re,sys;l=json.load(open(sys.argv[1]))[int(sys.argv[2])::3];print('|'.join(re.escape(json.dumps([n,b])[1:-1]) for b,n in l) or 'NOTHING')" "$LIST" "$i")
  "$PYTHON" scripts/qa/run_part.py "$MOD" "$BINS" 1/1 $MODE --rate "$RATE" --name "${NAME}${i}" --only "$RE" > "tmp/qa/${NAME}${i}.log" 2>&1 &
done
wait
for i in 0 1 2; do
  grep -h '^  FAIL\|hangs\|Traceback\|actions run\|groups' "tmp/qa/${NAME}${i}.log" | cut -c1-420 || true
done
