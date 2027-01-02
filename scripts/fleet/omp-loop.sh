#!/usr/bin/env bash
# Overnight mod builder: a planner and a builder turn alternate on one mod, local models via omp (oh-my-pi).
# The planner picks the next piece of work (a ready ticket, a failing gate, a contract problem) from a compacted
# memory; a fresh builder does that one piece in a write jail; the harness, never a model, judges it with
# `make agent-gate` and `make contract-check`, and files ticket reports with `make fleet-inbox`.
#
#   scripts/fleet/omp-loop.sh loop queue|orch|m365 [<mod>]   (make omp|omporch|ompm365 [MOD=<id>])
#
# Env: STOP_HOUR=8 (local hour to stop), OMP_RESET=1 (wipe the memory), OMP_ONCE=1 (one iteration),
# OMP_SKIP_STATIC=1 (no gate at start), LOCAL_MODEL, PLANNER_MODEL, WORKER_MODEL, FORMATTER_MODEL, M365_MODEL,
# WORKER_TIMEOUT, WORKER_MAXTIME, PLAN_TIMEOUT, GATE_TIMEOUT, WORKER_TOOLS.
set -euo pipefail
cd "$(dirname "$0")/../.."

export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export PYTHONDONTWRITEBYTECODE=1
STOP_HOUR="${STOP_HOUR:-8}"
WORKER_TIMEOUT="${WORKER_TIMEOUT:-1500}"
WORKER_MAXTIME="${WORKER_MAXTIME:-1200}"
PLAN_TIMEOUT="${PLAN_TIMEOUT:-300}"
GATE_TIMEOUT="${GATE_TIMEOUT:-1800}"
LOCAL_THINKING="${LOCAL_THINKING:-off}"
LOCAL_MODEL="${LOCAL_MODEL:-ollama/gemma4:26b-mlx}"
PLANNER_MODEL="${PLANNER_MODEL:-$LOCAL_MODEL}"
WORKER_MODEL="${WORKER_MODEL:-$LOCAL_MODEL}"
FORMATTER_MODEL="${FORMATTER_MODEL:-$LOCAL_MODEL}"
M365_MODEL="${M365_MODEL:-m365/gpt-5.5-think-deeper}"
WORKER_TOOLS="${WORKER_TOOLS:-read,bash,grep,glob,edit,write}"
BUILD_ROLES="scaffolder domain-builder domain-builder-pro content-author asset-smith hook-engineer test-smith"
ROOT="$PWD"
MAKE="${MAKE:-make}"

MOD=""
OMP_DIR=""
init_paths() {
  OMP_DIR="${OMP_DIR_OVERRIDE:-target/omp/$MOD}"
  STATE="$OMP_DIR/state.md"
  JOURNAL="$OMP_DIR/journal.md"
  REPORT="$OMP_DIR/report.md"
  WORKER_JSON="$OMP_DIR/worker.json"
  INVESTIGATION="$OMP_DIR/investigation.txt"
  NEXT="$OMP_DIR/next.txt"
  LOG="$OMP_DIR/log.md"
  OMP_JAIL="$OMP_DIR/omp-jail.sb"
  GATE_LOG="$OMP_DIR/gate.log"
  GATE_FLAG="$OMP_DIR/gate.flag"
  CONTRACT_LOG="$OMP_DIR/contract.log"
  BRIEF="$OMP_DIR/brief.md"
  BLOCKED_FILE="$OMP_DIR/blocked.txt"
  mkdir -p "$OMP_DIR"
}

TIMEOUT="$(command -v gtimeout || command -v timeout || true)"
preflight() {
  [ -n "$TIMEOUT" ] || { echo "need gtimeout (brew install coreutils)" >&2; exit 1; }
  command -v omp >/dev/null || { echo "omp not on PATH" >&2; exit 1; }
  command -v issuectl >/dev/null || { echo "issuectl not on PATH" >&2; exit 1; }
  [ -x /usr/bin/sandbox-exec ] || { echo "sandbox-exec missing (this script is macOS only)" >&2; exit 1; }
}

log() { echo "$*" | tee -a "$LOG"; }

# The builder may write only its mod, the shared core crate and the build/scratch dirs. horizon/, issues/,
# planning/ (the spec and contracts come from the Java), scripts/ and .git stay read only.
write_omp_jail() {
  cat >"$OMP_JAIL" <<SB
(version 1)
(allow default)
(deny file-write*)
(allow file-write*
  (subpath "$ROOT/mods/$MOD")
  (subpath "$ROOT/crates/rekkit_core")
  (subpath "$ROOT/planning/mods/$MOD.contract")
  (subpath "$ROOT/target")
  (subpath "$HOME/.cargo")
  (subpath "$HOME/.rustup")
  (subpath "$HOME/.omp")
  (subpath "$HOME/Library/Caches")
  (subpath "$HOME/Library/Logs")
  (subpath "/private/var/folders")
  (subpath "/private/tmp")
  (literal "/dev/null")
  (literal "/dev/tty")
  (regex #"^/dev/ttys[0-9]+\$"))
(deny network*)
(allow network* (remote ip "localhost:*"))
(allow network* (remote unix-socket))
SB
}

# Any change outside the builder's own paths halts the run (the jail should make this impossible).
fingerprint() {
  { git status --porcelain -- . ":!mods/$MOD" ':!crates/rekkit_core' ":!planning/mods/$MOD.contract" ':!target'
    git diff -- . ":!mods/$MOD" ':!crates/rekkit_core' ":!planning/mods/$MOD.contract" ':!target'; } | shasum
}

# Snapshot/rollback for the builder's writable paths so a turn that breaks a passing gate is reverted cleanly.
snapshot_worktree() {
  git diff --binary -- "mods/$MOD" crates/rekkit_core "planning/mods/$MOD.contract" >"$OMP_DIR/diff_before.patch" 2>/dev/null || : >"$OMP_DIR/diff_before.patch"
  git ls-files --others --exclude-standard -- "mods/$MOD" crates/rekkit_core "planning/mods/$MOD.contract" | sort >"$OMP_DIR/untracked_before.txt" 2>/dev/null || : >"$OMP_DIR/untracked_before.txt"
}

rollback_worktree() {
  local f
  git ls-files --others --exclude-standard -- "mods/$MOD" crates/rekkit_core "planning/mods/$MOD.contract" | sort >"$OMP_DIR/untracked_after.txt" 2>/dev/null || : >"$OMP_DIR/untracked_after.txt"
  while IFS= read -r f; do
    [ -n "$f" ] && rm -f -- "$f"
  done < <(comm -13 "$OMP_DIR/untracked_before.txt" "$OMP_DIR/untracked_after.txt")
  git checkout -- "mods/$MOD" crates/rekkit_core "planning/mods/$MOD.contract" 2>/dev/null || true
  if [ -s "$OMP_DIR/diff_before.patch" ]; then
    git apply "$OMP_DIR/diff_before.patch" 2>/dev/null || true
  fi
}

# AGENTS.md: never Cargo.toml or .rs under mods/<id>/content/.
content_code() { find "mods/$MOD/content" \( -name '*.rs' -o -name Cargo.toml \) -print 2>/dev/null | head -5; }

seconds_to_stop() {
  local now
  now=$((10#$(date +%H) * 3600 + 10#$(date +%M) * 60 + 10#$(date +%S)))
  echo $(((STOP_HOUR * 3600 - now + 86400) % 86400))
}

omp_model_flag() { [ -n "$1" ] && printf ' --model %s' "$1"; }

# Ready tickets of builder roles: "<bead> <role> <title>" per line.
ready_tickets() {
  $MAKE -s fleet-ready MOD="$MOD" 2>/dev/null | awk -v roles=" $BUILD_ROLES " '
    NF >= 3 && $1 !~ /ticket\(s\)|^No$/ && index(roles, " " $2 " ") { print }' || true
}

# The harness's verdict on the tree: agent-gate pass/fail and the contract problem count.
run_gate() {
  if "$TIMEOUT" "$GATE_TIMEOUT" $MAKE agent-gate MOD="$MOD" >"$GATE_LOG.full" 2>&1; then
    echo pass >"$GATE_FLAG"
  else
    echo fail >"$GATE_FLAG"
  fi
  tail -n 80 "$GATE_LOG.full" >"$GATE_LOG"
  "$TIMEOUT" 600 $MAKE contract-check MOD="$MOD" >"$CONTRACT_LOG" 2>&1 || true
}
gate_verdict() { cat "$GATE_FLAG" 2>/dev/null || echo unknown; }
contract_count() {
  sed -n 's/^\([0-9][0-9]*\) contract problem(s).*/\1/p' "$CONTRACT_LOG" 2>/dev/null | tail -1 | grep . || echo 0
}

mod_map() {
  cat <<MAP
## Mod: $MOD (Rekkit port of a Java Minecraft mod to a Horizon dual-artifact Rust mod)
- Spec outline: planning/mods/$MOD.md (make spec-toc MOD=$MOD / make spec-show MOD=$MOD SECTION="...")
- Contracts: planning/mods/$MOD.contract/<name>.json (shape, faces, GUI slots, scenarios). The port is the original.
- Code: mods/$MOD/src (domain crate), mods/$MOD/native/mixins/$MOD (hooks), mods/$MOD/content (data only),
  mods/$MOD/tests (unit + tests/e2e_actions.json). Shared code: crates/rekkit_core. Layout: copy mods/example_mod.
- Proof: make agent-gate MOD=$MOD (tests, check-mods, harness dry run); make contract-check MOD=$MOD.
MAP
}

worker_prompt() {
  local role="$1" bead="$2" task="$3"
  cat <<EOF
You are the $role builder for the Rekkit mod $MOD. Do the ONE piece of work below, completely, then stop. Do not ask
questions. A harness checks your work afterwards with \`make agent-gate MOD=$MOD\` and \`make contract-check MOD=$MOD\`.

WORK:
$task
$( [ "$bead" != - ] && printf '\nThis is ticket %s. Its brief (from make fleet-task) follows.\n' "$bead" )
$( [ "$bead" != - ] && cat "$BRIEF" 2>/dev/null )
$( case "$task" in *scenario*|*"contract problem"*) cat <<'HINT'

SCENARIO CONTRACT FIX INSTRUCTIONS (READ THIS FIRST):
- Contract scenarios live in `planning/mods/$MOD.contract/<name>.json` (NOT `mods/$MOD/tests/e2e_actions.json`!).
- Do NOT spend turns reading unrelated `.rs` files, Java sources, or running `cargo test`.
- Step 1: Read `planning/mods/$MOD.contract/<block_or_item_name>.json` (use the exact block/item name from the contract problem).
- Step 2: Update the `"scenarios"` entry using `python3` (`json.load` -> modify dict -> `json.dump(..., indent=2)`) so the JSON is GUARANTEED valid. NEVER hand-edit JSON with `edit`.
- Valid step keys (do NOT invent step keys):
  - Actions: `{"setblock": [dx, dy, dz, "id"]}`, `{"use": "item_id", "on": [dx, dy, dz]}`, `{"interact": [dx, dy, dz]}`, `{"insert": [dx, dy, dz, "item_id", count]}`, `{"wait": 20}`, `{"reload_chunk": true}`
  - Assertions (MUST include at least one): `{"expect_block": [dx, dy, dz, "id[prop=val]"]}` (with block-state `[...]`), `{"expect_data": [dx, dy, dz, "regex"]}`, `{"expect_message": "regex"}`, `{"ctl": ["cmd"], "expect": "regex"}`
  - For item-use scenarios, always `setblock` a target block at `[0, 0, 0]` (or aim at floor `[0, -1, 0]`) before `use` so it does not act on air.
- Step 3: Run `python3 -m json.tool planning/mods/$MOD.contract/<name>.json >/dev/null && make contract-check MOD=$MOD` to confirm the contract problem count drops.
- You MUST edit `planning/mods/$MOD.contract/<name>.json` within your first 5 tool calls.
HINT
;; esac | sed "s|\\\$MOD|$MOD|g" )

$(mod_map)

$(python3 -I scripts/fleet/omp_graph.py scope "$MOD" "$OMP_DIR" "$task" 2>/dev/null || true)

RULES (AGENTS.md; the jail enforces the paths):
- ACT with the tools. Call a tool, wait for its result, then the next. Never write a tool call as text.
- You may write ONLY under mods/$MOD/, crates/rekkit_core/, planning/mods/$MOD.contract/ and target/. Never horizon/, issues/, scripts/.
  Never Cargo.toml or .rs under mods/$MOD/content/. Never git, issuectl, push, sign or release.
- Spec first (make spec-show), then the original Java one method at a time
  (make java-show DIR=<decompiled> MEMBER=<Class#method>); never a whole class, never grep the Java or spec.
  Write your own Rust; do not paste Java. Use crates/rekkit_core for energy, stacks, tanks, grids, side config.
- Every native hook checks its own namespace ($MOD:) first. Copy mods/example_mod's shapes.
- Read narrowly: no recursive listings, no find/tree, no reading a file twice.
- Before you stop, run \`cargo test --offline --manifest-path mods/$MOD/Cargo.toml\` once and fix what you broke.
  The network is off: use --offline for cargo.
$( [ "$bead" != - ] && printf -- '- Write your report to target/fleet/inbox/%s.json: {"bead":"%s","role":"%s","status":"done|partial|blocked","summary":"...","files":[...],"notes":"...","follow_ups":[{"title":"...","why":"..."}]}\n' "$bead" "$bead" "$role" )
- BUDGET: about 25 tool calls. Finish a smaller piece fully rather than a big one halfway.

END with this block, every field on ONE line:
<<<REPORT>>>
subject: <the piece of work, one line>
result: DONE | PARTIAL | BLOCKED
what: <one line: what you changed>
files: <comma-separated paths you wrote, or ->
blocker: <one line: what stops the rest, or ->
next: <one line: the most useful next piece on this mod, or ->
<<<END>>>
EOF
}

# The builder runs in json mode, bounded by WORKER_MAXTIME; the harness rebuilds what it did from the true tool trace.
extract_investigation() {
  python3 -I - "$WORKER_JSON" <<'PY'
import json, sys
out = []
def result_text(e):
    r = e.get("result") or {}
    if isinstance(r, dict):
        return "\n".join(c.get("text", "") for c in (r.get("content") or [])
                         if isinstance(c, dict) and c.get("type") == "text")
    return str(r or "")
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    try:
        e = json.loads(line)
    except Exception:
        continue
    t = e.get("type")
    if t == "tool_execution_start":
        args = json.dumps(e.get("args") or {}, ensure_ascii=False)
        args = args if len(args) <= 200 else args[:200] + "…"
        intent = (e.get("intent") or "").strip()
        out.append(f"• {e.get('toolName')} {args}" + (f"  [{intent}]" if intent else ""))
    elif t == "tool_execution_end":
        name, is_err = e.get("toolName"), bool(e.get("isError"))
        if name == "bash" or is_err:
            snip = result_text(e).strip()
            snip = snip if len(snip) <= 600 else snip[:600] + "…"
            out.append(f"    → {'ERROR ' if is_err else ''}output: {snip}")
    elif t == "message_end":
        m = e.get("message") or {}
        if m.get("role") == "assistant":
            for c in (m.get("content") or []):
                if isinstance(c, dict) and c.get("type") == "text" and c.get("text", "").strip():
                    out.append("NOTE: " + c["text"].strip())
body = "\n".join(out)
print(body if len(body) <= 8000 else body[:8000] + "\n…(trace truncated)")
PY
}

formatter_prompt() {
  cat <<EOF
You are a formatter. Below is the TRUE trace of what a Rekkit mod builder just did: each tool call, each command's
output, and its notes. Summarize ONLY what the trace shows into exactly one block. Output ONLY the block.
Keep EVERY field on ONE line. Never invent a file, change or error that is not in the trace; write - instead.
"result: DONE" only if the trace shows the files written and the work finished; otherwise PARTIAL or BLOCKED.

SUBJECT:
$(cat "$NEXT" 2>/dev/null)

FORMAT:
<<<REPORT>>>
subject: <the piece of work, one line>
result: DONE | PARTIAL | BLOCKED
what: <one line: what the trace shows was changed>
files: <comma-separated paths written, or ->
blocker: <one line, or ->
next: <one line, or ->
<<<END>>>

TRACE:
$(cat "$INVESTIGATION" 2>/dev/null)
EOF
}

worker_empty() {
  { echo "<<<REPORT>>>"; echo "subject: $(cat "$NEXT" 2>/dev/null)"; echo "result: BLOCKED"
    echo "what: $1"; echo "files: -"; echo "blocker: $1"; echo "next: -"; echo "<<<END>>>"; } >"$REPORT"
  log "builder: $1"
}

run_worker() {
  local role="$1" bead="$2" task="$3" content
  : >"$WORKER_JSON"
  CARGO_NET_OFFLINE=true "$TIMEOUT" "$WORKER_TIMEOUT" sandbox-exec -f "$OMP_JAIL" \
    omp -p --mode=json --cwd "$ROOT" --max-time "$WORKER_MAXTIME" --auto-approve --no-session --no-skills \
    --no-rules --no-extensions --thinking "$LOCAL_THINKING"$(omp_model_flag "$WORKER_MODEL") \
    --tools "$WORKER_TOOLS" "$(worker_prompt "$role" "$bead" "$task")" </dev/null >"$WORKER_JSON" 2>&1 || true
  extract_investigation >"$INVESTIGATION" 2>/dev/null || true
  content="$(tr -d '[:space:]' <"$INVESTIGATION" 2>/dev/null | wc -c | tr -d ' ')"
  log "builder trace: ${content} non-space chars"
  if [ "${content:-0}" -lt 40 ]; then
    worker_empty "builder produced no usable trace (timed out or aborted before doing anything)"
    return 0
  fi
  "$TIMEOUT" "$PLAN_TIMEOUT" omp -p --auto-approve --no-session --no-skills --no-rules --no-extensions \
    --thinking off$(omp_model_flag "$FORMATTER_MODEL") --no-tools "$(formatter_prompt)" \
    </dev/null >"$REPORT" 2>&1 || true
  grep -q '<<<REPORT>>>' "$REPORT" 2>/dev/null || worker_empty "formatter produced no report block"
}

# A ticket closes only on the harness's word: a "done" report on a failing gate is filed as partial, and a ticket
# the builder left without a report gets a partial one from the trace, so its progress is noted and it stays open.
settle_ticket() {
  local bead="$1" role="$2" verdict
  verdict="$(gate_verdict)"
  python3 -I - "target/fleet/inbox/$bead.json" "$bead" "$role" "$verdict" "$REPORT" "$GATE_LOG" <<'PY'
import json, re, sys
from pathlib import Path
path, bead, role, verdict, report, gate = sys.argv[1:7]
p = Path(path)
block = Path(report).read_text(encoding="utf-8", errors="replace") if Path(report).is_file() else ""
field = lambda k: (re.findall(rf"^{k}:\s*(.*)$", block, re.M) or ["-"])[-1].strip()
data = {}
if p.is_file():
    try:
        data = json.loads(p.read_text(encoding="utf-8"))
    except ValueError:
        data = {}
if not data:
    data = {"bead": bead, "role": role, "status": "partial", "summary": field("what"),
            "files": [f.strip() for f in field("files").split(",") if f.strip() not in ("", "-")],
            "notes": "Written by the omp loop from the builder's trace (it left no report)."}
data.setdefault("bead", bead)
data.setdefault("role", role)
if verdict != "pass" and data.get("status", "done") == "done":
    tail = "\n".join(Path(gate).read_text(encoding="utf-8", errors="replace").splitlines()[-15:]) \
        if Path(gate).is_file() else ""
    data["status"] = "partial"
    data["notes"] = (data.get("notes") or "") + "\nThe omp loop's make agent-gate failed after this work:\n" + tail
p.parent.mkdir(parents=True, exist_ok=True)
p.write_text(json.dumps(data, indent=2), encoding="utf-8")
print(data["status"])
PY
}

filter_blocked() {
  python3 -I -c '
import pathlib, sys
bfile = pathlib.Path(sys.argv[1])
blocked_tasks = []
if bfile.is_file():
    for raw in bfile.read_text(encoding="utf-8", errors="replace").splitlines():
        parts = raw.split("|", 2)
        task = (parts[2] if len(parts) == 3 else raw).strip()
        if task.startswith("Fix this contract problem:"):
            task = task[len("Fix this contract problem:"):].strip()
        if len(task) >= 15:
            blocked_tasks.append(task)
for line in sys.stdin:
    s = line.rstrip("\n")
    if any(bt in s or (len(s) >= 15 and s in bt) for bt in blocked_tasks):
        continue
    print(s)
' "$BLOCKED_FILE"
}

unblocked_contracts() {
  [ -f "$CONTRACT_LOG" ] || return 0
  grep -v '^python\|^make' "$CONTRACT_LOG" 2>/dev/null | filter_blocked
}

plan_prompt() {
  cat <<EOF
You are the build orchestrator for the Rekkit mod $MOD. You do not write code; you pick the single most valuable next
piece of work for a fresh builder that has NO memory of earlier turns, and you keep the running memory small.

PRIORITY: 1) a FAILING GATE is fixed first (a broken build blocks everything); 2) a READY TICKET; 3) one CONTRACT
PROBLEM (or a small group on one block) from the contract-check list, by the role it names. Make the work concrete:
name the files, the block/item, the behaviour and the spec section. One piece a builder finishes in ~25 tool calls.

CAP EACH PIECE: after 3 builder turns on one piece with no progress (gate still failing on it, contract count not
down, result not DONE), move it to BLOCKED and pick something else. Never repeat a DONE piece.
Roles you may use: $BUILD_ROLES. Work for any other role (spec-writer, conductor, a person) goes to BLOCKED.

CURRENT STATE (your compacted memory):
$( ( [ -f "$STATE" ] && head -n 80 "$STATE" | filter_blocked ) || mod_map )

GATE (make agent-gate MOD=$MOD): $(gate_verdict)
$( [ "$(gate_verdict)" = pass ] || tail -n 40 "$GATE_LOG" 2>/dev/null )

CONTRACT PROBLEMS: $(contract_count)
$(unblocked_contracts | head -n 25)

READY TICKETS (bead role title):
$(ready_tickets | head -n 20)

LAST BUILDER REPORT:
$(tail -n 20 "$REPORT" 2>/dev/null || echo "(none yet: this is the first turn)")

RECENT WIKI ATTEMPT LOG (do NOT repeat reverted/failed fixes):
$(tail -n 10 "$OMP_DIR/wiki/log.md" 2>/dev/null || echo "(none yet)")

Emit EXACTLY these two blocks and nothing else. Keep STATE under ~60 lines.
<<<STATE>>>
## Done
<piece -> one-line outcome>
## In progress (turns so far)
<one line each>
## Blocked
<piece: why, so it is never retried>
## Next up
<one line each, most valuable first>
<<<NEXT>>>
<role> | <bead id, or -> | <one line: the concrete piece of work>
(or the single word STOP when nothing a builder can do is left)
EOF
}

run_planner() {
  local model_flag
  if [ "$1" = m365 ]; then model_flag=" --model $M365_MODEL"; else model_flag="$(omp_model_flag "$PLANNER_MODEL")"; fi
  # shellcheck disable=SC2086
  "$TIMEOUT" "$PLAN_TIMEOUT" omp -p --auto-approve --no-session --no-skills --no-rules --no-extensions \
    --thinking "$LOCAL_THINKING"$model_flag --no-tools "$(plan_prompt)" </dev/null 2>&1
}

# Split the planner's stdout into state.md and next.txt (on <<<NEXT>>>). Returns 1 if either side is empty.
apply_plan() {
  local out="$1"
  awk '
    !n && /<<<NEXT>>>/ { n=1; next }
    !n {
      if (!started && ($0 ~ /<<<STATE>>>/ || $0 ~ /^##[[:space:]]/)) started=1
      if (started && $0 !~ /<<<STATE>>>/) print > st
      next
    }
    { print > nx }
  ' st="$STATE.tmp" nx="$NEXT.tmp" <<<"$out"
  [ -s "$STATE.tmp" ] && [ -s "$NEXT.tmp" ] || { rm -f "$STATE.tmp" "$NEXT.tmp"; return 1; }
  head -n 80 "$STATE.tmp" >"$STATE"
  rm -f "$STATE.tmp"
  awk 'NF {gsub(/^[[:space:]]+|[[:space:]]+$/,""); print; exit}' "$NEXT.tmp" >"$NEXT"
  rm -f "$NEXT.tmp"
}

# Without a planner: scaffold if missing, then the gate, then the first unblocked ready ticket, then the first unblocked contract problem.
queue_directive() {
  local t line role cand
  if [ ! -f "mods/$MOD/Cargo.toml" ]; then
    t="$(ready_tickets | awk '$2 == "scaffolder" { print; exit }')"
    if [ -n "$t" ]; then
      echo "scaffolder | $(awk '{print $1}' <<<"$t") | $(cut -d' ' -f3- <<<"$t" | sed 's/^ *//')"
    else
      echo "scaffolder | - | Scaffold mods/$MOD from mods/example_mod's layout (Cargo.toml, src/, native/mixins/$MOD/, content/, tests/)"
    fi
    return
  fi
  if [ "$(gate_verdict)" = fail ]; then
    echo "domain-builder | - | Make make agent-gate MOD=$MOD pass: fix the first failure in target/omp/$MOD/gate.log"
    return
  fi
  while IFS= read -r t; do
    [ -n "$t" ] || continue
    cand="$(awk '{print $2}' <<<"$t") | $(awk '{print $1}' <<<"$t") | $(cut -d' ' -f3- <<<"$t" | sed 's/^ *//')"
    grep -Fqx "$cand" "$BLOCKED_FILE" 2>/dev/null && continue
    echo "$cand"
    return
  done < <(ready_tickets)
  local batch="" batch_n=0 batch_max="${OMP_TEST_BATCH:-5}"
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    role="$(sed -n 's/.*-> \([a-z-]*\)\].*/\1/p' <<<"$line")"
    if [[ " $BUILD_ROLES " == *" $role "* ]]; then
      cand="$role | - | Fix this contract problem: $line"
      grep -Fqx "$cand" "$BLOCKED_FILE" 2>/dev/null && continue
      if [ "$role" = "test-smith" ] && [ "$batch_max" -gt 1 ]; then
        batch="${batch:+$batch ;; }$line"
        batch_n=$((batch_n + 1))
        if [ "$batch_n" -ge "$batch_max" ]; then
          echo "test-smith | - | Fix these $batch_n contract problems: $batch"
          return
        fi
        continue
      fi
      [ "$batch_n" -gt 0 ] && { echo "test-smith | - | Fix these $batch_n contract problems: $batch"; return; }
      echo "$cand"
      return
    fi
  done < <(unblocked_contracts | grep -- '-> ' || true)
  [ "$batch_n" -gt 0 ] && { echo "test-smith | - | Fix these $batch_n contract problems: $batch"; return; }
  echo STOP
}

pick_mod() {
  python3 -I - <<'PY'
import pathlib, sys
sys.path.insert(0, "scripts/fleet")
import tracker

epics = tracker.epics()
canonical = sorted(epics.items(), key=lambda kv: (kv[1]["priority"], kv[1]["created_at"], kv[0]))
scaffolded = [(m, e) for m, e in canonical if m != tracker.CORE and (pathlib.Path("mods") / m).is_dir()]
# 1) in_progress epic with mods/<id> already scaffolded
for m, e in scaffolded:
    if e["status"] == "in_progress":
        print(m)
        raise SystemExit
# 2) any non-closed epic (open or blocked) already in dev under mods/<id>
for m, e in scaffolded:
    if e["status"] != "closed":
        print(m)
        raise SystemExit
# 3) fallback: active or next ready epic in the tracker
print(tracker.active_mod() or tracker.next_mod() or "")
PY
}

parse_directive() {
  local d="$1"
  role="$(cut -d'|' -f1 <<<"$d" | tr -d '[:space:]')"
  if [[ "$d" == *"|"*"|"* ]]; then
    bead="$(cut -d'|' -f2 <<<"$d" | tr -d '[:space:]')"
    task="$(cut -d'|' -f3- <<<"$d" | sed 's/^[[:space:]]*//')"
  else
    bead="-"
    task="$(cut -d'|' -f2- <<<"$d" | sed 's/^[[:space:]]*//')"
  fi
  case "$bead" in
    ""|-|"->"|none|None|NONE|n/a|N/A) bead="-" ;;
  esac
  if [[ "$bead" != "-" && ! "$bead" =~ ^[A-Za-z][A-Za-z0-9_]*-[A-Za-z0-9_-]+$ ]]; then
    bead="-"
  fi
  if [[ "$task" =~ ^(-+\>?[[:space:]]*)?STOP$ ]]; then
    role="STOP"; bead="-"; task=""
  fi
}

OMP_LOCK="$ROOT/target/omp.lock"
LAN_IDLE_MODEL="${OMP_LAN_IDLE_MODEL:-huihui_ai/qwen3-coder-abliterated:30b}"
unload_lan_model() {
  [ -n "$LAN_IDLE_MODEL" ] && command -v ollama >/dev/null 2>&1 || return 0
  ollama stop "$LAN_IDLE_MODEL" >/dev/null 2>&1 || true
}
serve_lan_model() {
  [ -n "$LAN_IDLE_MODEL" ] && command -v curl >/dev/null 2>&1 || return 0
  curl -sS -m 10 http://127.0.0.1:11434/api/generate \
    -H 'Content-Type: application/json' \
    -d "{\"model\":\"$LAN_IDLE_MODEL\",\"keep_alive\":-1}" >/dev/null 2>&1 &
}
cleanup_omp() {
  rm -rf "$OMP_LOCK"
  serve_lan_model
}
acquire_lock() {
  mkdir -p "$ROOT/target"
  if mkdir "$OMP_LOCK" 2>/dev/null; then
    echo "$$" >"$OMP_LOCK/pid"
    trap cleanup_omp EXIT
    unload_lan_model
    return 0
  fi
  local pid=""
  pid="$(cat "$OMP_LOCK/pid" 2>/dev/null || true)"
  if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
    echo "another omp loop is already running (pid $pid); stop it first with: make ompstop" >&2
    exit 1
  fi
  rm -rf "$OMP_LOCK"
  mkdir "$OMP_LOCK"
  echo "$$" >"$OMP_LOCK/pid"
  trap cleanup_omp EXIT
  unload_lan_model
}

# mode: queue (no planner) | orch (local model plans) | m365 (m365 plans, refocuses the local builder)
loop() {
  local mode="$1" planner deadline before after directive role bead task status cc_before cc_after bad
  case "$mode" in
    queue) planner="" ;;
    orch)  planner=local ;;
    m365)  planner=m365 ;;
    *) echo "usage: $0 loop queue|orch|m365 [<mod>]" >&2; exit 2 ;;
  esac
  acquire_lock
  MOD="${2:-}"
  if [ -z "$MOD" ]; then
    MOD="$(pick_mod)"
  fi
  [ -n "$MOD" ] || { echo "no mod in progress or ready in the tracker (pass MOD=<id>)" >&2; exit 2; }
  init_paths
  preflight
  if [ "${OMP_RESET:-0}" = 1 ]; then mod_map >"$STATE"; : >"$JOURNAL"; : >"$BLOCKED_FILE"; rm -f "$OMP_DIR/wiki/log.md" "$OMP_DIR/wiki/notes/"*.md; fi
  [ -f "$STATE" ] || mod_map >"$STATE"
  touch "$BLOCKED_FILE"
  python3 -I scripts/fleet/omp_graph.py init "$MOD" "$OMP_DIR" 2>/dev/null || true

  deadline=$(($(date +%s) + $(seconds_to_stop)))
  if [ ! -f "mods/$MOD/Cargo.toml" ]; then
    log "mods/$MOD not scaffolded yet; starting epic and preparing directory"
    $MAKE -s fleet-start MOD="$MOD" >>"$LOG" 2>&1 || true
    mkdir -p "mods/$MOD"
  fi
  write_omp_jail
  log "=== omp build loop ($mode, $MOD) started $(date), stops at ${STOP_HOUR}:00 ==="
  if [ "${OMP_SKIP_STATIC:-0}" = 1 ]; then
    log "static gate skipped (OMP_SKIP_STATIC=1)"
  elif [ ! -f "mods/$MOD/Cargo.toml" ]; then
    log "static gate skipped (mods/$MOD not scaffolded yet)"
  else
    run_gate
    log "gate: $(gate_verdict), contract problems: $(contract_count)"
  fi

  local prev_directive="" same_count=0 gate_before cycle=0 outcome reason
  while [ "$(date +%s)" -lt "$deadline" ]; do
    cycle=$((cycle + 1))
    if [ ! -f "mods/$MOD/Cargo.toml" ] || [ -z "$planner" ] || { [ "$cycle" -gt 1 ] && [ $(( (cycle - 1) % ${OMP_PLAN_EVERY:-8} )) -ne 0 ] && [ "$(gate_verdict)" = pass ]; }; then
      directive="$(queue_directive)"
    else
      log "--- planner ($planner) ---"
      local plan_out
      plan_out="$(run_planner "$planner" || true)"
      printf '\n%s\n' "$plan_out" >>"$LOG"
      if apply_plan "$plan_out"; then
        directive="$(cat "$NEXT")"
      else
        log "planner output unparseable; falling back to the queue"
        directive="$(queue_directive)"
      fi
    fi
    if [ "$directive" = STOP ]; then
      if [ -n "$planner" ]; then
        directive="$(queue_directive)"
        [ "$directive" = STOP ] && { log "nothing a builder can do is left; stopping"; break; }
        log "planner said STOP while queue still has work; falling back to the queue"
      else
        log "nothing a builder can do is left; stopping"; break
      fi
    fi

    parse_directive "$directive"
    if [ "$role" = STOP ]; then
      if [ -n "$planner" ]; then
        directive="$(queue_directive)"
        [ "$directive" = STOP ] && { log "nothing a builder can do is left; stopping"; break; }
        log "planner said STOP while queue still has work; falling back to the queue"
        parse_directive "$directive"
      else
        log "nothing a builder can do is left; stopping"; break
      fi
    fi
    if [[ " $BUILD_ROLES " != *" $role "* ]] || [ -z "$task" ]; then
      log "directive not a builder's work ($directive); trying the queue instead"
      directive="$(queue_directive)"
      [ "$directive" = STOP ] && { log "nothing a builder can do is left; stopping"; break; }
      parse_directive "$directive"
    fi
    directive="$role | $bead | $task"
    if [ -n "$planner" ] && { grep -Fqx "$directive" "$BLOCKED_FILE" 2>/dev/null || { [ "$directive" = "$prev_directive" ] && [ "$same_count" -ge 2 ]; }; }; then
      log "planner stuck on repeated directive ($directive); blocking it and falling back to the queue"
      grep -Fqx "$directive" "$BLOCKED_FILE" 2>/dev/null || printf '%s\n' "$directive" >>"$BLOCKED_FILE"
      directive="$(queue_directive)"
      [ "$directive" = STOP ] && { log "nothing a builder can do is left; stopping"; break; }
      parse_directive "$directive"
      directive="$role | $bead | $task"
    fi
    printf '%s\n' "$directive" >"$NEXT"
    log "=== build: $directive ==="

    if [ "$bead" != - ]; then
      $MAKE -s fleet-task BEAD="$bead" ROLE="$role" >"$BRIEF" 2>&1 || {
        log "make fleet-task failed for $bead; skipping it this turn"; bead=-; }
    fi

    gate_before="$(gate_verdict)"
    cc_before="$(contract_count)"
    before="$(fingerprint)"
    snapshot_worktree
    run_worker "$role" "$bead" "$task" >>"$LOG" 2>&1 || log "builder timed out or failed"
    after="$(fingerprint)"
    if [ "$before" != "$after" ]; then
      log "HALT: files changed outside mods/$MOD, crates/rekkit_core and target this iteration; left as is, review with git status"
      exit 1
    fi
    bad="$(content_code)"
    if [ -n "$bad" ]; then
      log "HALT: code under mods/$MOD/content (AGENTS.md forbids it): $bad"
      exit 1
    fi

    run_gate
    cc_after="$(contract_count)"
    outcome="KEPT"
    reason="$(grep -m1 '^what:' "$REPORT" 2>/dev/null | sed 's/^what:[[:space:]]*//' || echo "gate=$(gate_verdict) contracts=$cc_before->$cc_after")"
    if ! python3 -I - "mods/$MOD/tests/e2e_actions.json" "planning/mods/$MOD.contract" <<'PY'
import json, pathlib, sys
files = []
p = pathlib.Path(sys.argv[1])
if p.is_file():
    files.append(p)
cdir = pathlib.Path(sys.argv[2])
if cdir.is_dir():
    files.extend(sorted(cdir.glob("*.json")))
for f in files:
    try:
        json.loads(f.read_text(encoding="utf-8"))
    except Exception as e:
        print(f"invalid JSON in {f}: {e}", file=sys.stderr)
        sys.exit(1)
PY
    then
      reason="invalid JSON in e2e_actions.json or planning/mods/$MOD.contract/*.json"
      rollback_worktree
      "$TIMEOUT" 600 $MAKE contract-check MOD="$MOD" >"$CONTRACT_LOG" 2>&1 || true
      echo "$gate_before" >"$GATE_FLAG"
      cc_after="$cc_before"
      outcome="REVERTED"
      log "REVERTED: $reason; rolled back mods/$MOD, crates/rekkit_core and planning/mods/$MOD.contract"
      echo "NOTE: Harness reverted this turn ($reason)." >>"$REPORT"
    elif { [ "$gate_before" = pass ] && [ "$(gate_verdict)" = fail ]; } || [ "$cc_after" -gt "$cc_before" ]; then
      reason="$(grep -E 'error(\[|[: ])|FAILED|panicked' "$GATE_LOG" 2>/dev/null | tail -1 || echo "gate regressed or contract problems increased ($cc_before -> $cc_after)")"
      rollback_worktree
      "$TIMEOUT" 600 $MAKE contract-check MOD="$MOD" >"$CONTRACT_LOG" 2>&1 || true
      echo "$gate_before" >"$GATE_FLAG"
      cc_after="$cc_before"
      outcome="REVERTED"
      log "REVERTED: builder regressed gate or contracts; rolled back mods/$MOD and crates/rekkit_core"
      echo "NOTE: Harness reverted this turn ($reason)." >>"$REPORT"
    elif [ "$(gate_verdict)" = fail ] && [ "$cc_after" -ge "$cc_before" ]; then
      outcome="NO-PROGRESS"
      reason="$(grep -E 'error(\[|[: ])|FAILED|panicked' "$GATE_LOG" 2>/dev/null | tail -1 || echo "$reason")"
    fi
    log "gate: $(gate_verdict), contract problems: $cc_before -> $cc_after ($outcome)"
    python3 -I scripts/fleet/omp_graph.py record "$MOD" "$OMP_DIR" "$outcome" "$directive" "$reason" 2>/dev/null || true
    if [ $((cycle % 5)) -eq 0 ]; then
      python3 -I scripts/fleet/omp_graph.py lint "$MOD" "$OMP_DIR" 2>/dev/null || true
    fi
    if [ "$directive" = "$prev_directive" ] && ! { [ "$gate_before" = fail ] && [ "$(gate_verdict)" = pass ]; } && [ "$cc_after" -ge "$cc_before" ]; then
      same_count=$((same_count + 1))
      if [ "$same_count" -ge 2 ]; then
        grep -Fqx "$directive" "$BLOCKED_FILE" 2>/dev/null || printf '%s\n' "$directive" >>"$BLOCKED_FILE"
      fi
    else
      prev_directive="$directive"
      same_count=1
    fi
    {
      echo "<<<HARNESS>>>"
      echo "gate: $(gate_verdict)"
      echo "contract problems: $cc_before -> $cc_after"
      echo "<<<END>>>"
    } >>"$REPORT"

    if [ "$bead" != - ]; then
      status="$(settle_ticket "$bead" "$role" 2>>"$LOG" || echo error)"
      log "ticket $bead report: $status; filing"
      $MAKE -s fleet-inbox >>"$LOG" 2>&1 || log "make fleet-inbox failed; the report stays in target/fleet/inbox"
    fi

    { echo "### $(date) :: $directive"; sed -n '/<<<REPORT>>>/,/<<<END>>>/p;/<<<HARNESS>>>/,/<<<END>>>/p' "$REPORT" 2>/dev/null; echo; } >>"$JOURNAL"
    [ "${OMP_ONCE:-0}" = 1 ] && { log "OMP_ONCE: stopping after one iteration"; break; }
  done
  log "=== omp build loop finished $(date) ==="
}

case "${1:-}" in
  loop) loop "${2:-}" "${3:-}" ;;
  *) echo "usage: $0 loop queue|orch|m365 [<mod>]" >&2; exit 2 ;;
esac
