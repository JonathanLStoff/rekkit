#!/usr/bin/env bash
# Planner/executor loop for omp, for the reverse-engineering port: bash owns the loop, every omp run is a
# fresh headless session doing ONE job (a ticket, or the rest of a step). Memory lives on disk, never in a chat.
#   make omp      [MOD=<id>] [STAGE=<stage>]  no planner: signal files + the ready-ticket queue pick each prompt
#   make omporch  [MOD=<id>] [STAGE=<stage>]  the worker model plans (a cheap read-only turn) between jobs
#   make ompm365  [MOD=<id>] [STAGE=<stage>]  a stronger planner (M365_MODEL) refocuses the same worker
#
# Stages (the 11-step process, `make conductor-step STEP=<n>`): spec scaffold code check assets harness package.
# omp ends a stage by writing target/omp/<signal>.txt: line 1 PASS|FAIL, then <=10 lines (the report).
#   spec function_writer | scaffold scaffolder | code coder | check checker | assets assets | harness harness | package packager
# After each omp exit bash: files reports (make fleet-inbox), appends target/omp/journal.md (append-only, for you),
# reads+deletes the signal, runs the stage's gate itself (no LLM tokens), then picks the next prompt.
# No signal = same job again, fresh context. Ticket stages (code check assets harness): one ready bead per session.
# Planner (ORCH=self|m365): one read-only turn at each stage end (and every PLAN_EVERY ticket runs) reads
# target/omp/state.md (bounded digest) + the last report, and answers two marker blocks: the rewritten state.md
# (so the same turn compacts) and "stage:/subject:" for the next worker. Bash parses the markers; markerless or
# invalid output is rejected and the deterministic route is used. The planner can hold or go back a stage,
# never skip past what the gate and the report allow, and never end the run before package passed.
# The two models share one GPU, so they alternate; they never run together.
# Env: MOD STAGE ORCH(none|self|m365) OMP_CMD("omp -p") M365_MODEL(m365/gpt-5.5-think-deeper) PLAN_ARGS PLAN_EVERY(8)
#      ITER_SECS MAX_STALLED MAX_ROUNDS STOP_HOUR GATES(0 skips) DRY(1 prints the first prompt). Stop: touch target/omp/stop
# Bash 3.2 safe (macOS): no associative arrays, no mapfile.
set -uo pipefail
cd "$(dirname "$0")/.."

PY=$(scripts/fleet/python.sh) || exit 1
TRK=tracker; [ -f scripts/fleet/tracker.py ] || TRK=beads   # upstream renamed beads.py to tracker.py
MOD=${1:-${MOD:-}}
[ -n "$MOD" ] || MOD=$($PY -c "import sys; sys.path.insert(0,'scripts/fleet'); import $TRK as t; print(t.active_mod() or t.next_mod() or '')")
[ -n "$MOD" ] || { echo "no mod in progress or ready; pass MOD=<id>"; exit 1; }
ORCH=${ORCH:-none}; OMP_CMD=${OMP_CMD:-omp -p}; GATES=${GATES:-1}; DRY=${DRY:-0}
ITER_SECS=${ITER_SECS:-2400}; MAX_STALLED=${MAX_STALLED:-3}; MAX_ROUNDS=${MAX_ROUNDS:-300}
PLAN_ARGS=${PLAN_ARGS:---tools read,grep,glob --thinking=off}; PLAN_EVERY=${PLAN_EVERY:-8}; ticket_runs=0; holds=0
TMO=$(command -v gtimeout || command -v timeout || true)   # macOS: brew install coreutils
D=target/omp; mkdir -p "$D"; LOG=$D/loop.log
CODE_ROLES='domain-builder|domain-builder-pro|content-author|hook-engineer|test-smith'
STAGES="spec scaffold code check assets harness package"

log() { printf '%s [%s] %s\n' "$(date +%H:%M:%S)" "$MOD" "$*" | tee -a "$LOG"; }
signal_of() { case $1 in spec) echo function_writer;; scaffold) echo scaffolder;; code) echo coder;; check) echo checker;; assets) echo assets;; harness) echo harness;; package) echo packager;; esac; }
step_of()   { case $1 in spec) echo 1;; scaffold) echo 2;; code) echo 3;; check) echo 4;; assets) echo 5;; harness) echo 8;; package) echo 9;; esac; }
role_of()   { case $1 in spec) echo spec-writer;; scaffold) echo scaffolder;; code) echo domain-builder;; check) echo parity-critic;; assets) echo asset-smith;; harness) echo test-smith;; package) echo release-clerk;; esac; }
ticket_roles() { case $1 in code|check|harness) echo "$CODE_ROLES";; assets) echo asset-smith;; *) echo;; esac; }
next_of() { local p=""; for s in $STAGES done; do [ "$p" = "$1" ] && { echo "$s"; return; }; p=$s; done; echo done; }

# first ready bead whose role fits the stage: "<bead> <role>"
ready_ticket() {
  local r; r=$(ticket_roles "$1"); [ -n "$r" ] || return 0
  $PY scripts/fleet/$TRK.py ready "$MOD" 2>/dev/null | awk -v re="^($r)$" '$2 ~ re {print $1, $2; exit}'
}

# deterministic gate: 0 = pass; on failure the tail is in target/omp/gate.log. Long commands run here, not in omp.
gate() {
  [ "$GATES" = 1 ] || return 0
  local cmd
  case $1 in
    scaffold) cmd="make check-mods MOD=$MOD";;
    code)     cmd="make agent-gate MOD=$MOD";;
    check)    cmd="make agent-gate MOD=$MOD && make contract-check MOD=$MOD";;
    assets)   cmd="make check-mods MOD=$MOD COMPLETE=1";;
    harness)  cmd="make e2e-mod MOD=$MOD";;
    package)  cmd="make agent-gate MOD=$MOD && make check-mods MOD=$MOD COMPLETE=1";;
    *) return 0;;
  esac
  log "gate $1: $cmd"
  bash -c "$cmd" 2>&1 | tail -n 60 > $D/gate.log; local rc=${PIPESTATUS[0]}
  [ "$rc" = 0 ] || log "gate $1 FAILED (target/omp/gate.log)"
  return "$rc"
}

prompt_for() {  # stage, ticket "<bead> <role>", note
  local st=$1 tk=$2 note=$3 sig; sig=$(signal_of "$st")
  cat <<EOF
Rekkit port of mod "$MOD", stage "$st" (step $(step_of "$st")). You are a fresh session: all state is on disk, nothing is remembered.
Rules are in AGENTS.md. Do not ask questions or summarise. Never git push, rm -rf, edit horizon/, or edit planning/harness-allowed-warnings.txt. Read narrowly (make spec-show, make java-show, never whole classes).
EOF
  if [ -n "$tk" ]; then cat <<EOF

TICKET (do this one only, then exit): bead ${tk% *}, role ${tk#* }.
Run \`make fleet-task BEAD=${tk% *} ROLE=${tk#* }\` (your brief), follow .agents/agents/${tk#* }/agent.md, write your report to target/fleet/inbox/${tk% *}.json. Do not run bd. Do NOT write the signal file.
EOF
  else cat <<EOF

JOB: do the remaining work of this step. Read \`make conductor-step STEP=$(step_of "$st")\` once, and the role file .agents/agents/$(role_of "$st")/agent.md. Run \`make fleet-context MOD=$MOD\` for state. Record decisions with bd (commands: .agents/agents/conductor/agent.md, "Beads").
When the whole stage is finished, write target/omp/$sig.txt: line 1 \`PASS\` (or \`FAIL\` if you could not finish), then at most 10 lines: what you did, what is left, blockers. Then exit. If not finished, write nothing and exit; you will be started again.
EOF
  fi
  [ -n "$note" ] && printf '\nNOTE: %s\n' "$note"
}

idx() { local i=0 x; for x in $STAGES done; do i=$((i+1)); [ "$x" = "$1" ] && { echo $i; return; }; done; echo 0; }
blk() { printf '%s\n' "$2" | tr -d '\r' | awk -v s="<<<$1>>>" -v e="<<<END $1>>>" '$0==e{f=0} f{print} $0==s{f=1}'; }

# One read-only planner turn. Sets PL_STAGE/PL_NOTE (empty = rejected, use the deterministic route) and
# rewrites state.md. $1 label, $2 last report, $3 ceiling: the furthest stage the facts allow.
plan() {
  PL_STAGE=""; PL_NOTE=""
  local facts out st sub state model=""
  facts=$($PY scripts/fleet/$TRK.py ready "$MOD" 2>/dev/null | awk '{print $2}' | sort | uniq -c | head -12 | tr '\n' ';')
  [ "$ORCH" = m365 ] && model="--model ${M365_MODEL:-m365/gpt-5.5-think-deeper}"
  out=$(${TMO:+$TMO 300} $OMP_CMD $PLAN_ARGS $model "You plan the reverse-engineering port of the Minecraft mod \"$MOD\" (original Java -> Rust for Horizon). Stages in order: $STAGES. You do not do the work: a fresh worker does one subject at a time. Answer with ONLY the two blocks at the end, no other text, no tool use unless you must.
STATE (your memory, you rewrite it):
$(cat $D/state.md)
LAST REPORT ($1):
$2
READY TICKETS BY ROLE: ${facts:-none}
Decide the stage and ONE focused subject (under 200 chars: a Java class, a block's contract, a failing check or gate) for the next worker. Passed stage -> next stage. A lead still open (a block that differs from the original, a failing gate) -> deepen it. Closed or stuck twice -> move on or stop. \"done\" only after package passed; \"stop\" only when a person is needed.
Rewrite the state in at most 40 lines: done / open leads / tried / blocked. Drop what is closed.
<<<STATE>>>
...
<<<END STATE>>>
<<<NEXT>>>
stage: <stage|done|stop>
subject: <text>
<<<END NEXT>>>" 2>>"$LOG")
  state=$(blk STATE "$out"); st=$(blk NEXT "$out" | sed -n 's/^stage:[[:space:]]*//p' | head -1 | tr '[:upper:]' '[:lower:]' | tr -d '[:space:]')
  sub=$(blk NEXT "$out" | sed -n 's/^subject:[[:space:]]*//p' | head -1 | tr -d '\000-\037' | cut -c1-200)
  case " $STAGES done stop " in *" $st "*) [ -n "$st" ] && [ -n "$state" ] || st="";; *) st="";; esac
  [ -n "$st" ] || { log "planner output rejected (no markers or bad stage); using the deterministic route"; return 0; }
  printf '%s\n' "$state" | head -n 60 | cut -c1-240 > $D/state.md
  [ "$st" = stop ] || { [ "$(idx "$st")" -le "$(idx "$3")" ] || st=$3; }
  PL_STAGE=$st; PL_NOTE=$sub; log "planner: $st: $sub"
}

STAGE=${STAGE:-}
if [ -z "$STAGE" ]; then
  if [ ! -f "planning/mods/$MOD.md" ]; then STAGE=spec; elif [ ! -d "mods/$MOD" ]; then STAGE=scaffold; else STAGE=code; fi
fi
if [ "$DRY" = 1 ]; then prompt_for "$STAGE" "$(ready_ticket "$STAGE")" ""; exit 0; fi
[ -n "$(command -v ${OMP_CMD%% *})" ] || { echo "${OMP_CMD%% *} is not on PATH (set OMP_CMD)"; exit 1; }

[ -f $D/state.md ] || printf '# State of %s\nstage: %s\ndone: nothing yet\nopen leads: none\nblocked: none\n' "$MOD" "$STAGE" > $D/state.md
note=""; stalled=0; round=0; last_tk=""; same_tk=0
log "start stage=$STAGE orch=$ORCH"
while [ "$STAGE" != done ]; do
  round=$((round+1))
  [ "$round" -le "$MAX_ROUNDS" ] || { log "MAX_ROUNDS reached"; exit 3; }
  [ -f $D/stop ] && { log "stop file"; rm -f $D/stop; exit 0; }
  [ -z "${STOP_HOUR:-}" ] || [ "$((10#$(date +%H)))" -ne "$STOP_HOUR" ] || { log "reached ${STOP_HOUR}:00"; exit 0; }

  tk=$(ready_ticket "$STAGE")
  if [ -z "$tk" ] && [ -z "$note" ] && { [ "$STAGE" = code ] || [ "$STAGE" = assets ]; }; then
    # ticket stage with an empty queue: bash decides, no omp run
    if gate "$STAGE"; then STAGE=$(next_of "$STAGE"); note=""; log "queue empty -> $STAGE"; else note="gate failed; read the last lines of target/omp/gate.log and fix. Cause first, no workarounds."; tk=""; fi
    [ "$STAGE" = done ] && break
    [ -n "$note" ] || continue
  fi
  if [ -n "$tk" ]; then   # the same bead twice running = omp cannot do it
    [ "$tk" = "$last_tk" ] && same_tk=$((same_tk+1)) || same_tk=0; last_tk=$tk
    [ "$same_tk" -lt "$MAX_STALLED" ] || { log "bead ${tk% *} did not close after $MAX_STALLED runs; needs a person"; exit 3; }
  fi

  log "round $round: stage=$STAGE ticket=${tk:-none}"
  prompt=$(prompt_for "$STAGE" "$tk" "$note"); note=""
  ${TMO:+$TMO $ITER_SECS} $OMP_CMD "$prompt" >> "$LOG" 2>&1 || log "omp exited non-zero or timed out"
  make -s fleet-inbox >> "$LOG" 2>&1 || true   # files reports in Beads; bash, not tokens

  found=""; for s in $STAGES; do [ -f "$D/$(signal_of "$s").txt" ] && { found=$s; break; }; done
  if [ -z "$found" ]; then
    if [ -n "$tk" ]; then
      stalled=0; ticket_runs=$((ticket_runs+1))
      [ -n "$(ready_ticket "$STAGE" | grep -F "${tk% *}")" ] && closed=no || closed=yes
      printf '## %s round %s %s %s closed=%s\n' "$(date +%H:%M)" "$round" "$STAGE" "${tk% *}" "$closed" >> $D/journal.md
      if [ "$ORCH" != none ] && [ $((ticket_runs % PLAN_EVERY)) -eq 0 ]; then
        plan "$STAGE, $PLAN_EVERY ticket runs since the last plan" "last bead ${tk% *} closed=$closed" "$STAGE"
        [ "$PL_STAGE" = stop ] && { log "planner says stop; needs a person"; exit 3; }
        [ -n "$PL_STAGE" ] && { STAGE=$PL_STAGE; note=$PL_NOTE; }
      fi
      continue
    fi
    stalled=$((stalled+1)); log "no signal ($stalled/$MAX_STALLED)"
    [ "$stalled" -lt "$MAX_STALLED" ] || { log "stuck in $STAGE; needs a person"; exit 3; }
    continue
  fi
  stalled=0
  sigfile="$D/$(signal_of "$found").txt"; ticket=$(head -n 12 "$sigfile" | cut -c1-300); rm -f "$sigfile"
  verdict=$(printf '%s' "$ticket" | head -n 1 | tr '[:lower:]' '[:upper:]')
  gate_ok=PASS; case $verdict in PASS*) gate "$found" || gate_ok=FAIL;; esac

  # deterministic route (also the fallback when the planner is rejected)
  case $verdict in PASS*) [ "$gate_ok" = PASS ] && nxt=$(next_of "$found") || nxt=$found;; *) case $found in spec|scaffold|code) nxt=$found;; *) nxt=code;; esac;; esac
  printf '## %s round %s %s %s gate=%s\n%s\n' "$(date +%H:%M)" "$round" "$found" "$verdict" "$gate_ok" "$ticket" >> $D/journal.md
  if [ "$ORCH" != none ]; then
    plan "stage $found, $verdict, gate $gate_ok" "$ticket$([ "$gate_ok" = FAIL ] && printf '\ngate tail:\n%s' "$(tail -n 5 $D/gate.log | cut -c1-200)")" "$nxt"
    if [ -n "$PL_STAGE" ]; then
      # after a clean PASS the planner may hold a stage twice (deepen a lead), then bash moves on
      case $verdict in PASS*) if [ "$gate_ok" = PASS ] && [ "$PL_STAGE" != stop ] && [ "$(idx "$PL_STAGE")" -lt "$(idx "$nxt")" ]; then
        holds=$((holds+1)); [ "$holds" -le 2 ] || { log "planner held $holds times after a clean pass; moving on"; PL_STAGE=$nxt; }; else holds=0; fi;; esac
      nxt=$PL_STAGE; note=$PL_NOTE
    fi
  fi
  [ "$nxt" = stop ] && { log "planner says stop; needs a person"; exit 3; }
  [ "$gate_ok" = FAIL ] && note="${note:+$note | }gate failed; read the last lines of target/omp/gate.log and fix the cause. $(printf '%s' "$ticket" | sed -n 2,4p | tr '\n' ' ')"
  case $verdict in PASS*) ;; *) note="${note:+$note | }previous session said FAIL: $(printf '%s' "$ticket" | sed -n 2,5p | tr '\n' ' ')";; esac
  log "$found: $verdict gate=$gate_ok -> $nxt"; STAGE=$nxt
done
log "DONE: $MOD packaged. Review it: make play MOD=$MOD"
