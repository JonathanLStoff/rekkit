#!/bin/sh
# Regenerate runtime.rs, format, compile-check in Horizon.
cd /Users/jonathanstoff/Desktop/Scripts/other/rekkit || exit 1
M=mods/redpower_2
python3.13 $M/native/gen_runtime.py >/dev/null || exit 1
for f in $M/native/*.rs $M/native/mixins/redpower_2/*.rs; do
  case $f in */runtime.rs) ;; *) rustfmt --edition 2024 "$f" || exit 1 ;; esac
done
python3.13 $M/native/gen_runtime.py || exit 1
sh tmp/qa/hookcheck.sh > tmp/qa/hookcheck.log 2>&1
r=$?
echo "compile exit $r"
grep -E '^error' -A14 tmp/qa/hookcheck.log | head -60
exit $r
