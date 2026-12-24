#!/usr/bin/env bash
set -uo pipefail

STOP_HOUR=3
STOP_MINUTE=55
UNTIL_LIMIT=0
MODEL="${OVERNIGHT_MODEL:-claude-opus-5-6}"
MAX_PASSES=0
MAX_CONSECUTIVE_ERRORS=4
IDLE_SECONDS=180
REMOTE_CONTROL=0
MOD="${MOD:-redpower_2}"
PROMPT_FILE=""

while [ $# -gt 0 ]; do
  case "$1" in
    --stop-hour) STOP_HOUR="$2"; shift 2 ;;
    --stop-minute) STOP_MINUTE="$2"; shift 2 ;;
    --until-limit) UNTIL_LIMIT=1; shift ;;
    --model) MODEL="$2"; shift 2 ;;
    --max-passes) MAX_PASSES="$2"; shift 2 ;;
    --idle-seconds) IDLE_SECONDS="$2"; shift 2 ;;
    --remote-control) REMOTE_CONTROL=1; shift ;;
    --mod) MOD="$2"; shift 2 ;;
    --prompt-file) PROMPT_FILE="$2"; shift 2 ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

command -v claude >/dev/null 2>&1 || { echo "claude CLI not found on PATH." >&2; exit 1; }
[ -n "$PROMPT_FILE" ] || PROMPT_FILE="$ROOT/scripts/qa/overnight-prompt.txt"
[ -f "$PROMPT_FILE" ] || { echo "Prompt file not found: $PROMPT_FILE" >&2; exit 1; }

QA_DIR="$ROOT/tmp/qa"
mkdir -p "$QA_DIR"

STAMP="$(date +%Y%m%d-%H%M%S)"
LOG_FILE="$QA_DIR/overnight-$STAMP.log"
JOURNAL_FILE="$QA_DIR/overnight-journal.md"
CURRENT_PROMPT_FILE="$QA_DIR/current-prompt.txt"
CLAUDE_PROJECTS_DIR="$HOME/.claude/projects"

[ -f "$JOURNAL_FILE" ] || printf '# Rekkit Overnight Journal\n\n' >"$JOURNAL_FILE"

compute_stop_epoch() {
  python3 - "$STOP_HOUR" "$STOP_MINUTE" <<'PY'
import datetime, sys
h, m = int(sys.argv[1]), int(sys.argv[2])
now = datetime.datetime.now()
target = now.replace(hour=h, minute=m, second=0, microsecond=0)
if now >= target:
    target += datetime.timedelta(days=1)
print(int(target.timestamp()), target.strftime("%Y-%m-%d %H:%M"), target.strftime("%H:%M"))
PY
}

read -r STOP_EPOCH STOP_LABEL_DATE STOP_CLOCK <<<"$(compute_stop_epoch)"
if [ "$UNTIL_LIMIT" = 1 ]; then
  STOP_LABEL="until usage limit"
  STOP_CLOCK="until usage limit"
else
  STOP_LABEL="$STOP_LABEL_DATE"
fi

log() {
  local line="[$(date +%H:%M:%S)] $*"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
}

LIMIT_RE='usage limit|rate limit|out of usage|credit balance|quota exceeded|hit your limit|resets at|too many requests|rate_limit_error'
BASE_PROMPT="$(cat "$PROMPT_FILE")"

run=1
completed=0
consecutive_errors=0
hit_limit=0
hit_stop_time=0

log "Starting Rekkit overnight loop (mod=$MOD, model=$MODEL, stops=$STOP_LABEL, remote=$REMOTE_CONTROL, idle=${IDLE_SECONDS}s, log=$LOG_FILE)"

while [ "$UNTIL_LIMIT" = 1 ] || [ "$(date +%s)" -lt "$STOP_EPOCH" ]; do
  if [ "$MAX_PASSES" -gt 0 ] && [ "$run" -gt "$MAX_PASSES" ]; then
    log "Reached MaxPasses ($MAX_PASSES). Stopping loop."
    break
  fi

  pass_start="$(date +%s)"
  log "=== Starting Claude overnight pass #$run (mod=$MOD, model=$MODEL, target stop: $STOP_CLOCK) ==="

  {
    printf 'PASS #%s | MOD: %s | CURRENT TIME: %s | TARGET STOP TIME: %s (%s)\n\n' \
      "$run" "$MOD" "$(date '+%Y-%m-%d %H:%M')" "$STOP_CLOCK" "$STOP_LABEL"
    printf '%s\n' "$BASE_PROMPT"
  } >"$CURRENT_PROMPT_FILE"

  exit_code=0
  restarted_for_idle=0
  pass_out_file="$QA_DIR/pass-$run.out"
  : >"$pass_out_file"

  if [ "$REMOTE_CONTROL" = 1 ]; then
    launch_prompt="Read tmp/qa/current-prompt.txt and execute all instructions autonomously. Start immediately."
    claude_args=(--remote-control --dangerously-skip-permissions)
    [ -n "$MODEL" ] && claude_args=(--model "$MODEL" "${claude_args[@]}")
    claude_args+=(-- "$launch_prompt")

    log "Remote Control enabled. Watchdog idle=${IDLE_SECONDS}s, hard stop=$STOP_CLOCK."
    claude "${claude_args[@]}" &
    pid=$!

    while kill -0 "$pid" 2>/dev/null; do
      sleep 10
      kill -0 "$pid" 2>/dev/null || break

      if [ "$UNTIL_LIMIT" != 1 ] && [ "$(date +%s)" -ge "$STOP_EPOCH" ]; then
        log "Reached stop time ($STOP_CLOCK). Stopping Claude pass #$run."
        kill -TERM "$pid" 2>/dev/null || true
        hit_stop_time=1
        break
      fi

      latest_log="$(python3 - "$CLAUDE_PROJECTS_DIR" "$((pass_start - 5))" <<'PY'
import pathlib, sys
root, since = pathlib.Path(sys.argv[1]), int(sys.argv[2])
best, best_m = "", 0
if root.is_dir():
    for p in root.rglob("*.jsonl"):
        try:
            m = p.stat().st_mtime
        except OSError:
            continue
        if m >= since and m > best_m:
            best_m, best = m, str(p)
print(best)
PY
)"
      if [ -n "$latest_log" ]; then
        tail_text="$(tail -n 25 "$latest_log" 2>/dev/null || true)"
        if printf '%s\n' "$tail_text" | grep -Eiq "$LIMIT_RE" \
           && printf '%s\n' "$tail_text" | grep -Eiq '"isApiErrorMessage"[[:space:]]*:[[:space:]]*true|rate_limit|credit balance|hit your limit|resets '; then
          log "Detected Claude usage/rate limit in $(basename "$latest_log"). Stopping loop."
          kill -TERM "$pid" 2>/dev/null || true
          hit_limit=1
          break
        fi
        mtime="$(stat -f %m "$latest_log" 2>/dev/null || echo "$pass_start")"
        idle_sec=$(( $(date +%s) - mtime ))
        if [ "$idle_sec" -ge "$IDLE_SECONDS" ] && ! pgrep -P "$pid" >/dev/null 2>&1; then
          log "Claude idle for ${idle_sec}s with no active tool processes. Restarting with a fresh pass."
          kill -TERM "$pid" 2>/dev/null || true
          restarted_for_idle=1
          break
        fi
      fi
    done

    wait "$pid" 2>/dev/null
    exit_code=$?
    if [ "$restarted_for_idle" = 1 ] || [ "$hit_stop_time" = 1 ] || [ "$hit_limit" = 1 ]; then
      exit_code=0
    fi
  else
    claude_args=(--dangerously-skip-permissions -p "$(cat "$CURRENT_PROMPT_FILE")")
    [ -n "$MODEL" ] && claude_args=(--model "$MODEL" "${claude_args[@]}")

    claude "${claude_args[@]}" 2>&1 | tee "$pass_out_file" | tee -a "$LOG_FILE"
    exit_code="${PIPESTATUS[0]}"
    if grep -Eiq "$LIMIT_RE" "$pass_out_file"; then
      hit_limit=1
    fi
  fi

  elapsed=$(( $(date +%s) - pass_start ))
  completed=$((completed + 1))
  log "=== Finished pass #$run in ${elapsed}s (exit=$exit_code) ==="

  [ "$hit_stop_time" = 1 ] && break
  if [ "$hit_limit" = 1 ]; then
    log "Hit Claude usage/rate limit. Stopping loop."
    break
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

log "Overnight loop finished after $completed pass(es). Journal: $JOURNAL_FILE"
