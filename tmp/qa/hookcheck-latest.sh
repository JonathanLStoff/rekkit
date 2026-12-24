#!/bin/sh
# Apply redpower_2's native bundle to the newest upstream Horizon (target/horizon-latest) and cargo-check it.
cd /Users/jonathanstoff/Desktop/Scripts/other/rekkit || exit 1
MOD=${1:-redpower_2}
SRC=$PWD/target/horizon-latest
REV=$(git -C "$SRC" rev-parse HEAD) || exit 1
OUT=$PWD/target/e2e/hookcheck-latest
rm -r "$OUT/incoming" "$OUT/fresh" 2>/dev/null
mkdir -p "$OUT/incoming" "$OUT/src"
cp -R mods/$MOD/native/mixins/$MOD "$OUT/incoming/$MOD"
sed -i '' -E "s/(horizon_revision *= *\")[0-9a-f]+\"/\1$REV\"/" "$OUT/incoming/$MOD/horizon-mixin.toml"
target/e2e/tools/3f99a5c60dfa/bin/horizon-mixins apply --workspace "$SRC" --mods "$OUT/incoming" --out "$OUT/fresh" || exit 1
rsync -a --checksum --delete "$OUT/fresh/" "$OUT/src/"
cd "$OUT/src" && CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=1 CARGO_TARGET_DIR="$OUT/target" cargo check -p horizon-client 2>&1
