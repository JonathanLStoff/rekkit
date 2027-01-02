#!/usr/bin/env bash
set -uo pipefail

TOOL="${ASSET_TOOL:-claude}"
ORCH_MODEL="${SWARM_ORCH_MODEL:-claude-opus-5-6}"
AGENT_MODEL="${SWARM_AGENT_MODEL:-haiku}"
EFFORT="${SWARM_EFFORT:-medium}"
SUBAGENT_EFFORT="${SWARM_SUBAGENT_EFFORT:-}"
MAX_SUBAGENTS="${SWARM_MAX_SUBAGENTS:-4}"
MAX_COMPACTIONS="${SWARM_MAX_COMPACTIONS:-2}"
MAX_TURNS="${SWARM_MAX_TURNS:-120}"
IDLE_SECONDS="${IDLE_SEC:-180}"
LIMIT_WAIT_SECONDS="${ASSETS_LIMIT_WAIT_SECONDS:-${LIMIT_WAIT_SECONDS:-18000}}"
REMOTE_CONTROL="auto"
UNTIL_LIMIT=1
MAX_PASSES="${ASSETS_PASSES:-0}"
MAX_CONSECUTIVE_ERRORS=6
PINNED_MOD="${MOD:-}"
PROMPT_FILE=""
STOP_ON_MOD_COMPLETE=0
DRY_RUN="${DRY_RUN:-0}"

while [ $# -gt 0 ]; do
  case "$1" in
    --tool) TOOL="$2"; shift 2 ;;
    --model|--orch-model) ORCH_MODEL="$2"; shift 2 ;;
    --agent-model) AGENT_MODEL="$2"; shift 2 ;;
    --effort) EFFORT="$2"; shift 2 ;;
    --subagent-effort) SUBAGENT_EFFORT="$2"; shift 2 ;;
    --max-subagents) MAX_SUBAGENTS="$2"; shift 2 ;;
    --max-compactions) MAX_COMPACTIONS="$2"; shift 2 ;;
    --max-turns) MAX_TURNS="$2"; shift 2 ;;
    --idle-seconds) IDLE_SECONDS="$2"; shift 2 ;;
    --limit-wait-seconds) LIMIT_WAIT_SECONDS="$2"; shift 2 ;;
    --no-limit-wait) LIMIT_WAIT_SECONDS=0; shift ;;
    --remote-control) REMOTE_CONTROL=1; shift ;;
    --no-remote-control) REMOTE_CONTROL=0; shift ;;
    --until-limit) UNTIL_LIMIT=1; shift ;;
    --max-passes) MAX_PASSES="$2"; shift 2 ;;
    --mod) PINNED_MOD="$2"; shift 2 ;;
    --prompt-file) PROMPT_FILE="$2"; shift 2 ;;
    --stop-on-mod-complete) STOP_ON_MOD_COMPLETE=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

# Only Opus sessions on Claude enable remote control by default.
if [ "$REMOTE_CONTROL" = "auto" ]; then
  if [ "$TOOL" = "claude" ]; then
    case "$ORCH_MODEL" in
      *[Oo][Pp][Uu][Ss]*|*[Ff][Aa][Bb][Ll][Ee]*) REMOTE_CONTROL=1 ;;
      *) REMOTE_CONTROL=0 ;;
    esac
  else
    REMOTE_CONTROL=0
  fi
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

PYTHON="$("$ROOT/scripts/fleet/python.sh" 2>/dev/null || command -v python3 || command -v python)"
[ -n "$PYTHON" ] || { echo "Python 3 not found on PATH." >&2; exit 1; }

if [ -z "${CARGO_TARGET_DIR:-}" ] && [ -f "$ROOT/.env" ]; then
  env_ctd="$(grep -E '^[[:space:]]*CARGO_TARGET_DIR=' "$ROOT/.env" | tail -n 1 | cut -d= -f2- | tr -d '\r"'"'" )"
  [ -n "$env_ctd" ] && export CARGO_TARGET_DIR="$env_ctd"
fi

if [ "$TOOL" = "claude" ]; then
  export REKKIT_FLAT=0
  export REKKIT_MAX_SUBAGENTS="$MAX_SUBAGENTS"
  export CLAUDE_CODE_SUBAGENT_MODEL="$AGENT_MODEL"
  export CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1
  export CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1
  if [ -n "$SUBAGENT_EFFORT" ]; then
    export CLAUDE_CODE_SUBAGENT_EFFORT="$SUBAGENT_EFFORT"
  fi
fi

[ -n "$PROMPT_FILE" ] || PROMPT_FILE="$ROOT/scripts/qa/assets-prompt.txt"
[ -f "$PROMPT_FILE" ] || { echo "Prompt file not found: $PROMPT_FILE" >&2; exit 1; }

QA_DIR="$ROOT/tmp/qa"
mkdir -p "$QA_DIR"

STAMP="$(date +%Y%m%d-%H%M%S)"
LOG_FILE="$QA_DIR/assets-${TOOL}-$STAMP.log"
JOURNAL_FILE="$QA_DIR/assets-journal.md"
CURRENT_PROMPT_FILE="$QA_DIR/assets-current-prompt.txt"

[ -f "$JOURNAL_FILE" ] || printf '# Rekkit Asset Replacement Journal\n\n' >"$JOURNAL_FILE"

INTERRUPTED=0
trap 'INTERRUPTED=1; exit 130' INT TERM

log() {
  local line="[$(date +%H:%M:%S)] $*"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
}

wait_for_usage_reset() {
  local total="$1"
  local resume_at
  resume_at="$("$PYTHON" -c "import datetime,sys; print((datetime.datetime.now()+datetime.timedelta(seconds=int(sys.argv[1]))).strftime('%Y-%m-%d %H:%M'))" "$total")"
  local hrs=$((total / 3600))
  local mins=$(((total % 3600) / 60))
  log "Hit $TOOL usage/rate limit. Auto-waiting ${hrs}h ${mins}m (${total}s) until ~${resume_at} before resuming (Ctrl+C to stop)..."
  local waited=0
  while [ "$INTERRUPTED" = 0 ] && [ "$waited" -lt "$total" ]; do
    local chunk=60
    local rem=$((total - waited))
    [ "$rem" -lt "$chunk" ] && chunk="$rem"
    sleep "$chunk"
    waited=$((waited + chunk))
    if [ "$INTERRUPTED" = 0 ] && [ "$waited" -lt "$total" ] && [ $((waited % 1800)) -eq 0 ]; then
      local r=$((total - waited))
      log "Still waiting for $TOOL usage reset (~$((r / 3600))h $(((r % 3600) / 60))m remaining, resumes ~${resume_at})..."
    fi
  done
  [ "$INTERRUPTED" = 1 ] && exit 130
  log "Wait finished (${hrs}h ${mins}m). Resuming asset replacement loop now."
}

resolve_asset_queue() {
  "$PYTHON" - "$ROOT" "$PINNED_MOD" <<'PY'
import pathlib, sys
root = pathlib.Path(sys.argv[1])
pinned = sys.argv[2].strip()
sys.path.insert(0, str(root / "scripts"))
import release_plan as rp

mods_root = root / "mods"
candidates = sorted(p.name for p in mods_root.iterdir() if p.is_dir() and p.name != "example_mod")
if pinned and pinned in candidates:
    candidates = [pinned] + [c for c in candidates if c != pinned]

queue = []
for m in candidates:
    orig = rp.original_assets(mods_root / m)
    if orig:
        queue.append(f"{m}:{len(orig)}")
print(" ".join(queue))
PY
}

LIMIT_RE='usage limit|rate limit|out of usage|credit balance|quota exceeded|hit your limit|resets at|too many requests|rate_limit_error'
BASE_PROMPT="$(cat "$PROMPT_FILE")"

INITIAL_QUEUE="$(resolve_asset_queue)"
if [ "$DRY_RUN" = 1 ]; then
  echo "DRY RUN: scripts/qa/run-assets.sh"
  echo "  tool=$TOOL"
  if [ "$TOOL" = "claude" ]; then
    echo "  orch_model=$ORCH_MODEL | agent_model=$AGENT_MODEL | effort=$EFFORT | subagent_effort=${SUBAGENT_EFFORT:-<inherit>} | max_subagents=$MAX_SUBAGENTS | remote=$REMOTE_CONTROL"
  fi
  echo "  cargo_target_dir=${CARGO_TARGET_DIR:-<default>}"
  echo "  stop_on_mod_complete=$STOP_ON_MOD_COMPLETE"
  echo "  stops=until interrupted (auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit)"
  echo "  mods_with_originals=${INITIAL_QUEUE:-<none>}"
  exit 0
fi

log "Starting Rekkit asset-replacement loop (tool=$TOOL, queue=[$INITIAL_QUEUE], log=$LOG_FILE)"

run=1
completed=0
consecutive_errors=0
hit_limit=0

while [ "$INTERRUPTED" = 0 ]; do
  if [ "$MAX_PASSES" -gt 0 ] && [ "$run" -gt "$MAX_PASSES" ]; then
    log "Reached MaxPasses ($MAX_PASSES). Stopping loop."
    break
  fi

  ASSET_QUEUE="$(resolve_asset_queue)"
  if [ -z "$ASSET_QUEUE" ]; then
    log "All mods have 0 original copied assets! Stopping loop."
    break
  fi

  FIRST="${ASSET_QUEUE%% *}"
  ACTIVE_MOD="${FIRST%%:*}"
  ORIG_COUNT="${FIRST#*:}"

  if [ "$STOP_ON_MOD_COMPLETE" = 1 ] && [ -n "$PINNED_MOD" ] && [ "$ACTIVE_MOD" != "$PINNED_MOD" ]; then
    log "Mod $PINNED_MOD now has 0 original copied assets! Returning to caller."
    break
  fi

  pass_start="$(date +%s)"
  log "=== Starting $TOOL asset pass #$run (mod=$ACTIVE_MOD, remaining_originals=$ORIG_COUNT, queue=[$ASSET_QUEUE]) ==="

  {
    printf 'PASS #%s | TOOL: %s | ACTIVE MOD: %s (%s original assets remaining) | MOD QUEUE: %s\n' "$run" "$TOOL" "$ACTIVE_MOD" "$ORIG_COUNT" "$ASSET_QUEUE"
    printf 'CURRENT TIME: %s | TARGET STOP: until interrupted or usage limit\n\n' "$(date '+%Y-%m-%d %H:%M')"
    printf '%s\n' "$BASE_PROMPT"
  } >"$CURRENT_PROMPT_FILE"

  pass_out_file="$QA_DIR/assets-pass-$run.out"
  : >"$pass_out_file"
  exit_code=0

  if [ "$TOOL" = "agy" ]; then
    agy_args=(-p "$(cat "$CURRENT_PROMPT_FILE")")
    [ -n "${AGY_MODEL:-}" ] && agy_args=(--model "$AGY_MODEL" "${agy_args[@]}")
    "$PYTHON" "$ROOT/scripts/fleet/agy.py" "${agy_args[@]}" 2>&1 | tee "$pass_out_file" | tee -a "$LOG_FILE"
    exit_code="${PIPESTATUS[0]}"
    if grep -Eiq "$LIMIT_RE" "$pass_out_file"; then
      hit_limit=1
    fi
  else
    run_headless=0
    if [ "$REMOTE_CONTROL" = 1 ]; then
      launch_prompt="Read tmp/qa/assets-current-prompt.txt and execute all instructions autonomously. Start immediately."
      claude_args=(--strict-mcp-config --remote-control --dangerously-skip-permissions)
      [ -n "$ORCH_MODEL" ] && claude_args=(--model "$ORCH_MODEL" "${claude_args[@]}")
      [ -n "$EFFORT" ] && claude_args=(--effort "$EFFORT" "${claude_args[@]}")
      claude_args+=(-- "$launch_prompt")
      sup_args=(--idle-seconds "$IDLE_SECONDS" --until-limit --pass-start "$pass_start" --max-compactions "$MAX_COMPACTIONS" --max-turns "$MAX_TURNS")
      "$PYTHON" "$ROOT/scripts/qa/claude_supervised.py" "${sup_args[@]}" -- "${claude_args[@]}"
      sup_rc=$?
      case "$sup_rc" in
        42) log "Detected Claude usage/rate limit."; hit_limit=1; exit_code=0 ;;
        43|46|47) log "Rotating asset pass #$run (code=$sup_rc)."; exit_code=0 ;;
        45) log "No interactive console TTY; falling back to headless -p mode."; run_headless=1 ;;
        130) exit 130 ;;
        *) exit_code="$sup_rc" ;;
      esac
    else
      run_headless=1
    fi

    if [ "$run_headless" = 1 ]; then
      claude_args=(--strict-mcp-config --dangerously-skip-permissions -p "$(cat "$CURRENT_PROMPT_FILE")")
      [ -n "$ORCH_MODEL" ] && claude_args=(--model "$ORCH_MODEL" "${claude_args[@]}")
      [ -n "$EFFORT" ] && claude_args=(--effort "$EFFORT" "${claude_args[@]}")
      claude "${claude_args[@]}" 2>&1 | tee "$pass_out_file" | tee -a "$LOG_FILE"
      exit_code="${PIPESTATUS[0]}"
      if grep -Eiq "$LIMIT_RE" "$pass_out_file"; then
        hit_limit=1
      fi
    fi
  fi

  elapsed=$(( $(date +%s) - pass_start ))
  completed=$((completed + 1))
  "$PYTHON" "$ROOT/scripts/update_asset_ledger.py" || true
  log "=== Finished $TOOL asset pass #$run (mod=$ACTIVE_MOD) in ${elapsed}s (exit=$exit_code) ==="

  if [ "$hit_limit" = 1 ]; then
    if [ "$LIMIT_WAIT_SECONDS" -gt 0 ]; then
      actual_wait="$LIMIT_WAIT_SECONDS"
      if [ -s "$QA_DIR/.limit-wait-seconds" ]; then
        parsed_wait="$(tr -dc '0-9' <"$QA_DIR/.limit-wait-seconds")"
        rm -f "$QA_DIR/.limit-wait-seconds"
        if [ -n "$parsed_wait" ] && [ "$parsed_wait" -ge 60 ] && [ "$parsed_wait" -le "$LIMIT_WAIT_SECONDS" ]; then
          actual_wait="$parsed_wait"
        fi
      fi
      wait_for_usage_reset "$actual_wait"
      hit_limit=0
      consecutive_errors=0
      run=$((run + 1))
      continue
    fi
    log "Hit usage/rate limit (limit_wait=0). Stopping loop."
    exit 42
  fi

  if [ "$exit_code" -ne 0 ]; then
    consecutive_errors=$((consecutive_errors + 1))
    log "Pass #$run failed ($consecutive_errors / $MAX_CONSECUTIVE_ERRORS)."
    if [ "$consecutive_errors" -ge "$MAX_CONSECUTIVE_ERRORS" ]; then
      log "Too many consecutive failures ($consecutive_errors). Stopping loop."
      break
    fi
    sleep $((15 * consecutive_errors))
  else
    consecutive_errors=0
    sleep 10
  fi

  run=$((run + 1))
done

log "Asset replacement loop finished after $completed pass(es). Journal: $JOURNAL_FILE"
