#!/bin/sh
# rerun.sh BINS LIST.json RATE NAME: the scenarios of LIST ([[blocks], name] pairs) in three games at once.
cd "$(dirname "$0")/../.." || exit 1
for i in 0 1 2; do
  RE=$(python3.13 -c "import json,re,sys;l=json.load(open('$2'))[$i::3];print('|'.join(re.escape(json.dumps([n,b])[1:-1]) for b,n in l) or 'NOTHING')")
  python3.13 tmp/qa/run_part.py redpower_2 "$1" 1/1 --headless --rate "$3" --name "$4$i" --only "$RE" > "tmp/qa/$4$i.log" 2>&1 &
done
wait
for i in 0 1 2; do grep -h '^  FAIL\|hangs\|Traceback\|actions run\|groups' "tmp/qa/$4$i.log" | cut -c1-420; done
