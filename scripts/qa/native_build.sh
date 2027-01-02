#!/usr/bin/env bash
# native_build.sh MOD [TAG|COMMIT]: build MOD's 26.4.1 package with the launcher, in a launcher home of its own
# MOD may be several joined with + (rustpower_2+buildrust): one game with all of them.
# A mod that needs one of somebody else's (rustbm: Mekanism) is built with that one from Horizon's list, and one that
# needs one of ours (rekkit_materials) with that one from mods/.
# (X:/rekkit-build/launcher), so the player's Horizon and its instances are never touched.
# A worktree uses the main checkout's launcher home, and one build runs at a time on the machine, beside the games
# (scripts/checkout.py). REKKIT_BUILD_ROOT overrides the home.
set -u; cd "$(dirname "$0")/../.."
PY=$(scripts/fleet/python.sh) || { echo "Python 3.11+ is needed (scripts/fleet/python.sh)"; exit 1; }  # plain `python` can be older
_LOCK_MODE="build"
[ "${REKKIT_BUILD_QUIET:-0}" = "1" ] && _LOCK_MODE="quiet"
case ",${REKKIT_LOCKS_HELD:-}," in *,horizon,*) ;; *) exec "$PY" scripts/checkout.py "$_LOCK_MODE" -- bash scripts/qa/native_build.sh "$@" ;; esac
t(){ s=$SECONDS; echo "## $*"; "$@"; r=$?; echo "## exit=$r $((SECONDS-s))s"; return $r; }
MOD=${1:?Usage: scripts/qa/native_build.sh MOD [TAG]}
BUILD_ROOT="${REKKIT_BUILD_ROOT:-$([ -d /x/rekkit-build ] && echo "X:/rekkit-build" || "$PY" scripts/checkout.py path target/rekkit-build)}"
# The newest nightly this home has ready, so a build starts at once; the first one is this script's own.
TAG=${2:-$(ls "$BUILD_ROOT/launcher" 2>/dev/null | sed -n 's/^prepared-\(nightly-.*\)$/\1/p' | sort | tail -n 1)}
TAG=${TAG:-nightly-2026-12-27-050b304}
export HORIZON_LAUNCHER_HOME="$BUILD_ROOT/launcher" HORIZON_HOME="$BUILD_ROOT/launcher-game"
export CARGO_BUILD_JOBS="$("$PY" scripts/checkout.py jobs 2)"  # half the cores
export HORIZON_TELEMETRY_URL=off HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_DISCORD=1; unset CARGO_TARGET_DIR
EXE=""; case "$(uname -s 2>/dev/null)" in MINGW*|MSYS*|CYGWIN*) EXE=".exe" ;; esac
L="$BUILD_ROOT/horizon-target/debug/horizon-launcher$EXE"
# The launcher is a workspace of its own (horizon/launcher); its build goes outside horizon/, which stays untouched.
[ -x "$L" ] || t cargo build --locked --manifest-path "$("$PY" scripts/checkout.py path horizon)/launcher/Cargo.toml" -p horizon-launcher --target-dir "$BUILD_ROOT/horizon-target" || exit 1
mkdir -p $HORIZON_LAUNCHER_HOME $HORIZON_HOME tmp/qa
# A full commit means the published nightly made from it: a release is pinned to a commit.
if [[ "$TAG" =~ ^[0-9a-f]{40}$ ]]; then
  REV="$TAG"
  TAG=$({ "$L" versions --installed; "$L" versions; } 2>/dev/null | grep -oE "nightly-[0-9]{4}-[0-9]{2}-[0-9]{2}-${REV:0:7}" | head -n 1)
  [ -n "$TAG" ] || { echo "native_build: Horizon has no published nightly for $REV, so players could not build this mod"; exit 1; }
fi
"$L" versions --installed | grep "$TAG" > /dev/null || t "$L" install "$TAG" || exit 1
[ -f $HORIZON_LAUNCHER_HOME/prepared-$TAG ] || { t "$L" prepare --version "$TAG" && touch $HORIZON_LAUNCHER_HOME/prepared-$TAG; } || exit 1
SET_KEY="$MOD"
[ ${#SET_KEY} -gt 60 ] && SET_KEY="set-$(printf '%s' "$MOD" | "$PY" -c 'import hashlib,sys; print(hashlib.sha1(sys.stdin.read().encode()).hexdigest()[:12])')"
FOLDER="target/package/$MOD"
NEEDED=$("$PY" scripts/needed_mods.py "$MOD") || exit 1
OURS=$("$PY" scripts/needed_mods.py --ours "$MOD" | tr -d '\r') || exit 1
[ "${MOD#*+}" = "$MOD" ] && [ -z "$NEEDED$OURS" ] || { FOLDER="target/package_sets/$SET_KEY"; rm -r "$FOLDER" 2>/dev/null; mkdir -p "$FOLDER"; }
for ONE in ${MOD//+/ } $OURS; do
  t "$PY" scripts/package_hooks.py "$ONE" "${TAG##*-}" || exit 1
  t "$L" native-lock "target/package/$ONE" --update-lock || exit 1
  [ "$FOLDER" = "target/package/$MOD" ] || cp -r "target/package/$ONE" "$FOLDER/$ONE" || exit 1
done
[ -z "$NEEDED" ] || t "$PY" scripts/needed_mods.py "$MOD" "$FOLDER" || exit 1
# Windows: Rust's own mingw linker has no imm32, version or dinput8 import library, which the game needs;
# the launcher's full MinGW-w64 (unpacked by native-lock or a first build) does. gcc reads LIBRARY_PATH.
for D in "$HORIZON_LAUNCHER_HOME"/rust/*-pc-windows-gnu/mingw64/x86_64-w64-mingw32/lib; do
  [ -d "$D" ] && export LIBRARY_PATH="$(cygpath -m "$D")"
done
# This step takes minutes: its output is shown as it comes, and kept for the line below.
LOG="tmp/qa/native_build_${SET_KEY}.log"
echo "## compiling the game with the mods; this is the long step"
t "$PY" scripts/checkout.py build -- "$L" native-build "$FOLDER" --version "$TAG" --trust-native-code 2>&1 | tee "$LOG"; R=${PIPESTATUS[0]}
[ $R = 0 ] || exit $R
# The suite and the probes read which build to run from here.
BUILT=$(grep -oE '^native-[0-9a-f-]+ built' "$LOG" | cut -d' ' -f1)
[ -n "$BUILT" ] || { echo "native_build: the launcher did not say which build it made"; exit 1; }
echo "$HORIZON_LAUNCHER_HOME/versions/$BUILT" > "tmp/qa/bins_${SET_KEY}.txt"
