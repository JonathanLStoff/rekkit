#!/usr/bin/env bash
# Apply a mod's native bundle to the pinned horizon submodule (copy) and cargo-check horizon-client.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
PYTHON="$(scripts/fleet/python.sh 2>/dev/null || command -v python3 || command -v python)"
MOD="${1:-rustpower_2}"
REV="$(git -C "$ROOT/horizon" rev-parse HEAD)"
OUT="$ROOT/target/e2e/hookcheck"
rm -rf "$OUT/incoming" "$OUT/fresh"
mkdir -p "$OUT/incoming" "$OUT/src"
cp -R "mods/$MOD/native/mixins/$MOD" "$OUT/incoming/$MOD"
"$PYTHON" -c "import pathlib,re,sys;p=pathlib.Path(sys.argv[1]);p.write_text(re.sub(r'(horizon_revision\s*=\s*\")[0-9a-f]+\"',r'\g<1>'+sys.argv[2]+'\"',p.read_text()))" "$OUT/incoming/$MOD/horizon-mixin.toml" "$REV"
SRC="$OUT/base-$REV"
if [ ! -d "$SRC" ]; then
  git clone -q "$ROOT/horizon" "$SRC" && git -C "$SRC" checkout -q "$REV"
fi
MIXINS_BIN="$(ls "$ROOT"/target/e2e/tools/*/bin/horizon-mixins* 2>/dev/null | head -n 1)"
"$MIXINS_BIN" apply --workspace "$SRC" --mods "$OUT/incoming" --out "$OUT/fresh"
cp -a "$OUT/fresh/." "$OUT/src/"
cd "$OUT/src" && CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=1 CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$OUT/target}" cargo check -p horizon-client 2>&1
