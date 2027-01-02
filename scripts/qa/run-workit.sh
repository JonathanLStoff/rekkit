#!/usr/bin/env bash
# make workit: End-to-end contributor workflow for Rekkit:
#   0. Cross-platform preflight + auto-bootstrap (`scripts/preflight.py` + `scripts/setup.py`)
#      Checks Python 3.11+ & Minecraft 26.4.1 upfront; auto-installs Git, C linker, Rust, JDK 25,
#      Claude Code, Pillow, make, rsvg-convert, issuectl, submodule, modpacks, Horizon & resources.
#   1. Run `make swam-inf` (Opus 5.6 orchestrator + Haiku workers) until a mod completes
#   1b. Final tests (`scripts/final_tests.py`), before any rename or new art
#   2. Prompt for Rust-themed name switch (`scripts/rename_mod.py`)
#   3. Run asset replacement (`scripts/qa/run-assets.sh`, default Claude; ASSET_TOOL=agy for agy)
#   4. Capture verified screenshots into `mods/<new_mod>/screenshots/` (`scripts/registry_bundle.py`)
#   5. Repeat for the next mod until interrupted or usage limit is hit
set -uo pipefail

MODE="${WORKIT_MODE:-workit}"
MOD_ARG="${MOD:-}"
MODS_ARG="${MODS:-}"
ASSET_TOOL="${ASSET_TOOL:-claude}"
LIMIT_WAIT_SECONDS="${LIMIT_WAIT_SECONDS:-18000}"
DRY_RUN="${DRY_RUN:-0}"
ALLOW_NO_MC="${ALLOW_NO_MC:-0}"
ORCH_MODEL=""
WORKER_MODEL=""
LEAF_MODEL=""
EFFORT=""
WORKER_EFFORT=""
LEAF_EFFORT=""
MAX_WORKERS=""
MAX_LEAVES=""
CONCURRENT_MODS=""
IDLE_SECONDS=""
MAX_COMPACTIONS=""
MAX_TURNS=""
MAX_MINUTES=""
REMOTE_ARG=""
ASSETS_ORCH_MODEL=""
ASSETS_AGENT_MODEL=""
ASSETS_EFFORT=""
ASSETS_SUBAGENT_EFFORT=""
ASSETS_MAX_SUBAGENTS=""

while [ $# -gt 0 ]; do
  case "$1" in
    --mode) MODE="$2"; shift 2 ;;
    --mod) MOD_ARG="$2"; shift 2 ;;
    --mods) MODS_ARG="$2"; shift 2 ;;
    --asset-tool) ASSET_TOOL="$2"; shift 2 ;;
    --orch-model) ORCH_MODEL="$2"; shift 2 ;;
    --worker-model) WORKER_MODEL="$2"; shift 2 ;;
    --leaf-model) LEAF_MODEL="$2"; shift 2 ;;
    --effort) EFFORT="$2"; shift 2 ;;
    --worker-effort) WORKER_EFFORT="$2"; shift 2 ;;
    --leaf-effort) LEAF_EFFORT="$2"; shift 2 ;;
    --max-workers) MAX_WORKERS="$2"; shift 2 ;;
    --max-leaves) MAX_LEAVES="$2"; shift 2 ;;
    --concurrent-mods) CONCURRENT_MODS="$2"; shift 2 ;;
    --idle-seconds) IDLE_SECONDS="$2"; shift 2 ;;
    --max-compactions) MAX_COMPACTIONS="$2"; shift 2 ;;
    --max-turns) MAX_TURNS="$2"; shift 2 ;;
    --max-minutes) MAX_MINUTES="$2"; shift 2 ;;
    --remote-control) REMOTE_ARG="--remote-control"; shift ;;
    --no-remote-control) REMOTE_ARG="--no-remote-control"; shift ;;
    --assets-orch-model) ASSETS_ORCH_MODEL="$2"; shift 2 ;;
    --assets-agent-model) ASSETS_AGENT_MODEL="$2"; shift 2 ;;
    --assets-effort) ASSETS_EFFORT="$2"; shift 2 ;;
    --assets-subagent-effort) ASSETS_SUBAGENT_EFFORT="$2"; shift 2 ;;
    --assets-max-subagents) ASSETS_MAX_SUBAGENTS="$2"; shift 2 ;;
    --limit-wait-seconds) LIMIT_WAIT_SECONDS="$2"; shift 2 ;;
    --no-limit-wait) LIMIT_WAIT_SECONDS=0; shift ;;
    --allow-no-minecraft) ALLOW_NO_MC=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

TAG="$MODE"
if [ "$MODE" = "workmax" ]; then
  ORCH_MODEL="${ORCH_MODEL:-claude-fable-5-2}"
  WORKER_MODEL="${WORKER_MODEL:-opus}"
  LEAF_MODEL="${LEAF_MODEL:-sonnet}"
  EFFORT="${EFFORT:-high}"
  WORKER_EFFORT="${WORKER_EFFORT:-medium}"
  LEAF_EFFORT="${LEAF_EFFORT:-low}"
  MAX_WORKERS="${MAX_WORKERS:-5}"
  MAX_LEAVES="${MAX_LEAVES:-3}"
  CONCURRENT_MODS="${CONCURRENT_MODS:-5}"
  IDLE_SECONDS="${IDLE_SECONDS:-300}"
  MAX_COMPACTIONS="${MAX_COMPACTIONS:-2}"
  MAX_TURNS="${MAX_TURNS:-120}"
  MAX_MINUTES="${MAX_MINUTES:-120}"
  ASSETS_ORCH_MODEL="${ASSETS_ORCH_MODEL:-claude-opus-5-6}"
  ASSETS_AGENT_MODEL="${ASSETS_AGENT_MODEL:-sonnet}"
  ASSETS_EFFORT="${ASSETS_EFFORT:-high}"
  ASSETS_SUBAGENT_EFFORT="${ASSETS_SUBAGENT_EFFORT:-high}"
  ASSETS_MAX_SUBAGENTS="${ASSETS_MAX_SUBAGENTS:-3}"
else
  ORCH_MODEL="${ORCH_MODEL:-claude-opus-5-6}"
  WORKER_MODEL="${WORKER_MODEL:-haiku}"
  EFFORT="${EFFORT:-medium}"
  WORKER_EFFORT="${WORKER_EFFORT:-low}"
  MAX_WORKERS="${MAX_WORKERS:-4}"
  CONCURRENT_MODS="${CONCURRENT_MODS:-1}"
  IDLE_SECONDS="${IDLE_SECONDS:-300}"
  MAX_COMPACTIONS="${MAX_COMPACTIONS:-2}"
  MAX_TURNS="${MAX_TURNS:-120}"
  MAX_MINUTES="${MAX_MINUTES:-120}"
fi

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

if [ "${REKKIT_SKIP_SETUP:-0}" != "1" ]; then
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
    "$PYTHON" "$ROOT/scripts/qa/sounds.py" --setup || echo "[workit] WARNING: atome did not build; original sounds stay unedited." >&2
  fi
else
  echo "[workit] Secondary worktree lane (REKKIT_SKIP_SETUP=1): skipping duplicate setup.py check."
fi

build_swarm_args() {
  SWARM_ARGS=(--until-limit --limit-wait-seconds "$LIMIT_WAIT_SECONDS" --asset-tool "$ASSET_TOOL")
  if [ "$MODE" = "workmax" ]; then
    SWARM_ARGS+=(
      --topology workmax
      --inline-finish
      --orch-model "$ORCH_MODEL"
      --worker-model "$WORKER_MODEL"
      --leaf-model "$LEAF_MODEL"
      --effort "$EFFORT"
      --worker-effort "$WORKER_EFFORT"
      --leaf-effort "$LEAF_EFFORT"
      --max-workers "$MAX_WORKERS"
      --max-leaves "$MAX_LEAVES"
      --concurrent-mods "$CONCURRENT_MODS"
      --idle-seconds "$IDLE_SECONDS"
      --max-compactions "$MAX_COMPACTIONS"
      --max-turns "$MAX_TURNS"
      --max-minutes "$MAX_MINUTES"
    )
  else
    SWARM_ARGS+=(
      --topology workit
      --no-agent-teams
      --orch-model "$ORCH_MODEL"
      --worker-model "$WORKER_MODEL"
      --effort "$EFFORT"
      --worker-effort "$WORKER_EFFORT"
      --max-workers "$MAX_WORKERS"
      --concurrent-mods "$CONCURRENT_MODS"
      --idle-seconds "$IDLE_SECONDS"
      --max-compactions "$MAX_COMPACTIONS"
      --max-turns "$MAX_TURNS"
      --max-minutes "$MAX_MINUTES"
      --stop-on-mod-complete
    )
  fi
  [ -n "$REMOTE_ARG" ] && SWARM_ARGS+=("$REMOTE_ARG")
  [ -n "$MOD_ARG" ] && SWARM_ARGS+=(--mod "$MOD_ARG")
  [ -n "$MODS_ARG" ] && SWARM_ARGS+=(--mods "$MODS_ARG")
}

build_assets_args() {
  local target_mod="$1"
  ASSETS_ARGS=(--tool "$ASSET_TOOL" --limit-wait-seconds "$LIMIT_WAIT_SECONDS")
  if [ "$MODE" = "workmax" ]; then
    ASSETS_ARGS+=(
      --orch-model "$ASSETS_ORCH_MODEL"
      --agent-model "$ASSETS_AGENT_MODEL"
      --effort "$ASSETS_EFFORT"
      --subagent-effort "$ASSETS_SUBAGENT_EFFORT"
      --max-subagents "$ASSETS_MAX_SUBAGENTS"
    )
  fi
  [ -n "$REMOTE_ARG" ] && ASSETS_ARGS+=("$REMOTE_ARG")
  [ -n "$target_mod" ] && ASSETS_ARGS+=(--mod "$target_mod")
}

finalize_mod() {
  local done_mod="$1"
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  echo "=== [$TAG] Final tests for $done_mod ==="
  if ! "$PYTHON" "$ROOT/scripts/final_tests.py" "$done_mod" --before-rename; then
    echo "[$TAG] $done_mod has final tests left: not renamed, no new art, and back in the queue." >&2
    if [ -f "$QA_DIR/swarm-completed.txt" ]; then
      { grep -vFx "$done_mod" "$QA_DIR/swarm-completed.txt" || true; } >"$QA_DIR/swarm-completed.tmp"
      mv "$QA_DIR/swarm-completed.tmp" "$QA_DIR/swarm-completed.txt"
    fi
    return 1
  fi
  echo "=== [$TAG] Stage 2: Rust-themed rename for $done_mod ==="
  "$PYTHON" "$ROOT/scripts/rename_mod.py" "$done_mod"
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  local new_mod
  new_mod="$("$PYTHON" - "$ROOT" "$done_mod" <<'PY'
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

  echo "=== [$TAG] Stage 3: Queue custom texturing (permission mods only; runs in the background) & spec cleanup for $new_mod ==="
  "$PYTHON" "$ROOT/scripts/qa/clean_spec.py" --mod "$new_mod" || true
  if ! bash "$ROOT/scripts/qa/native_build.sh" "$new_mod"; then
    echo "[$TAG] WARNING: $new_mod does not compile: not marked complete, and it stays claimed so make playtest skips it." >&2
    "$PYTHON" "$ROOT/scripts/mod_claim.py" claim "$done_mod" || true
    return 1
  fi
  "$PYTHON" "$ROOT/scripts/qa/item_assets.py" --mark "$new_mod" || true
  echo "[$TAG] $new_mod is ported; make playtest picks it up once its textures are ready."
  echo "[$TAG] After playtesting, greenlight it with: make greenlight MOD=$new_mod"
  echo "[$TAG]   - Open-source mods keep upstream textures & skip permission emails."
  echo "[$TAG]   - Permission-required mods already got custom rd-flow-64 textures; greenlight takes new screenshots -> clean standalone repo -> permission email."

  "$PYTHON" "$ROOT/scripts/mod_claim.py" release "$done_mod" 2>/dev/null || true
  [ "$new_mod" != "$done_mod" ] && "$PYTHON" "$ROOT/scripts/mod_claim.py" release "$new_mod" 2>/dev/null || true

  touch "$QA_DIR/swarm-completed.txt"
  for done_id in "$new_mod" "$done_mod"; do
    if [ -n "$done_id" ] && ! grep -Fxq "$done_id" "$QA_DIR/swarm-completed.txt"; then
      printf '%s\n' "$done_id" >>"$QA_DIR/swarm-completed.txt"
    fi
  done
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  "$PYTHON" "$ROOT/scripts/qa/stage_mod.py" "$new_mod" "$done_mod" || true
  echo "=== [$TAG] Finished $new_mod (ported, renamed, assets + screenshots ready; files staged for next commit). ==="
  echo "[$TAG] Human approval required before Horizon PR: playtest $new_mod, then run:"
  echo "         python scripts/rename_mod.py $new_mod --approve"
}

if [ "$DRY_RUN" = 1 ]; then
  build_swarm_args
  build_assets_args "$MOD_ARG"
  echo ""
  echo "=== [$TAG] DRY RUN Pipeline (mode=$MODE, limit_wait=${LIMIT_WAIT_SECONDS}s) ==="
  if [ "$MODE" = "workmax" ]; then
    echo "  1. Swarm-max port:  $ORCH_MODEL ($EFFORT) -> ${MAX_WORKERS}x $WORKER_MODEL ($WORKER_EFFORT) -> up to ${MAX_LEAVES}x $LEAF_MODEL ($LEAF_EFFORT) each, ${CONCURRENT_MODS} concurrent mods"
    echo "  2-4. Inline finish: Fable runs rename -> assets -> screenshots in the active pool without stalling the other mods"
    echo "  Drain fallback:     between passes, pending Stage 1 mods drain via run-assets.sh ($ASSETS_ORCH_MODEL $ASSETS_EFFORT + ${ASSETS_MAX_SUBAGENTS}x $ASSETS_AGENT_MODEL $ASSETS_SUBAGENT_EFFORT)"
  else
    echo "  1. Swarm port:      bash scripts/qa/run-swarm.sh ${SWARM_ARGS[*]}"
    echo "  1b. Final tests:    $PYTHON scripts/final_tests.py <completed_mod>"
    echo "  2. Name switch:     $PYTHON scripts/rename_mod.py <completed_mod>"
    echo "  3. Asset converter: bash scripts/qa/run-assets.sh ${ASSETS_ARGS[*]} --stop-on-mod-complete"
    echo "  4. Screenshots:     $PYTHON scripts/registry_bundle.py --mod <renamed_mod> --ai none -> mods/<renamed_mod>/screenshots/"
  fi
  echo "  5. Human gate:      playtest <renamed_mod>, then run: $PYTHON scripts/rename_mod.py <renamed_mod> --approve"
  echo ""
  bash "$ROOT/scripts/qa/run-swarm.sh" "${SWARM_ARGS[@]}" --dry-run
  bash "$ROOT/scripts/qa/run-assets.sh" "${ASSETS_ARGS[@]}" --dry-run
  exit 0
fi

FINISHED_FLAG="$QA_DIR/.workit-finished-mod"
PENDING_FINISH_FILE="$QA_DIR/workmax-pending-finish.txt"

# Item textures are drawn beside the agents; pending mods (also ones queued on another machine) are picked up here.
rm -f "$QA_DIR/item-assets.stop"
"$PYTHON" "$ROOT/scripts/qa/item_assets.py" --watch &
ASSET_PID=$!
finish_assets() {
  local rc=$?
  if [ "$rc" -eq 130 ]; then
    kill "$ASSET_PID" 2>/dev/null
  else
    touch "$QA_DIR/item-assets.stop"
    echo "[$TAG] Waiting for item textures to finish..."
    wait "$ASSET_PID"
  fi
}
trap finish_assets EXIT
trap 'exit 130' INT TERM

while true; do
  rm -f "$FINISHED_FLAG"
  build_swarm_args
  if [ "$MODE" = "workmax" ]; then
    echo "=== [workmax] Stage 1+Inline: 3-mod concurrent Fable 5.2 -> 3x Opus high -> 2x Sonnet high (auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit) ==="
  else
    echo "=== [workit] Stage 1: Porting mod via make swam-inf (auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit) ==="
  fi
  bash "$ROOT/scripts/qa/run-swarm.sh" "${SWARM_ARGS[@]}"
  rc=$?
  MOD_ARG=""
  MODS_ARG=""
  if [ "$rc" -eq 130 ]; then
    echo "[$TAG] Interrupted by user."
    exit 130
  fi

  if [ "$MODE" = "workmax" ]; then
    if [ -s "$PENDING_FINISH_FILE" ]; then
      echo "=== [workmax] Draining pending Stage 2-4 mod(s) before next pass ==="
      pending_mods=()
      while IFS= read -r pm; do
        pm="$(printf '%s' "$pm" | tr -d '\r' | awk '{print $1}')"
        [ -n "$pm" ] && pending_mods+=("$pm")
      done <"$PENDING_FINISH_FILE"
      : >"$PENDING_FINISH_FILE"
      for pm in "${pending_mods[@]}"; do
        finalize_mod "$pm"
      done
      echo "[workmax] Drain complete; resuming 3-mod concurrent swarm..."
      continue
    fi
    echo "[workmax] Swarm-max loop ended (exit=$rc). Exiting."
    exit "$rc"
  fi

  if [ ! -s "$FINISHED_FLAG" ]; then
    echo "[workit] Swarm loop stopped without a newly completed mod (exit=$rc). Exiting."
    exit "$rc"
  fi

  DONE_MOD="$(tr -d '\r\n' <"$FINISHED_FLAG")"
  finalize_mod "$DONE_MOD"
  echo "[workit] Advancing to next mod..."
done
