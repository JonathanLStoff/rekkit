#!/usr/bin/env bash
# native_build.sh MOD [TAG]: build MOD's 26.4.1 package with the launcher, in a launcher home of its own
# MOD may be several joined with + (rustpower_2+buildrust): one game with all of them.
# (X:/rekkit-build/launcher), so the player's Horizon and its instances are never touched.
set -u; cd "$(dirname "$0")/../.."
MOD=${1:?Usage: scripts/qa/native_build.sh MOD [TAG]}
TAG=${2:-nightly-2026-12-25-0342a42}
export HORIZON_LAUNCHER_HOME=X:/rekkit-build/launcher HORIZON_HOME=X:/rekkit-build/launcher-game
export HORIZON_TELEMETRY_URL=off HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_DISCORD=1; unset CARGO_TARGET_DIR
L=X:/rekkit-build/horizon-target/debug/horizon-launcher.exe  # built from horizon/launcher: released ones refuse newer block files
t(){ s=$SECONDS; echo "## $*"; "$@"; r=$?; echo "## exit=$r $((SECONDS-s))s"; return $r; }
mkdir -p $HORIZON_LAUNCHER_HOME $HORIZON_HOME
"$L" versions --installed | grep -q "$TAG" || t "$L" install "$TAG" || exit 1
[ -f $HORIZON_LAUNCHER_HOME/prepared-$TAG ] || { t "$L" prepare --version "$TAG" && touch $HORIZON_LAUNCHER_HOME/prepared-$TAG; } || exit 1
FOLDER="target/package/$MOD"
[ "${MOD#*+}" = "$MOD" ] || { FOLDER="target/package_sets/$MOD"; rm -r "$FOLDER" 2>/dev/null; mkdir -p "$FOLDER"; }
for ONE in ${MOD//+/ }; do
  t python scripts/package_hooks.py "$ONE" "${TAG##*-}" || exit 1
  t "$L" native-lock "target/package/$ONE" --update-lock || exit 1
  [ "$FOLDER" = "target/package/$MOD" ] || cp -r "target/package/$ONE" "$FOLDER/$ONE" || exit 1
done
OUT=$(t "$L" native-build "$FOLDER" --version "$TAG" --trust-native-code 2>&1); R=$?
echo "$OUT"
[ $R = 0 ] || exit $R
# The suite and the probes read which build to run from here.
echo "$HORIZON_LAUNCHER_HOME/versions/$(grep -oE '^native-[0-9a-f-]+ built' <<< "$OUT" | cut -d' ' -f1)" > "tmp/qa/bins_$MOD.txt"
