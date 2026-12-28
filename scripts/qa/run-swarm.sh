#!/usr/bin/env bash
set -uo pipefail

STOP_HOUR=3
STOP_MINUTE=55
UNTIL_LIMIT=1
ORCH_MODEL="${SWARM_ORCH_MODEL:-claude-opus-5-6}"
AGENT_MODEL="${SWARM_AGENT_MODEL:-haiku}"
AGENT_TEAMS="${SWARM_TEAMS:-1}"
EFFORT="${SWARM_EFFORT:-medium}"
MAX_SUBAGENTS="${SWARM_MAX_SUBAGENTS:-4}"
MAX_COMPACTIONS="${SWARM_MAX_COMPACTIONS:-2}"
MAX_TURNS="${SWARM_MAX_TURNS:-120}"
MAX_PASSES=0
MAX_CONSECUTIVE_ERRORS=6
IDLE_SECONDS=180
LIMIT_WAIT_SECONDS="${SWARM_LIMIT_WAIT_SECONDS:-${LIMIT_WAIT_SECONDS:-18000}}"
REMOTE_CONTROL="auto"
PINNED_MOD="${MOD:-}"
PROMPT_FILE=""
STOP_ON_MOD_COMPLETE=0

while [ $# -gt 0 ]; do
  case "$1" in
    --stop-hour) STOP_HOUR="$2"; UNTIL_LIMIT=0; shift 2 ;;
    --stop-minute) STOP_MINUTE="$2"; UNTIL_LIMIT=0; shift 2 ;;
    --until-limit) UNTIL_LIMIT=1; shift ;;
    --model|--orch-model) ORCH_MODEL="$2"; shift 2 ;;
    --agent-model|--subagent-model) AGENT_MODEL="$2"; shift 2 ;;
    --effort) EFFORT="$2"; shift 2 ;;
    --max-subagents) MAX_SUBAGENTS="$2"; shift 2 ;;
    --max-compactions) MAX_COMPACTIONS="$2"; shift 2 ;;
    --max-turns) MAX_TURNS="$2"; shift 2 ;;
    --agent-teams) AGENT_TEAMS=1; shift ;;
    --no-agent-teams) AGENT_TEAMS=0; shift ;;
    --max-passes) MAX_PASSES="$2"; shift 2 ;;
    --idle-seconds) IDLE_SECONDS="$2"; shift 2 ;;
    --limit-wait-seconds) LIMIT_WAIT_SECONDS="$2"; shift 2 ;;
    --no-limit-wait) LIMIT_WAIT_SECONDS=0; shift ;;
    --remote-control) REMOTE_CONTROL=1; shift ;;
    --no-remote-control) REMOTE_CONTROL=0; shift ;;
    --mod) PINNED_MOD="$2"; shift 2 ;;
    --prompt-file) PROMPT_FILE="$2"; shift 2 ;;
    --stop-on-mod-complete) STOP_ON_MOD_COMPLETE=1; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

DRY_RUN="${DRY_RUN:-0}"

# Only Opus orchestrator sessions enable remote control by default (never Haiku/non-Opus).
if [ "$REMOTE_CONTROL" = "auto" ]; then
  case "$ORCH_MODEL" in
    *[Oo][Pp][Uu][Ss]*) REMOTE_CONTROL=1 ;;
    *) REMOTE_CONTROL=0 ;;
  esac
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

PYTHON="$("$ROOT/scripts/fleet/python.sh" 2>/dev/null || command -v python3 || command -v python)"
[ -n "$PYTHON" ] || { echo "Python 3 not found on PATH." >&2; exit 1; }

if [ "$DRY_RUN" != 1 ]; then
  command -v claude >/dev/null 2>&1 || { echo "claude CLI not found on PATH." >&2; exit 1; }
fi

[ -n "$PROMPT_FILE" ] || PROMPT_FILE="$ROOT/scripts/qa/swarm-prompt.txt"
[ -f "$PROMPT_FILE" ] || { echo "Prompt file not found: $PROMPT_FILE" >&2; exit 1; }

QA_DIR="$ROOT/tmp/qa"
mkdir -p "$QA_DIR"

STAMP="$(date +%Y%m%d-%H%M%S)"
LOG_FILE="$QA_DIR/swarm-$STAMP.log"
JOURNAL_FILE="$QA_DIR/swarm-journal.md"
COMPLETED_FILE="$QA_DIR/swarm-completed.txt"
NEEDS_LIVE_FILE="$QA_DIR/swarm-needs-live.txt"
CURRENT_PROMPT_FILE="$QA_DIR/swarm-current-prompt.txt"
CLAUDE_PROJECTS_DIR="$HOME/.claude/projects"

[ -f "$JOURNAL_FILE" ] || printf '# Rekkit Swarm Journal\n\n' >"$JOURNAL_FILE"
[ -f "$COMPLETED_FILE" ] || : >"$COMPLETED_FILE"
[ -f "$NEEDS_LIVE_FILE" ] || : >"$NEEDS_LIVE_FILE"

# Force Opus orchestrator + Haiku subagents, enable Agent Teams, allow 4 parallel Haiku workers, and ensure Rekkit flat mode cannot block subagents.
if [ -z "${CARGO_TARGET_DIR:-}" ] && [ -f "$ROOT/.env" ]; then
  env_ctd="$(grep -E '^[[:space:]]*CARGO_TARGET_DIR=' "$ROOT/.env" | tail -n 1 | cut -d= -f2- | tr -d '\r"'"'" )"
  [ -n "$env_ctd" ] && export CARGO_TARGET_DIR="$env_ctd"
fi
export REKKIT_FLAT=0
export REKKIT_MAX_SUBAGENTS="$MAX_SUBAGENTS"
export CLAUDE_CODE_SUBAGENT_MODEL="$AGENT_MODEL"
export CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1
if [ "$AGENT_TEAMS" = 1 ]; then
  export CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1
fi

CHILD_PID=""
INTERRUPTED=0

cleanup() {
  INTERRUPTED=1
  if [ -n "$CHILD_PID" ] && kill -0 "$CHILD_PID" 2>/dev/null; then
    log "Interrupted; stopping active Claude session (pid=$CHILD_PID)."
    kill -TERM "$CHILD_PID" 2>/dev/null || true
    wait "$CHILD_PID" 2>/dev/null || true
  fi
  exit 130
}
trap cleanup INT TERM

compute_stop_epoch() {
  "$PYTHON" - "$STOP_HOUR" "$STOP_MINUTE" <<'PY'
import datetime, sys
h, m = int(sys.argv[1]), int(sys.argv[2])
now = datetime.datetime.now()
target = now.replace(hour=h, minute=m, second=0, microsecond=0)
if now >= target:
    target += datetime.timedelta(days=1)
print(int(target.timestamp()), target.strftime("%Y-%m-%d %H:%M"), target.strftime("%H:%M"))
PY
}

# Resolve the ordered queue of incomplete mods (returns space-separated list; first entry is active mod).
resolve_mod_queue() {
  "$PYTHON" - "$ROOT" "$COMPLETED_FILE" "$NEEDS_LIVE_FILE" "$PINNED_MOD" <<'PY'
import os, pathlib, re, sys

root = pathlib.Path(sys.argv[1])
completed_path = pathlib.Path(sys.argv[2])
needs_live_path = pathlib.Path(sys.argv[3])
pinned = sys.argv[4].strip()

sys.path.insert(0, str(root / "scripts" / "fleet"))
try:
    import tracker
except Exception:
    tracker = None

completed = set()
for fp in (completed_path, needs_live_path):
    if fp.is_file():
        for line in fp.read_text(encoding="utf-8", errors="replace").splitlines():
            name = line.strip().split()[0].rstrip(":,") if line.strip() else ""
            if name and not name.startswith("#"):
                completed.add(name)

# Parse planning/priority.md into canonical mod IDs.
priority_name_map = {
    "redpower 2": "rustpower_2",
    "rustpower 2": "rustpower_2",
    "buildrust": "buildrust",
    "industrialcraft 2": "inrustrialcraft_2",
    "inrustrialcraft 2": "inrustrialcraft_2",
    "equivalent exchange 2": "equivalent_rust_2",
    "equivalent rust 2": "equivalent_rust_2",
    "railcraft": "railcraft",
    "thermal expansion": "thermal_expansion",
    "forestry": "forestry",
}
priority_order = []
prio_file = root / "planning" / "priority.md"
if prio_file.is_file():
    for line in prio_file.read_text(encoding="utf-8", errors="replace").splitlines():
        m = re.match(r"^\|\s*\d+\s*\|\s*([^|]+?)\s*\|", line)
        if m:
            raw = m.group(1).strip().lower()
            mod_id = priority_name_map.get(raw, re.sub(r"[^a-z0-9]+", "_", raw).strip("_"))
            if mod_id and mod_id not in priority_order:
                priority_order.append(mod_id)

epics = {}
active = None
if tracker is not None:
    try:
        epics = tracker.epics()
        active = tracker.active_mod()
    except Exception:
        epics = {}
        active = None

skip = {
    "rekkit_core",
    "agrarian_skies_2_triage",
    # Already ported / replaced by official Horizon registry mods (playhorizon.dev/mods)
    "enderstorage",
    "computercraft",
    "not_enough_items",
    "applied_energistics",
}
if os.environ.get("REKKIT_NO_CLAIMS") != "1":
    try:
        sys.path.insert(0, str(root / "scripts"))
        import mod_claim as _mc
        _claims = _mc.fetch_claims()
        _ident = _mc.local_identity()
        for _cm, _info in _claims.items():
            if not _info.get("expired") and not _mc.is_same_owner(_info, _ident):
                skip.add(_cm)
    except Exception:
        pass
queue = []

def add(mod_id: str) -> None:
    if not mod_id or mod_id in skip or mod_id in completed or mod_id in queue:
        return
    e = epics.get(mod_id)
    if e and e.get("status") in ("closed", "deferred"):
        return
    queue.append(mod_id)

if pinned:
    add(pinned)
if active:
    add(active)
for m in priority_order:
    add(m)
if epics:
    ordered = sorted(epics.items(), key=lambda kv: (kv[1].get("priority", 99), kv[1].get("created_at", ""), kv[0]))
    for mod_id, e in ordered:
        if e.get("status") not in ("closed", "deferred", "blocked"):
            add(mod_id)

print(" ".join(queue))
PY
}

latest_claude_log_info() {
  "$PYTHON" - "$CLAUDE_PROJECTS_DIR" "$1" <<'PY'
import pathlib, sys
root, since = pathlib.Path(sys.argv[1]), int(sys.argv[2])
best, best_m = "", 0
if root.is_dir():
    for p in root.rglob("*.jsonl"):
        try:
            m = int(p.stat().st_mtime)
        except OSError:
            continue
        if m >= since and m > best_m:
            best_m, best = m, str(p)
print(f"{best_m}|{best}")
PY
}

read -r STOP_EPOCH STOP_LABEL_DATE STOP_CLOCK <<<"$(compute_stop_epoch)"
if [ "$UNTIL_LIMIT" = 1 ]; then
  STOP_LABEL="until interrupted or usage limit"
  STOP_CLOCK="until interrupted or usage limit"
else
  STOP_LABEL="$STOP_LABEL_DATE"
fi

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
  log "Hit Claude usage/rate limit. Auto-waiting ${hrs}h ${mins}m (${total}s) until ~${resume_at} before resuming (Ctrl+C to stop)..."
  local waited=0
  while [ "$INTERRUPTED" = 0 ] && [ "$waited" -lt "$total" ]; do
    local chunk=60
    local rem=$((total - waited))
    [ "$rem" -lt "$chunk" ] && chunk="$rem"
    sleep "$chunk"
    waited=$((waited + chunk))
    if [ "$INTERRUPTED" = 0 ] && [ "$waited" -lt "$total" ] && [ $((waited % 1800)) -eq 0 ]; then
      local r=$((total - waited))
      log "Still waiting for Claude usage reset (~$((r / 3600))h $(((r % 3600) / 60))m remaining, resumes ~${resume_at})..."
    fi
  done
  [ "$INTERRUPTED" = 1 ] && exit 130
  log "Wait finished (${hrs}h ${mins}m). Resuming swarm loop now."
}

LIMIT_RE='usage limit|rate limit|out of usage|credit balance|quota exceeded|hit your limit|resets at|too many requests|rate_limit_error'
BASE_PROMPT="$(cat "$PROMPT_FILE")"

run=1
completed=0
consecutive_errors=0
hit_limit=0
hit_stop_time=0

INITIAL_QUEUE="$(resolve_mod_queue)"
INITIAL_MOD="${INITIAL_QUEUE%% *}"

if [ "$DRY_RUN" = 1 ]; then
  echo "DRY RUN: scripts/qa/run-swarm.sh"
  echo "  orch_model=$ORCH_MODEL"
  echo "  agent_model=$AGENT_MODEL (CLAUDE_CODE_SUBAGENT_MODEL=$CLAUDE_CODE_SUBAGENT_MODEL, FORCE=$CLAUDE_CODE_SUBAGENT_MODEL_FORCE)"
  echo "  agent_teams=$AGENT_TEAMS (CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=${CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS:-0})"
  echo "  effort=$EFFORT"
  echo "  max_subagents=$MAX_SUBAGENTS (REKKIT_MAX_SUBAGENTS=$REKKIT_MAX_SUBAGENTS)"
  echo "  rotate_after=compactions:$MAX_COMPACTIONS, turns:$MAX_TURNS"
  echo "  rekkit_flat=$REKKIT_FLAT"
  echo "  cargo_target_dir=${CARGO_TARGET_DIR:-<default>}"
  echo "  needs_live=$(tr '\n' ' ' <"$NEEDS_LIVE_FILE" | sed 's/ *$//')"
  echo "  stops=$STOP_LABEL"
  echo "  limit_wait=${LIMIT_WAIT_SECONDS}s"
  echo "  remote=$REMOTE_CONTROL"
  echo "  idle=${IDLE_SECONDS}s"
  echo "  active_mod=${INITIAL_MOD:-<none>}"
  echo "  queue_preview=$(printf '%s\n' "$INITIAL_QUEUE" | awk '{for(i=1;i<=NF && i<=8;i++) printf "%s%s",$i,(i<NF && i<8?" -> ":""); print ""}')"
  exit 0
fi

log "Starting Rekkit swarm loop (orch=$ORCH_MODEL, agent=$AGENT_MODEL, teams=$AGENT_TEAMS, effort=$EFFORT, cargo_target_dir=${CARGO_TARGET_DIR:-default}, stops=$STOP_LABEL, limit_wait=${LIMIT_WAIT_SECONDS}s, remote=$REMOTE_CONTROL, idle=${IDLE_SECONDS}s, log=$LOG_FILE)"

while [ "$INTERRUPTED" = 0 ] && { [ "$UNTIL_LIMIT" = 1 ] || [ "$(date +%s)" -lt "$STOP_EPOCH" ]; }; do
  if [ "$MAX_PASSES" -gt 0 ] && [ "$run" -gt "$MAX_PASSES" ]; then
    log "Reached MaxPasses ($MAX_PASSES). Stopping loop."
    break
  fi

  if ! MOD_QUEUE="$(resolve_mod_queue)"; then
    log "Could not work out the mod queue (error above). Stopping loop."
    exit 1
  fi
  if [ -z "$MOD_QUEUE" ]; then
    if [ "$STOP_ON_MOD_COMPLETE" = 1 ] && [ -n "${PREV_ACTIVE_MOD:-}" ]; then
      printf '%s\n' "$PREV_ACTIVE_MOD" >"$QA_DIR/.workit-finished-mod"
      log "Final mod $PREV_ACTIVE_MOD completed! Returning to make workit for rename + asset replacement."
    else
      log "All queued mods are marked complete in $COMPLETED_FILE / tracker. Stopping loop."
    fi
    break
  fi

  ACTIVE_MOD="${MOD_QUEUE%% *}"
  if [ "${REKKIT_NO_CLAIMS:-0}" != "1" ]; then
    claim_out="$("$PYTHON" "$ROOT/scripts/mod_claim.py" claim "$ACTIVE_MOD" 2>&1)"
    claim_rc=$?
    if [ "$claim_rc" -eq 2 ]; then
      log "Mod $ACTIVE_MOD was just claimed by another contributor; skipping to next available mod."
      sleep 2
      continue
    elif [ "$claim_rc" -ne 0 ]; then
      log "Could not claim $ACTIVE_MOD, so not starting it: $claim_out"
      exit 1
    fi
  fi
  if [ "$STOP_ON_MOD_COMPLETE" = 1 ] && [ -n "${PREV_ACTIVE_MOD:-}" ] && [ "$ACTIVE_MOD" != "$PREV_ACTIVE_MOD" ]; then
    printf '%s\n' "$PREV_ACTIVE_MOD" >"$QA_DIR/.workit-finished-mod"
    log "Mod $PREV_ACTIVE_MOD completed! Returning to make workit for rename + asset replacement."
    break
  fi
  PREV_ACTIVE_MOD="$ACTIVE_MOD"
  QUEUE_PREVIEW="$(printf '%s\n' "$MOD_QUEUE" | awk '{for(i=1;i<=NF && i<=6;i++) printf "%s%s",$i,(i<NF && i<6?", ":""); print ""}')"

  pass_start="$(date +%s)"
  log "=== Starting Claude swarm pass #$run (mod=$ACTIVE_MOD, orch=$ORCH_MODEL, agent=$AGENT_MODEL, queue=[$QUEUE_PREVIEW], stop=$STOP_CLOCK) ==="

  {
    printf 'PASS #%s | ACTIVE MOD: %s | MOD QUEUE: %s\n' "$run" "$ACTIVE_MOD" "$QUEUE_PREVIEW"
    printf 'ORCHESTRATOR MODEL: %s | AGENT MODEL: %s | AGENT TEAMS: %s | CARGO_TARGET_DIR: %s\n' "$ORCH_MODEL" "$AGENT_MODEL" "$AGENT_TEAMS" "${CARGO_TARGET_DIR:-default}"
    printf 'CURRENT TIME: %s | TARGET STOP: %s (%s)\n\n' "$(date '+%Y-%m-%d %H:%M')" "$STOP_CLOCK" "$STOP_LABEL"
    printf '%s\n' "$BASE_PROMPT"
  } >"$CURRENT_PROMPT_FILE"

  exit_code=0
  restarted_for_idle=0
  pass_out_file="$QA_DIR/swarm-pass-$run.out"
  : >"$pass_out_file"

  run_headless=0
  if [ "$REMOTE_CONTROL" = 1 ]; then
    launch_prompt="Read tmp/qa/swarm-current-prompt.txt and execute all instructions autonomously as the Opus 5.6 Swarm Orchestrator with Haiku subagents. Start immediately."
    claude_args=(--remote-control --dangerously-skip-permissions)
    [ -n "$ORCH_MODEL" ] && claude_args=(--model "$ORCH_MODEL" "${claude_args[@]}")
    [ -n "$EFFORT" ] && claude_args=(--effort "$EFFORT" "${claude_args[@]}")
    claude_args+=(-- "$launch_prompt")

    log "Remote Control enabled (foreground TTY supervisor). Watchdog idle=${IDLE_SECONDS}s, rotate=(compactions=$MAX_COMPACTIONS, turns=$MAX_TURNS), stop=$STOP_CLOCK."
    sup_args=(--idle-seconds "$IDLE_SECONDS" --stop-epoch "$STOP_EPOCH" --pass-start "$pass_start" --max-compactions "$MAX_COMPACTIONS" --max-turns "$MAX_TURNS")
    [ "$UNTIL_LIMIT" = 1 ] && sup_args+=(--until-limit)

    "$PYTHON" "$ROOT/scripts/qa/claude_supervised.py" "${sup_args[@]}" -- "${claude_args[@]}"
    sup_rc=$?
    case "$sup_rc" in
      42)
        log "Detected Claude usage/rate limit in session log."
        hit_limit=1
        exit_code=0
        ;;
      43)
        log "Claude idle for ${IDLE_SECONDS}s with no active tool processes. Restarting with a fresh pass."
        restarted_for_idle=1
        exit_code=0
        ;;
      44)
        log "Reached stop time ($STOP_CLOCK). Stopping Claude pass #$run."
        hit_stop_time=1
        exit_code=0
        ;;
      45)
        log "No interactive console TTY detected for --remote-control; falling back to headless -p mode for pass #$run."
        run_headless=1
        ;;
      46)
        log "Pass #$run reached compaction cap ($MAX_COMPACTIONS). Rotating to a fresh pass to keep Opus context lean."
        restarted_for_idle=1
        exit_code=0
        ;;
      47)
        log "Pass #$run reached turn cap ($MAX_TURNS). Rotating to a fresh pass to keep Opus context lean."
        restarted_for_idle=1
        exit_code=0
        ;;
      130)
        log "Interrupted by user. Stopping swarm loop."
        exit 130
        ;;
      *)
        exit_code="$sup_rc"
        ;;
    esac
  else
    run_headless=1
  fi

  if [ "$run_headless" = 1 ]; then
    claude_args=(--dangerously-skip-permissions -p "$(cat "$CURRENT_PROMPT_FILE")")
    [ -n "$ORCH_MODEL" ] && claude_args=(--model "$ORCH_MODEL" "${claude_args[@]}")
    [ -n "$EFFORT" ] && claude_args=(--effort "$EFFORT" "${claude_args[@]}")

    claude "${claude_args[@]}" 2>&1 | tee "$pass_out_file" | tee -a "$LOG_FILE"
    exit_code="${PIPESTATUS[0]}"
    if grep -Eiq "$LIMIT_RE" "$pass_out_file"; then
      hit_limit=1
    fi
  fi

  elapsed=$(( $(date +%s) - pass_start ))
  completed=$((completed + 1))
  log "=== Finished swarm pass #$run (mod=$ACTIVE_MOD) in ${elapsed}s (exit=$exit_code) ==="

  [ "$hit_stop_time" = 1 ] && break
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
    log "Hit Claude usage/rate limit (limit_wait=0). Stopping loop."
    exit 42
  fi

  if [ "$exit_code" -ne 0 ] || { [ "$REMOTE_CONTROL" != 1 ] && [ ! -s "$pass_out_file" ] && [ "$elapsed" -lt 15 ]; }; then
    consecutive_errors=$((consecutive_errors + 1))
    log "Pass #$run failed or returned empty quickly ($consecutive_errors / $MAX_CONSECUTIVE_ERRORS)."
    if [ "$consecutive_errors" -ge "$MAX_CONSECUTIVE_ERRORS" ]; then
      log "Too many consecutive failures ($consecutive_errors). Stopping loop."
      break
    fi
    backoff=$((15 * consecutive_errors))
    log "Backing off for ${backoff}s before retry..."
    sleep "$backoff"
  else
    consecutive_errors=0
    sleep 10
  fi

  run=$((run + 1))
done

log "Swarm loop finished after $completed pass(es). Journal: $JOURNAL_FILE"
