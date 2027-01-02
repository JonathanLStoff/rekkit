#!/usr/bin/env bash
# live.sh MOD...: build each mod with the launcher, one after another, then run each one's full live suite.
# Results: tmp/qa/native_<mod>.log, tmp/qa/suite_<mod>.txt, tmp/qa/part_<mod>_<n>.json; BINS in tmp/qa/bins_<mod>.txt.
set -u; cd "$(dirname "$0")/../.."
for MOD in "$@"; do
  bash scripts/qa/native_build.sh "$MOD" > "tmp/qa/native_$MOD.log" 2>&1 || { echo "$MOD: BUILD FAILED"; continue; }
  B=$(cat "tmp/qa/bins_$MOD.txt")
  bash scripts/qa/suite.sh "$B" "${MOD}_" "$MOD" 3 > "tmp/qa/suite_$MOD.txt" 2>&1
  echo "$MOD: $(grep -hc ' actions run' "tmp/qa/suite_$MOD.txt") of 12 parts reported"
done
