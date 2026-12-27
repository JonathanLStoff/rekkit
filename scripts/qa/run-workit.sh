#!/usr/bin/env bash
# make workit: End-to-end contributor workflow for Rekkit:
#   0. Cross-platform preflight + auto-bootstrap (`scripts/preflight.py` + `scripts/setup.py`)
#      Checks Python 3.11+ & Minecraft 26.4.1 upfront; auto-installs Git, C linker, Rust, JDK 25,
#      Claude Code, Pillow, make, rsvg-convert, issuectl, submodule, modpacks, Horizon & resources.
#   1. Run `make swam-inf` (Opus 5.6 orchestrator + Haiku workers) until a mod completes
#   2. Prompt for Rust-themed name switch (`scripts/rename_mod.py`)
#   3. Run asset replacement (`scripts/qa/run-assets.sh`, default Claude; ASSET_TOOL=agy for agy)
#   4. Capture verified screenshots into `mods/<new_mod>/screenshots/` (`scripts/registry_bundle.py`)
#   5. Repeat for the next mod until interrupted or usage limit is hit
set -uo pipefail

MOD_ARG="${MOD:-}"
ASSET_TOOL="${ASSET_TOOL:-claude}"
LIMIT_WAIT_SECONDS="${LIMIT_WAIT_SECONDS:-18000}"
DRY_RUN="${DRY_RUN:-0}"
ALLOW_NO_MC="${ALLOW_NO_MC:-0}"

while [ $# -gt 0 ]; do
  case "$1" in
    --mod) MOD_ARG="$2"; shift 2 ;;
    --asset-tool) ASSET_TOOL="$2"; shift 2 ;;
    --limit-wait-seconds) LIMIT_WAIT_SECONDS="$2"; shift 2 ;;
    --no-limit-wait) LIMIT_WAIT_SECONDS=0; shift ;;
    --allow-no-minecraft) ALLOW_NO_MC=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

# Make sure user-local Cargo / Python / Homebrew bins are on PATH.
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

QA_DIR="$ROOT/tmp/qa"
mkdir -p "$QA_DIR"

echo "=== [workit] Step 0: Preflight & environment bootstrap ==="
PYTHON="$("$ROOT/scripts/fleet/python.sh" 2>/dev/null || true)"
if [ -z "$PYTHON" ]; then
  echo "ERROR: Python 3.11+ is required before running workit." >&2
  echo "  Windows: winget install Python.Python.3.13" >&2
  echo "  macOS:   brew install python@3.13  (or https://www.python.org/downloads/)" >&2
  echo "  Linux:   sudo apt install python3.12" >&2
  exit 1
fi

PREFLIGHT_ENV="$QA_DIR/preflight.env"
if [ "${REKKIT_PREFLIGHT_DONE:-0}" != "1" ]; then
  pf_args=(--asset-tool "$ASSET_TOOL" --write-env "$PREFLIGHT_ENV")
  if [ "$DRY_RUN" = 1 ]; then
    pf_args+=(--dry-run)
  else
    pf_args+=(--bootstrap)
  fi
  [ "$ALLOW_NO_MC" = 1 ] && pf_args+=(--allow-no-minecraft)
  "$PYTHON" "$ROOT/scripts/preflight.py" "${pf_args[@]}" || exit 1
fi
# Source refreshed PATH / JAVA_HOME / HORIZON_MINECRAFT_DIR from preflight
[ -f "$PREFLIGHT_ENV" ] && source "$PREFLIGHT_ENV"

if [ -z "${CARGO_TARGET_DIR:-}" ] && [ -f "$ROOT/.env" ]; then
  env_ctd="$(grep -E '^[[:space:]]*CARGO_TARGET_DIR=' "$ROOT/.env" | tail -n 1 | cut -d= -f2- | tr -d '\r"'"'" )"
  [ -n "$env_ctd" ] && export CARGO_TARGET_DIR="$env_ctd"
fi

# Keep legacy rustpower_2 runtime.rs synced so setup.py's runtime_fresh check never blocks resuming after a swarm pass.
if [ -f "$ROOT/mods/rustpower_2/native/gen_runtime.py" ]; then
  "$PYTHON" "$ROOT/mods/rustpower_2/native/gen_runtime.py" --check >/dev/null 2>&1 || \
    "$PYTHON" "$ROOT/mods/rustpower_2/native/gen_runtime.py" >/dev/null
fi

"$PYTHON" "$ROOT/scripts/setup.py" --check --skip-smoke --skip-mod-tests
doc_rc=$?
case "$doc_rc" in
  0) echo "[workit] Environment check passed." ;;
  2) echo "[workit] Environment ready (see any '!' note above)." ;;
  3)
    if [ "$DRY_RUN" = 1 ]; then
      echo "[workit] DRY RUN: setup.py --check --skip-smoke --skip-mod-tests returned 3 (would run setup.py automatically)."
    else
      echo "[workit] Running setup.py --skip-smoke --skip-mod-tests to finish machine setup..."
      "$PYTHON" "$ROOT/scripts/setup.py" --skip-smoke --skip-mod-tests || { echo "ERROR: setup.py failed." >&2; exit 1; }
    fi
    ;;
  *)
    echo "ERROR: Environment check failed (exit $doc_rc). Fix the '✗' items above before running make workit." >&2
    exit 1
    ;;
esac

if [ "$DRY_RUN" != 1 ]; then
  # Always ensure every pinned legacy modpack (tekkit, direwolf20, agrarian, voltz) is downloaded for contributors.
  "$PYTHON" "$ROOT/scripts/setup.py" --packs-only || echo "[workit] WARNING: some modpack downloads failed; continuing with available packs." >&2
fi

if [ "$DRY_RUN" = 1 ]; then
  echo ""
  echo "=== [workit] DRY RUN Pipeline (limit_wait=${LIMIT_WAIT_SECONDS}s) ==="
  echo "  1. Swarm port:      bash scripts/qa/run-swarm.sh --until-limit --limit-wait-seconds $LIMIT_WAIT_SECONDS --stop-on-mod-complete ${MOD_ARG:+--mod $MOD_ARG}"
  echo "  2. Name switch:     $PYTHON scripts/rename_mod.py <completed_mod>"
  echo "  3. Asset converter: bash scripts/qa/run-assets.sh --tool $ASSET_TOOL --limit-wait-seconds $LIMIT_WAIT_SECONDS --mod <renamed_mod> --stop-on-mod-complete"
  echo "  4. Screenshots:     $PYTHON scripts/registry_bundle.py --mod <renamed_mod> --ai none -> mods/<renamed_mod>/screenshots/"
  echo "  5. Human gate:      playtest <renamed_mod>, then run: $PYTHON scripts/rename_mod.py <renamed_mod> --approve"
  echo ""
  bash "$ROOT/scripts/qa/run-swarm.sh" --dry-run --limit-wait-seconds "$LIMIT_WAIT_SECONDS" ${MOD_ARG:+--mod "$MOD_ARG"}
  bash "$ROOT/scripts/qa/run-assets.sh" --tool "$ASSET_TOOL" --dry-run --limit-wait-seconds "$LIMIT_WAIT_SECONDS" ${MOD_ARG:+--mod "$MOD_ARG"}
  exit 0
fi

FINISHED_FLAG="$QA_DIR/.workit-finished-mod"

while true; do
  rm -f "$FINISHED_FLAG"
  echo "=== [workit] Stage 1: Porting mod via make swam-inf (auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit) ==="
  bash "$ROOT/scripts/qa/run-swarm.sh" --until-limit --limit-wait-seconds "$LIMIT_WAIT_SECONDS" --stop-on-mod-complete ${MOD_ARG:+--mod "$MOD_ARG"}
  rc=$?
  MOD_ARG=""
  if [ "$rc" -eq 130 ]; then
    echo "[workit] Interrupted by user."
    exit 130
  fi

  if [ ! -s "$FINISHED_FLAG" ]; then
    echo "[workit] Swarm loop stopped without a newly completed mod (exit=$rc). Exiting."
    exit "$rc"
  fi

  DONE_MOD="$(tr -d '\r\n' <"$FINISHED_FLAG")"
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  echo "=== [workit] Stage 2: Rust-themed rename for $DONE_MOD ==="
  "$PYTHON" "$ROOT/scripts/rename_mod.py" "$DONE_MOD"
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  NEW_MOD="$("$PYTHON" - "$ROOT" "$DONE_MOD" <<'PY'
import json, pathlib, sys
root, old = pathlib.Path(sys.argv[1]), sys.argv[2]
for p in sorted((root / "mods").glob("*/rekkit-release.json")):
    try:
        d = json.loads(p.read_text(encoding="utf-8"))
        if d.get("original_id") == old and d.get("mod_id"):
            print(d["mod_id"])
            raise SystemExit(0)
    except Exception:
        pass
print(old)
PY
)"

  echo "=== [workit] Stage 3: Replacing copied assets for $NEW_MOD (tool=$ASSET_TOOL, auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit) ==="
  bash "$ROOT/scripts/qa/run-assets.sh" --tool "$ASSET_TOOL" --limit-wait-seconds "$LIMIT_WAIT_SECONDS" --mod "$NEW_MOD" --stop-on-mod-complete
  arc=$?
  if [ "$arc" -eq 130 ]; then
    echo "[workit] Interrupted by user."
    exit 130
  fi
  if [ "$arc" -eq 42 ]; then
    echo "[workit] Hit usage/rate limit during asset replacement for $NEW_MOD. Stopping."
    exit 42
  fi

  echo "=== [workit] Stage 4: Capturing Horizon screenshots for $NEW_MOD ==="
  BIN_DIR=""
  if [ -f "$QA_DIR/bins_${NEW_MOD}.txt" ]; then
    cand="$(tr -d '\r\n' <"$QA_DIR/bins_${NEW_MOD}.txt")"
    [ -d "$cand" ] && BIN_DIR="$cand"
  fi
  if [ -z "$BIN_DIR" ] && [ -f "$ROOT/scripts/qa/native_build.sh" ]; then
    echo "[workit] Building Horizon native client for $NEW_MOD screenshots..."
    if bash "$ROOT/scripts/qa/native_build.sh" --mod "$NEW_MOD" >/dev/null 2>&1; then
      [ -f "$QA_DIR/bins_${NEW_MOD}.txt" ] && BIN_DIR="$(tr -d '\r\n' <"$QA_DIR/bins_${NEW_MOD}.txt")"
    fi
  fi
  if "$PYTHON" "$ROOT/scripts/registry_bundle.py" --mod "$NEW_MOD" --ai none ${BIN_DIR:+--bin-dir "$BIN_DIR"}; then
    mkdir -p "$ROOT/mods/$NEW_MOD/screenshots"
    copied_shots="$("$PYTHON" - "$ROOT/target/registry/$NEW_MOD/screenshots" "$ROOT/mods/$NEW_MOD/screenshots" <<'PY'
import pathlib, shutil, sys
src, dst = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
n = 0
if src.is_dir():
    for p in sorted(src.iterdir()):
        if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg") and p.stat().st_size <= 1024 * 1024:
            shutil.copy2(p, dst / p.name)
            n += 1
print(n)
PY
)"
    echo "[workit] Saved ${copied_shots:-0} verified screenshot(s) to mods/$NEW_MOD/screenshots/."
  else
    echo "[workit] WARNING: Automatic screenshot capture for $NEW_MOD did not finish (missing MC 26.4.1 resources or offscreen render failed). Add PNG/JPG <= 1 MiB to mods/$NEW_MOD/screenshots/ before approving."
  fi

  # Record the renamed mod ID as completed so the next pass advances directly to the next mod.
  touch "$QA_DIR/swarm-completed.txt"
  if ! grep -Fxq "$NEW_MOD" "$QA_DIR/swarm-completed.txt"; then
    printf '%s\n' "$NEW_MOD" >>"$QA_DIR/swarm-completed.txt"
  fi
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  echo "=== [workit] Finished $NEW_MOD (ported, renamed, assets + screenshots ready). ==="
  echo "[workit] Human approval required before Horizon PR: playtest $NEW_MOD, then run:"
  echo "         python scripts/rename_mod.py $NEW_MOD --approve"
  echo "[workit] Advancing to next mod..."
done
