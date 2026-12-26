#!/usr/bin/env bash
# make workit: End-to-end contributor workflow for Rekkit:
#   0. Check build environment (`scripts/setup.py --check`, cargo, claude/agy, python, CARGO_TARGET_DIR)
#   1. Run `make swam-inf` (Opus 5.6 orchestrator + Haiku workers) until a mod completes
#   2. Prompt for Rust-themed name switch (`scripts/rename_mod.py`)
#   3. Run asset replacement (`scripts/qa/run-assets.sh`, default Claude; ASSET_TOOL=agy for agy)
#   4. Repeat for the next mod until interrupted or usage limit is hit
set -uo pipefail

MOD_ARG="${MOD:-}"
ASSET_TOOL="${ASSET_TOOL:-claude}"
LIMIT_WAIT_SECONDS="${LIMIT_WAIT_SECONDS:-18000}"
DRY_RUN="${DRY_RUN:-0}"

while [ $# -gt 0 ]; do
  case "$1" in
    --mod) MOD_ARG="$2"; shift 2 ;;
    --asset-tool) ASSET_TOOL="$2"; shift 2 ;;
    --limit-wait-seconds) LIMIT_WAIT_SECONDS="$2"; shift 2 ;;
    --no-limit-wait) LIMIT_WAIT_SECONDS=0; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

PYTHON="$("$ROOT/scripts/fleet/python.sh" 2>/dev/null || command -v python3 || command -v python)"
[ -n "$PYTHON" ] || { echo "ERROR: Python 3.11+ not found on PATH." >&2; exit 1; }

if [ -z "${CARGO_TARGET_DIR:-}" ] && [ -f "$ROOT/.env" ]; then
  env_ctd="$(grep -E '^[[:space:]]*CARGO_TARGET_DIR=' "$ROOT/.env" | tail -n 1 | cut -d= -f2- | tr -d '\r"'"'" )"
  [ -n "$env_ctd" ] && export CARGO_TARGET_DIR="$env_ctd"
fi

echo "=== [workit] Step 0: Checking build environment ==="
command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found on PATH. Install Rust (rustup) first." >&2; exit 1; }
command -v claude >/dev/null 2>&1 || { echo "ERROR: claude CLI not found on PATH." >&2; exit 1; }
if [ "$ASSET_TOOL" = "agy" ]; then
  command -v agy >/dev/null 2>&1 || { echo "ERROR: agy CLI not found on PATH (needed for ASSET_TOOL=agy)." >&2; exit 1; }
fi

# Keep legacy rustpower_2 runtime.rs synced so setup.py's runtime_fresh check never blocks resuming after a swarm pass.
if [ -f "$ROOT/mods/rustpower_2/native/gen_runtime.py" ]; then
  "$PYTHON" "$ROOT/mods/rustpower_2/native/gen_runtime.py" --check >/dev/null 2>&1 || \
    "$PYTHON" "$ROOT/mods/rustpower_2/native/gen_runtime.py" >/dev/null
fi

"$PYTHON" "$ROOT/scripts/setup.py" --check --skip-smoke
doc_rc=$?
case "$doc_rc" in
  0) echo "[workit] Environment check passed." ;;
  2) echo "[workit] Environment ready for coding/building (note the '!' manual step above for live game tests)." ;;
  3)
    if [ "$DRY_RUN" = 1 ]; then
      echo "[workit] DRY RUN: setup.py --check --skip-smoke returned 3 (would run setup.py --skip-smoke automatically)."
    else
      echo "[workit] Running setup.py --skip-smoke to finish machine setup..."
      "$PYTHON" "$ROOT/scripts/setup.py" --skip-smoke || { echo "ERROR: setup.py failed." >&2; exit 1; }
    fi
    ;;
  *)
    echo "ERROR: Environment check failed (exit $doc_rc). Fix the '✗' items above before running make workit." >&2
    exit 1
    ;;
esac

if [ "$DRY_RUN" = 1 ]; then
  echo ""
  echo "=== [workit] DRY RUN Pipeline (limit_wait=${LIMIT_WAIT_SECONDS}s) ==="
  echo "  1. Swarm port:      bash scripts/qa/run-swarm.sh --until-limit --limit-wait-seconds $LIMIT_WAIT_SECONDS --stop-on-mod-complete ${MOD_ARG:+--mod $MOD_ARG}"
  echo "  2. Name switch:     $PYTHON scripts/rename_mod.py <completed_mod>"
  echo "  3. Asset converter: bash scripts/qa/run-assets.sh --tool $ASSET_TOOL --limit-wait-seconds $LIMIT_WAIT_SECONDS --mod <renamed_mod> --stop-on-mod-complete"
  echo ""
  bash "$ROOT/scripts/qa/run-swarm.sh" --dry-run --limit-wait-seconds "$LIMIT_WAIT_SECONDS" ${MOD_ARG:+--mod "$MOD_ARG"}
  bash "$ROOT/scripts/qa/run-assets.sh" --tool "$ASSET_TOOL" --dry-run --limit-wait-seconds "$LIMIT_WAIT_SECONDS" ${MOD_ARG:+--mod "$MOD_ARG"}
  exit 0
fi

QA_DIR="$ROOT/tmp/qa"
mkdir -p "$QA_DIR"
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

  # Record the renamed mod ID as completed so the next pass advances directly to the next mod.
  touch "$QA_DIR/swarm-completed.txt"
  if ! grep -Fxq "$NEW_MOD" "$QA_DIR/swarm-completed.txt"; then
    printf '%s\n' "$NEW_MOD" >>"$QA_DIR/swarm-completed.txt"
  fi
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  echo "=== [workit] Finished $NEW_MOD (ported, renamed, assets converted). Advancing to next mod... ==="
done
