#!/bin/bash
# Formats and lints one mod's rules and hooks: bash scripts/qa/lint_hooks.sh <mod>
cd "$(dirname "$0")/../.." || exit 1
set -a; . ./.env; set +a
for part in "mods/$1" "mods/$1/hooks"; do cargo fmt --manifest-path "$part/Cargo.toml"; done
log="tmp/qa/lint_$1.log"
timeout 110 cargo clippy -j 2 --message-format short --manifest-path "mods/$1/hooks/Cargo.toml" -- -D warnings > "$log" 2>&1
code=$?
grep -E "error|warning" "$log" | head -60
echo "lint $1: exit $code"; exit $code
