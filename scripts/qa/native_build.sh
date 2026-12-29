#!/usr/bin/env bash
# native_build.sh MOD [TAG] [--final]: build MOD's 26.4.1 package with the launcher, in a launcher home of its own
# MOD may be several joined with + (rustpower_2+buildrust): one game with all of them.
# (X:/rekkit-build/launcher), so the player's Horizon and its instances are never touched.
# A worktree uses the main checkout's launcher home, and one build runs at a time on the machine, beside the games
# (scripts/checkout.py). REKKIT_BUILD_ROOT overrides the home.
# When only data (recipes, tags, textures...) changed since a build, that build gets the new files at once: no compile, no
# waiting for a turn (scripts/qa/data_build.py; REKKIT_FULL_BUILD=1 compiles anyway).
# --final: the build that ships. It moves the versions first (scripts/version_sync.py); every other build leaves them,
# since a new version recompiles the mod.
set -u; cd "$(dirname "$0")/../.."
PY=$(scripts/fleet/python.sh) || { echo "Python 3.11+ is needed (scripts/fleet/python.sh)"; exit 1; }  # plain `python` can be older
FINAL=0; ARGS=()
for A; do [ "$A" = --final ] && FINAL=1 || ARGS+=("$A"); done
set -- ${ARGS[@]+"${ARGS[@]}"}
MOD=${1:?Usage: scripts/qa/native_build.sh MOD [TAG] [--final]}
t(){ s=$SECONDS; echo "## $*"; "$@"; r=$?; echo "## exit=$r $((SECONDS-s))s"; return $r; }
BUILD_ROOT="${REKKIT_BUILD_ROOT:-$([ -d /x/rekkit-build ] && echo "X:/rekkit-build" || "$PY" scripts/checkout.py path target/rekkit-build)}"
# The newest nightly this home has ready, so a build starts at once; the first one is this script's own.
TAG=${2:-$(ls "$BUILD_ROOT/launcher" 2>/dev/null | sed -n 's/^prepared-\(nightly-.*\)$/\1/p' | sort | tail -n 1)}
TAG=${TAG:-nightly-2026-12-27-050b304}
if [ $FINAL = 1 ]; then
  for ONE in ${MOD//+/ } rekkit_core; do "$PY" scripts/version_sync.py --mod "$ONE" || exit 1; done
fi
mkdir -p tmp/qa
if [ "${REKKIT_FULL_BUILD:-0}" != 1 ] && [ -z "${REKKIT_COMPILING:-}" ]; then
  BUILT=$("$PY" scripts/qa/data_build.py "$MOD" "$TAG" "$BUILD_ROOT"); R=$?
  [ $R = 0 ] && { echo "$BUILT" > "tmp/qa/bins_$MOD.txt"; echo "${BUILT##*/} ready: $BUILT"; exit 0; }
  [ $R = 3 ] || exit $R
fi
export REKKIT_COMPILING=1  # past this point the script starts itself again under the lock
TOOLS=$("$PY" scripts/build_tools.py --export) || exit 1
eval "$TOOLS"
_LOCK_MODE="build"
[ "${REKKIT_BUILD_QUIET:-0}" = "1" ] && _LOCK_MODE="quiet"
case ",${REKKIT_LOCKS_HELD:-}," in *,horizon,*) ;; *) exec "$PY" scripts/checkout.py "$_LOCK_MODE" -- bash scripts/qa/native_build.sh "$MOD" "$TAG" ;; esac
export HORIZON_LAUNCHER_HOME="$BUILD_ROOT/launcher" HORIZON_HOME="$BUILD_ROOT/launcher-game"
export CARGO_BUILD_JOBS="$("$PY" scripts/checkout.py jobs 2)"  # half the cores
export HORIZON_TELEMETRY_URL=off HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_DISCORD=1; unset CARGO_TARGET_DIR
EXE=""; case "$(uname -s 2>/dev/null)" in MINGW*|MSYS*|CYGWIN*) EXE=".exe" ;; esac
L="$BUILD_ROOT/horizon-target/debug/horizon-launcher$EXE"
# The launcher is a workspace of its own (horizon/launcher); its build goes outside horizon/, which stays untouched.
[ -x "$L" ] || t cargo build --locked --manifest-path "$("$PY" scripts/checkout.py path horizon)/launcher/Cargo.toml" -p horizon-launcher --target-dir "$BUILD_ROOT/horizon-target" || exit 1
mkdir -p $HORIZON_LAUNCHER_HOME $HORIZON_HOME
"$L" versions --installed | grep "$TAG" > /dev/null || t "$L" install "$TAG" || exit 1
[ -f $HORIZON_LAUNCHER_HOME/prepared-$TAG ] || { t "$L" prepare --version "$TAG" && touch $HORIZON_LAUNCHER_HOME/prepared-$TAG; } || exit 1
FOLDER="target/package/$MOD"
[ "${MOD#*+}" = "$MOD" ] || { FOLDER="target/package_sets/$MOD"; rm -r "$FOLDER" 2>/dev/null; mkdir -p "$FOLDER"; }
for ONE in ${MOD//+/ }; do
  t "$PY" scripts/package_hooks.py "$ONE" "${TAG##*-}" || exit 1
  t "$L" native-lock "target/package/$ONE" --update-lock || exit 1
  [ "$FOLDER" = "target/package/$MOD" ] || cp -r "target/package/$ONE" "$FOLDER/$ONE" || exit 1
done
# Windows: Rust's own mingw linker has no imm32, version or dinput8 import library, which the game needs;
# the launcher's full MinGW-w64 (unpacked by native-lock or a first build) does. gcc reads LIBRARY_PATH.
for D in "$HORIZON_LAUNCHER_HOME"/rust/*-pc-windows-gnu/mingw64/x86_64-w64-mingw32/lib; do
  [ -d "$D" ] && export LIBRARY_PATH="$(cygpath -m "$D")"
done
OUT=$(t "$PY" scripts/checkout.py build -- "$L" native-build "$FOLDER" --version "$TAG" --trust-native-code 2>&1); R=$?
echo "$OUT"
[ $R = 0 ] || exit $R
# The suite and the probes read which build to run from here.
BUILT=$(grep -oE '^native-[0-9a-f-]+ built' <<< "$OUT" | cut -d' ' -f1)
[ -n "$BUILT" ] || { echo "native_build: the launcher did not say which build it made"; exit 1; }
echo "$HORIZON_LAUNCHER_HOME/versions/$BUILT" > "tmp/qa/bins_$MOD.txt"
"$PY" scripts/qa/prune_builds.py "$BUILD_ROOT" || true  # old builds: the 3 newest of each set of mods stay
