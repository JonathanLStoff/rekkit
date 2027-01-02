#!/bin/sh
# suite.sh BINS PREFIX: the whole headless scenario suite in twelve parts, three games at a time.
cd "$(dirname "$0")/../.." || exit 1
seq 12 | xargs -P 2 -I{} sh -c "python3.13 tmp/qa/run_part.py redpower_2 $1 {}/12 --headless --rate 60 --name $2{} > tmp/qa/$2{}.log 2>&1"
for i in $(seq 12); do grep -H '^  FAIL\|hangs\|Traceback\|actions run' "tmp/qa/$2$i.log" | cut -c1-380; done
