#!/usr/bin/env python3
"""The fleet's guards, for any agent tool.

Checks a hook runs:
  shell  a shell command an agent is about to run: no publishing, signing, submodule changes, history
         rewrites or recursive deletes (a human does those). It notices `make fleet-start MOD=<id>`
         (this session conducts that mod) and `make fleet-task BEAD=<id> ROLE=<role>` (this session
         works one bead as that role). A role subagent may not run issuectl at all (it reports instead).
         Token waste (planning/token_audit/fix-plan.md): a role subagent may not sweep folders
         (recursive listings, find, tree), run `git status`, `git log -p` or a bare `git diff`, search
         the decompiled Java or the spec with grep/rg (make java-find, spec-show), use more than 2 lines
         of search context, read the toolchain (scripts/, the Makefile, the people's docs) or repeat a
         `make java-*`/`spec-*` command it already ran. The conductor gets the same as warnings.
  paths  a file an agent is about to write: horizon/ is a read-only submodule, mods/<id>/content/ holds
         data only (no Cargo.toml, no .rs), and the harness's list of accepted warnings is the
         human's. It records what the session wrote.
  read   a file an agent is about to read: nobody reads more than MAX_JAVA_READ lines of a decompiled
         class at once (make java-outline, java-show). Anyone may read the Java; the spec comes first.
         A role subagent also may not read the toolchain, a whole spec or skill (spec-show,
         skill-show), search the Java or the spec with the search tool, glob the whole checkout, or
         read the same lines of an unchanged file twice.
  budget a role subagent stops working (only its notes and report) past TASK_TOKENS of context,
         TASK_BILLED tokens billed (the sum of every turn's context) or TASK_TURNS turns.
  gate   before an agent (or, in Claude Code, a subagent) stops:
           - a role subagent has written its report for every bead it took (target/fleet/inbox/);
           - the conductor of a fleet run has filed every report (`make fleet-inbox`) and its mod is
             finished in the tracker: steps 1-9 done, or the epic blocked with a reason;
           - a Claude Code subagent has formatted the .rs files it wrote with the file tools; only those,
             since another agent's unfinished files are in the same worktree (own_format);
           - any other session outside a fleet run: tests and checks pass for what it wrote.
         In an interactive Claude Code session a conductor may end its turn while a command or subagent of its
         own still runs in the background: the end of it wakes the session (wakes_itself).
         Elsewhere, while a conductor's subagents are still working, the gate waits (up to WAIT_FOR_REPORTS) for
         a report instead of sending it straight back to look for work, and those waits do not count
         as idle. The agent may stop when the user cancels it, after `make fleet-stop`, or after
         MAX_IDLE_STOPS blocked stops in a row with no change in issues/ (a stuck agent).
  prime  the tracker context (tracker.prime_text: the commands) and which mod is this session's: the one it
         already conducts, with its resume page (a compacted conductor carries on); else the mods this person
         holds a claim on (`make claim`), as information; else only what is in progress, which may be
         another person's. Only the first tells the session it conducts. Run at session start and after compaction (Claude Code's SessionStart covers both; agy's
         SessionStart; opencode's plugin puts it in the main session's system prompt and on compaction),
         so no agent loads it itself and role subagents get none of it.

Commands for people and agents:
  claim <id>   what `make fleet-start MOD=<id>` runs first: checks the mod and clears a stop request
  task <bead>  what `make fleet-task BEAD=<id> ROLE=<role>` runs: prints where the report goes
  stop         what `make fleet-stop` runs: this checkout's fleet sessions may stop at their next turn end

Formats: plain (by hand: `make agent-gate`; exit 1 on a failure), agy (.agents/hooks.json: JSON on
stdout), claude (.claude/settings.json: exit 2 with the reason on stderr blocks; Claude Code never runs
the Stop hook when the user interrupts).
"""

from __future__ import annotations

import argparse
import errno
import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
import time
import zlib
from contextlib import contextmanager
from pathlib import Path

try:
    import fcntl
except ImportError:  # Windows
    fcntl = None
    import msvcrt

import tracker

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import version_sync  # noqa: E402 (scripts/, beside this folder)

ROOT = Path(__file__).resolve().parents[2]  # this checkout (a worktree's own files)
MAIN = tracker.MAIN  # the main checkout: every checkout's sessions, so the limit on subagents counts them all
STATE = MAIN / "target" / "agent-gate"
STOP_FILE = tracker.HOME / "target" / "fleet.stop"  # a worktree's run stops, and starts again, by itself
ALLOWED_WARNINGS = "planning/harness-allowed-warnings.txt"
BLOCKED_SHELL = re.compile(
    r"git push|gh release|minisign|git submodule|git reset --hard|--force|rm -rf|horizon[-_]pull|make\s+(?:-[Cf]\s*\S+\s+|-\S+\s+|\w+=\S*\s+)*pull(?![\w-])"
    # Git in the submodule only reads (grep, log, show...); anything else would change it.
    r"|git -C \S*horizon/?\s+(?!(?:grep|log|show|diff|status|rev-parse|ls-files|ls-tree|blame|cat-file|merge-base"
    r"|describe)\b)")
ISSUECTL_CMD = re.compile(r"(?<![\w./-])issuectl(?:\s|$)")
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1[^\n]*\n.*?^\s*\2\s*$", re.S | re.M)
# Commands only the conductor runs: a session resumed after a crash or /clear (fleet-resume) or that
# dispatches tickets conducts the mod as surely as one that ran fleet-start.
# Only where a command starts, all on its line, and only a mod id: a search or a variable that names one of
# these scripts (`grep x dispatch.py 2>/dev/null`) conducts nothing.
_GAP = r"(?:[ \t]|\\\n)+"  # between a command's words: never a plain line end
_VAR = r"\w+=(?:\"[^\"\n]*\"|'[^'\n]*'|[^\s\"']*)" + _GAP
FLEET_START = re.compile(
    r"(?:^|[;&|(`]|\s-c\s+['\"]|\b(?:then|do|else)\s)[ \t]*"
    rf"(?:{_VAR}|(?:time|nohup|exec|env|command){_GAP}|timeout{_GAP}\S+{_GAP})*"
    rf"(?:(?:\w+-|g)?make{_GAP}(?:-C[ \t]*\S+{_GAP}|{_VAR})*fleet-(?:start|resume|dispatch){_GAP}(?:{_VAR})*MOD="
    rf"|(?:['\"]?(?:[^\s'\"]*[/\\])?(?:python[^\s/\\'\"]*|py(?:\.exe)?)['\"]?(?:{_GAP}-\S+)*{_GAP})?"
    rf"['\"]?(?:[^\s'\"]*[/\\])?(?:guard\.py['\"]?{_GAP}claim|(?:resume|dispatch)\.py['\"]?){_GAP})"
    r"['\"]?([a-z][a-z0-9_]*)(?![\w.>/-])", re.M)
FLEET_TASK = re.compile(r"(?:make\s+fleet-task|guard\.py\s+task)\s+(?:BEAD=)?['\"]?([A-Za-z0-9_.-]+)['\"]?"
                        r"(?:\s+(?:ROLE=|--role\s+)['\"]?([a-z-]+))?")
DECOMPILED = "assets/decompiled"
MAX_IDLE_STOPS = 10
MAX_JAVA_READ = 200  # lines of decompiled Java one read may take
SWARM_TOPOLOGY = os.environ.get("REKKIT_SWARM_TOPOLOGY", "").strip().lower()
try:
    _sub_raw = os.environ.get("REKKIT_WORKMAX_MAX_WORKERS") if SWARM_TOPOLOGY == "workmax" else None
    MAX_SUBAGENTS = max(1, int(_sub_raw or os.environ.get("REKKIT_MAX_SUBAGENTS", "2")))
except ValueError:
    MAX_SUBAGENTS = 2  # subagents working tickets at once; override via REKKIT_MAX_SUBAGENTS (e.g. 4 for Haiku swarm)
MULTI_MOD = os.environ.get("REKKIT_MULTI_MOD", "0").strip().lower() in ("1", "true", "yes") or SWARM_TOPOLOGY == "workmax"
WAIT_FOR_REPORTS = 600  # seconds a conductor's turn end waits for running subagents (hook timeout: 900)
LIVE_WINDOW = 15 * 60  # a session with no tool call for this long is gone (died, out of credits, offline)
JOURNAL = tracker.STATE_DIR / "journal.jsonl"  # every session's commands, writes and subagent launches
PROMPTS = tracker.STATE_DIR / "prompts"  # the prompt each bead's subagent was started with
PROGRESS = tracker.STATE_DIR / "progress"  # each bead's progress notes, one line per finished piece
BEAD_ID = re.compile(r"\b[a-z]{2,}-[a-z0-9]{3,}(?:\.\d+)+\b")
# agy's reasons a run ended that the gate must not override (the user, or agy's own limits).
AGY_FINAL = {"USER_CANCELED", "MAX_FORCED_INVOCATIONS", "MAX_TOKEN_BUDGET_EXCEEDED", "ERROR"}
REPORT_SHAPE = ('{"bead": "<id>", "role": "<role>", "status": "done|partial|blocked|failed", "summary": "...", '
                '"files": ["..."], "notes": "...", "follow_ups": [{"title": "...", "type": "bug|feature", "why": "..."}]}')


# ---------------------------------------------------------------- session state

HANDED_OVER = "REKKIT_GUARD_HANDED_OVER"  # set for the guard another checkout's guard started


def session_id(payload: dict) -> str | None:
    """The session, or in Claude Code a subagent of it, the hook was called for."""
    raw = payload.get("agent_id") or payload.get("session_id") or payload.get("conversationId")
    return (re.sub(r"[^A-Za-z0-9_-]", "", str(raw))[:64] or None) if raw else None


LOCK_WAIT = 1.0  # seconds a hook waits for another hook of its session to finish saving, then it goes on
READ_WAIT = 0.1  # seconds to try again on a record that is being written or replaced
RETRY = 0.002


@contextmanager
def record_lock(name: str):
    """Hold the lock of one session's record while it is changed; yields whether it is held. Every session has a
    byte of its own in one file, and the system lets go of it when the process ends, so a killed hook leaves
    nothing behind."""
    fd = os.open(STATE / "records.lock", os.O_RDWR | os.O_CREAT)
    byte = zlib.crc32(name.encode()) % 2**30
    held, end = False, time.monotonic() + LOCK_WAIT
    try:
        while not held:
            try:
                if fcntl:
                    fcntl.lockf(fd, fcntl.LOCK_EX | fcntl.LOCK_NB, 1, byte)
                else:
                    os.lseek(fd, byte, os.SEEK_SET)
                    msvcrt.locking(fd, msvcrt.LK_NBLCK, 1)
                held = True
            except OSError as exc:
                if exc.errno not in (errno.EACCES, errno.EAGAIN) or time.monotonic() >= end:
                    break  # no locks on this disk, or a holder that hangs: go on without
                time.sleep(RETRY)
        yield held
    finally:
        if held and not fcntl:
            os.lseek(fd, byte, os.SEEK_SET)
            msvcrt.locking(fd, msvcrt.LK_UNLCK, 1)
        os.close(fd)


def read_record(path: Path) -> dict | None:
    """A session's record; None when there is none or it is damaged for good. One that is only being written (a
    guard before 2026-12-30 wrote in place) or replaced right now is read again: taken for an empty record, it
    would be saved as one. Raises OSError when it cannot be read."""
    end = time.monotonic() + READ_WAIT
    while True:
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
            return data if isinstance(data, dict) else None
        except FileNotFoundError:
            return None
        except (OSError, ValueError) as exc:
            if time.monotonic() >= end:
                if isinstance(exc, ValueError):
                    return None
                raise
        time.sleep(RETRY)


class Session:
    """What the hooks know about one agent session: its fleet mod or tasks, what it wrote, its stops."""

    def __init__(self, payload: dict):
        self.id = session_id(payload)
        self.path = STATE / f"{self.id}.json" if self.id else None
        try:
            data = read_record(self.path) if self.path else None
        except OSError:
            data = None  # save() reads it again, and writes nothing when it still cannot
        self.load(data or {})

    def load(self, data: dict) -> None:
        self.fleet: str | None = data.get("fleet")
        raw_fleets = data.get("fleets")
        if isinstance(raw_fleets, list):
            self.fleets: list[str] = [str(m) for m in raw_fleets if m]
        else:
            self.fleets = [self.fleet] if self.fleet else []
        self.tasks: list[str] = data.get("tasks", [])
        self.role: str | None = data.get("role")
        self.touched: set[str] = set(data.get("touched", []))
        self.wrote: set[str] = set(data.get("wrote", []))  # a subagent's own .rs files, full paths
        self.idle_stops: int = data.get("idle_stops", 0)
        self.progress: str = data.get("progress", "")
        self.last_seen: float = data.get("last_seen", 0)
        self.reads: dict[str, float] = data.get("reads", {})  # "path|start|end" -> the file's mtime then
        self.runs: list[str] = data.get("runs", [])  # read-only make commands already run (java-*, spec-*)
        self.context: int = data.get("context", 0)  # its context at the last hook call
        self.usage: dict = data.get("usage", {})  # where the transcript was summed up to, and the sums
        self.loaded: dict = json.loads(json.dumps(self.record()))  # what save() compares with, a copy

    @property
    def who(self) -> str:
        return "conductor" if self.fleet else self.role or ("subagent" if self.tasks else "agent")

    def seen(self) -> None:
        """Every hook call marks the session alive (a dead one stops being counted as running)."""
        if self.id:
            self.last_seen = time.time()
            self.save()

    def record(self) -> dict:
        return {"fleet": self.fleet, "fleets": self.fleets, "tasks": self.tasks, "role": self.role,
                "checkout": str(ROOT), "touched": sorted(self.touched), "wrote": sorted(self.wrote),
                "idle_stops": self.idle_stops, "progress": self.progress, "last_seen": self.last_seen,
                "reads": self.reads, "runs": self.runs[-200:], "context": self.context, "usage": self.usage}

    def merged(self, now: dict) -> dict:
        """The record as it is on disk now, with what this process changed since it read it: added to and taken
        from the lists, set anew in the rest. Another hook's changes in between stay."""
        mine, was = self.record(), self.loaded
        out = {**mine, **now, "checkout": mine["checkout"]}
        for key, value in mine.items():
            old = was[key]
            if value == old:
                continue
            if key == "reads":
                out[key] = {k: v for k, v in out[key].items() if k in value or k not in old}
                out[key].update({k: v for k, v in value.items() if old.get(k) != v})
            elif key in ("tasks", "runs", "touched", "wrote") or (key == "fleets" and MULTI_MOD):
                kept = [x for x in out[key] if x in value or x not in old]
                out[key] = kept + [x for x in value if x not in old and x not in kept]
            else:
                out[key] = value
        out["touched"], out["wrote"], out["runs"] = sorted(out["touched"]), sorted(out["wrote"]), out["runs"][-200:]
        if out["fleet"]:  # a conductor is never a role subagent, also when it took a bead at the same moment
            out["tasks"], out["role"] = [], None
        return out

    def save(self) -> None:
        if not self.path:
            return
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            with record_lock(self.id) as held:
                now = read_record(self.path)
                data = self.merged(self.loaded if now is None else now)
                new = self.path.with_suffix(".tmp" if held else f".{os.getpid()}.tmp")
                new.write_text(json.dumps(data), encoding="utf-8")
                end = time.monotonic() + READ_WAIT
                while True:
                    try:
                        os.replace(new, self.path)
                        break
                    except PermissionError:  # Windows, while someone reads the old one
                        if time.monotonic() >= end:  # always someone: in place, and read_record waits for the end
                            self.path.write_text(json.dumps(data), encoding="utf-8")
                            new.unlink(missing_ok=True)
                            break
                        time.sleep(RETRY)
        except OSError as exc:  # never an error of the hook: its refusal would be lost with it
            print(f"Rekkit guard: this session's record was not saved ({exc}).", file=sys.stderr)
            return
        self.load(data)


def journal(session: Session, kind: str, text: str) -> None:
    """One line of the fleet journal: what `make fleet-resume` rebuilds a dead session's work from."""
    if not session.id:
        return
    JOURNAL.parent.mkdir(parents=True, exist_ok=True)
    entry = {"t": time.strftime("%Y-%m-%dT%H:%M:%S"), "s": session.id, "who": session.who,
             "fleet": session.fleet, "tasks": session.tasks, "kind": kind, "text": text[:300]}
    with JOURNAL.open("a", encoding="utf-8") as f:
        f.write(json.dumps(entry) + "\n")


# ---------------------------------------------------------------- payloads

def read_payload() -> dict:
    if sys.stdin.isatty():
        return {}
    try:
        # Windows decodes stdin with the ANSI code page; the tools send UTF-8.
        data = json.loads(sys.stdin.buffer.read().decode("utf-8", errors="replace") or "{}")
    except ValueError:
        return {}
    return data if isinstance(data, dict) else {}


def tool_input(payload: dict) -> object:
    # Claude Code: tool_input; agy: toolCall.args; older payloads: the arguments themselves.
    if "tool_input" in payload:
        return payload["tool_input"]
    if isinstance(payload.get("toolCall"), dict):
        return payload["toolCall"].get("args", {})
    return payload


def strings_named(node: object, want) -> list[str]:
    found = []
    if isinstance(node, dict):
        for key, value in node.items():
            if isinstance(value, str) and want(key.lower()):
                found.append(value)
            else:
                found += strings_named(value, want)
    elif isinstance(node, list):
        for item in node:
            found += strings_named(item, want)
    return found


def full_paths(payload: dict) -> list[Path]:
    """Paths the tool call names, in full."""
    return [(ROOT / value).resolve() for value in
            strings_named(tool_input(payload), lambda k: "path" in k or k in ("file", "target", "targetfile"))]


def repo_paths(payload: dict) -> list[str]:
    """Paths the tool call names, relative to the checkout, for those inside it."""
    out = []
    for path in full_paths(payload):
        full = path.as_posix()
        for base in {ROOT.as_posix(), MAIN.as_posix()}:
            # macOS and Windows volumes are usually case-insensitive, so compare prefixes that way.
            if full.lower() == base.lower():
                out.append("")
            elif full.lower().startswith(base.lower() + "/"):
                out.append(full[len(base) + 1:])
    return out


def owner(rel: str) -> str | None:
    """mods/<id> or crates/<name> for a path inside one."""
    parts = rel.split("/")
    return "/".join(parts[:2]) if len(parts) >= 3 and parts[0] in ("mods", "crates") else None


# ---------------------------------------------------------------- shell, paths, read

# A role subagent's context budget; past it, it reports and a fresh agent goes on. A model with a large window
# can have more (.agents/at-scale.md).
TASK_TOKENS = int(os.environ.get("REKKIT_TASK_TOKENS") or 200_000)
# What a run costs is every turn's whole context added up, not its peak (planning/token_audit/
# performance.md: a "200k" ticket billed 1.5M over 46 turns). So a subagent also wraps up past these.
TASK_BILLED = int(os.environ.get("REKKIT_TASK_BILLED") or 500_000)
TASK_TURNS = int(os.environ.get("REKKIT_TASK_TURNS") or 60)  # model calls; context (TASK_TOKENS) is what bloats
WORKMAX_WORKER_TOKENS = int(os.environ.get("REKKIT_WORKMAX_WORKER_TOKENS") or 240_000)
WORKMAX_WORKER_BILLED = int(os.environ.get("REKKIT_WORKMAX_WORKER_BILLED") or 1_200_000)
WORKMAX_WORKER_TURNS = int(os.environ.get("REKKIT_WORKMAX_WORKER_TURNS") or 60)
WORKMAX_LEAF_TOKENS = int(os.environ.get("REKKIT_WORKMAX_LEAF_TOKENS") or 190_000)
WORKMAX_LEAF_TURNS = int(os.environ.get("REKKIT_WORKMAX_LEAF_TURNS") or 35)
SLEEP_POLL = re.compile(
    r"(?:^|[;&|]\s*)sleep\s+\d+(?:\s*(?:&&|;)\s*(?:ps|pgrep|tasklist|tail|head|wc|ls|cat|Get-Process)\b|\s*$)"
    r"|\bwhile\b[^;\n]*\bsleep\s+\d+",
    re.I | re.M,
)
DETACHED_CHAIN = re.compile(
    r"(?:^|[;&|(\n]\s*)(?:setsid|nohup)\b"
    r"|\btmp[/\\]qa[/\\][^\s'\"]*_chain\.sh\b",
    re.I | re.M,
)
# What a subagent over budget may still do: write its progress notes and its report.
WRAP_UP = re.compile(r"target/fleet/(?:inbox|progress)/")


def transcripts(payload: dict) -> list[Path]:
    """The session's own transcript: agy's brain log, or Claude Code's JSONL (a subagent's own file under
    <session>/subagents/)."""
    candidates = []
    if conv := payload.get("conversationId"):
        candidates.append(Path.home() / ".gemini" / "antigravity-cli" / "brain" / str(conv) / ".system_generated"
                          / "logs" / "transcript_full.jsonl")
    if payload.get("agent_transcript_path"):
        candidates.append(Path(payload["agent_transcript_path"]))
    if tp := payload.get("transcript_path"):
        if payload.get("agent_id"):
            candidates.append(Path(tp).with_suffix("") / "subagents" / f"agent-{payload['agent_id']}.jsonl")
        else:
            candidates.append(Path(tp))
    return candidates


CACHE_READ_WEIGHT = 0.1  # a cached input token costs about a tenth of a fresh one (Anthropic and Gemini)


def billed_tokens(fresh: int, cached: int) -> int:
    """What a model call costs, in fresh-input tokens: cached reads count at CACHE_READ_WEIGHT. Counting
    them in full stopped lean agents (50k of context) after 20 calls and made the fleet re-brief them."""
    return fresh + int(cached * CACHE_READ_WEIGHT)


def turn_usage(row: dict) -> tuple[str | None, int, int] | None:
    """(the model call's id, its whole context: fresh plus cache, what it billed) for a transcript row that
    is one, else None. Claude Code writes one row per content block of a reply, all with the same id."""
    if "input_tokens" in row:  # agy: one row a turn
        fresh, cached = int(row.get("input_tokens") or 0), int(row.get("cache_read_tokens") or 0)
        return None, fresh + cached, billed_tokens(fresh, cached)
    msg = row.get("message") if isinstance(row.get("message"), dict) else None
    usage = (msg or {}).get("usage")
    if usage:
        fresh = int(usage.get("input_tokens") or 0) + int(usage.get("cache_creation_input_tokens") or 0)
        cached = int(usage.get("cache_read_input_tokens") or 0)
        return msg.get("id"), fresh + cached, billed_tokens(fresh, cached)
    return None


def billed_so_far(payload: dict, session: "Session") -> tuple[int, int] | None:
    """(tokens billed: every turn's context added up, turns) for the session, read on from where the last
    hook call stopped (the sums are kept in the session's state)."""
    for path in transcripts(payload):
        try:
            size = path.stat().st_size
        except OSError:
            continue
        u = session.usage if session.usage.get("path") == str(path) else {"path": str(path), "offset": 0,
                                                                          "billed": 0, "turns": 0, "last": None}
        if size < u["offset"]:  # a new or rewritten transcript
            u = {"path": str(path), "offset": 0, "billed": 0, "turns": 0, "last": None}
        try:
            with path.open("rb") as f:
                f.seek(u["offset"])
                chunk = f.read()
        except OSError:
            continue
        end = chunk.rfind(b"\n") + 1  # only whole lines; the rest is read next time
        for line in chunk[:end].decode("utf-8", "replace").splitlines():
            try:
                row = json.loads(line)
            except ValueError:
                continue
            got = turn_usage(row) if isinstance(row, dict) else None
            if not got:
                continue
            mid, _, tokens = got
            if mid is not None and mid == u["last"]:
                continue
            u["last"] = mid
            u["billed"] += tokens
            u["turns"] += 1
        u["offset"] += end
        session.usage = u
        session.save()
        return u["billed"], u["turns"]
    return None


def context_tokens(payload: dict) -> int | None:
    """The session's context now (prompt plus cache), from its own transcript."""
    for path in transcripts(payload):
        try:
            with path.open("rb") as f:
                f.seek(max(0, path.stat().st_size - 400_000))
                lines = f.read().decode("utf-8", "replace").splitlines()
        except OSError:
            continue
        for line in reversed(lines):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            got = turn_usage(row) if isinstance(row, dict) else None
            if got:
                return got[1]
    return None


def forget_if_compacted(payload: dict, session: "Session") -> None:
    """A context that suddenly shrank was compacted: what the session read is no longer in it, so it may read it
    again. Claude Code compacts a subagent without any hook of its own to say so."""
    if not (session.tasks or session.fleet) or not (now := context_tokens(payload)):
        return
    if session.context > 100_000 and now < session.context * 0.6:
        session.reads, session.runs = {}, []
    if now != session.context:
        session.context = now
        session.save()


def over_budget(payload: dict, session: "Session", text: str) -> str | None:
    """A role subagent (or any workmax/workit subagent, even without `make fleet-task`) past its context,
    billed-token, or turn cap may only wrap up: notes, then report/return."""
    forget_if_compacted(payload, session)
    is_swarm_sub = SWARM_TOPOLOGY in ("workmax", "workit") and bool(payload.get("agent_id")) and not session.fleet
    if (not session.tasks and not is_swarm_sub) or session.fleet or WRAP_UP.search(text):
        return None
    if is_swarm_sub and not session.tasks:
        agent_type = str(payload.get("agent_type") or session.role or "").strip().lower()
        is_leaf = agent_type in ("sonnet-worker", "haiku-worker") or SWARM_TOPOLOGY == "workit"
        tok_cap = WORKMAX_LEAF_TOKENS if is_leaf else WORKMAX_WORKER_TOKENS
        turn_cap = WORKMAX_LEAF_TURNS if is_leaf else WORKMAX_WORKER_TURNS
        billed_cap = TASK_BILLED if is_leaf else WORKMAX_WORKER_BILLED
    else:
        tok_cap, turn_cap, billed_cap = TASK_TOKENS, TASK_TURNS, TASK_BILLED
    why = None
    used = context_tokens(payload)
    if used is not None and used > tok_cap:
        why = f"{used:,} tokens of context, of {tok_cap:,}"
    elif (sums := billed_so_far(payload, session)) is not None:
        billed, turns = sums
        if billed > billed_cap:
            why = f"{billed:,} tokens billed over {turns} turns, of {billed_cap:,}"
        elif turns > turn_cap:
            why = f"{turns} turns, of {turn_cap}"
    if not why:
        return None
    if session.tasks:
        task_list = ", ".join(session.tasks)
        return (f"Token budget reached ({why}): stop working now. Append what you finished to "
                f"target/fleet/progress/<bead>.md, then write your report for {task_list} with status partial, "
                "listing exactly what is left; the conductor gives the rest to a fresh agent or splits the ticket.")
    return (f"Workmax subagent budget reached ({why}): stop working now and return a concise handoff summary "
            "(done, files touched, exact next step) so the orchestrator spawns a fresh worker instead of bloating context.")


# ---------------------------------------------------------------- token waste (fix-plan A1-A3)

# A command between separators: what each pattern below looks at.
SEG = r"[^|;&\n]*"
SWEEPS = [
    (re.compile(rf"(?<![\w-])(?:Get-ChildItem|gci|ls|dir)\b{SEG}\s(?:-Recurse\b|-r\b|-\w*R\w*\b|/s\b)", re.I),
     "recursive listings"),
    (re.compile(r"(?<![\w-])find\s+(?!.*-maxdepth\s+1\b)[^|;&\n]*"), "find over a folder tree"),
    (re.compile(r"(?<![\w-])tree(?:\s|$)"), "tree"),
    (re.compile(r"\bgit\s+status\b"), "git status"),
    (re.compile(rf"\bgit\s+log\b{SEG}\s(?:-p\b|--patch\b)"), "git log -p"),
    (re.compile(r"\bgit\s+diff\b(?![^|;&\n]*(?:\s--\s|\s--stat\b|\s--name-only\b|\s--name-status\b))"),
     "a git diff with no path (`git diff --stat`, or `git diff -- <path>`)"),
]
SEARCH_VERB = r"(?<![\w-])(?:rg|grep|egrep|findstr|Select-String|sls)\b"
SEARCHES = [
    (re.compile(rf"{SEARCH_VERB}{SEG}assets[/\\]decompiled", re.I),
     "searching the decompiled Java: use `make java-find DIR=<decompiled> TEXT=<name>` "
     "(or java-outline GREP=<name>)"),
    (re.compile(rf"{SEARCH_VERB}{SEG}planning[/\\]mods[/\\][\w-]+\.md", re.I),
     "searching the spec: use `make spec-toc MOD=<id>`, then `make spec-show MOD=<id> SECTION=\"<heading>\"`"),
]
WIDE_CONTEXT = re.compile(rf"{SEARCH_VERB}{SEG}(?:\s-[CAB]\s*(\d+)|\s--context[= ](\d+)|\s-Context\s+(\d+))", re.I)
TOOLCHAIN_PATH = r"(?:scripts[/\\]|Makefile\b|\.agents[/\\](?:fleet-plan|reference)\.md)"
TOOLCHAIN_SHELL = re.compile(
    rf"(?<![\w-])(?:cat|type|Get-Content|gc|head|tail|less|more|sed|awk|rg|grep|Select-String|sls|findstr)\b{SEG}"
    rf"{TOOLCHAIN_PATH}|\bgit\s+(?:log|show|blame|diff)\b{SEG}{TOOLCHAIN_PATH}", re.I)
# Read-only commands whose output does not change during a run: running one twice only pays for it twice.
ONCE = re.compile(r"\bmake\s+(?:java-outline|java-show|java-find|spec-toc|spec-show|skill-toc|skill-show|"
                  r"conductor-step|fleet-context)\b[^|;&\n]*")
HOW_TO = ("`make help` lists every command and `<script> --help` explains one; the formats are in "
          "`make fleet-tickets SCHEMA=1` and `make contract-check SCHEMA=1`")


def waste(text: str, session: "Session") -> str | None:
    """Why this command wastes tokens (fix-plan A1-A3), or None."""
    for pattern, what in SWEEPS:
        if what.startswith(("git status", "a git diff")) and session.role == "release-clerk":
            continue  # it commits: what changed is its job
        if pattern.search(text):
            return (f"Refused ({what}): its output is paid on every later turn. `make fleet-task` (your brief) and "
                    "`make fleet-context MOD=<id>` say where things are; list one folder with `ls <dir>`.")
    for pattern, what in SEARCHES:
        if pattern.search(text):
            return f"Refused ({what})."
    if (m := WIDE_CONTEXT.search(text)) and int(next(g for g in m.groups() if g)) > 2:
        return "At most 2 lines of search context (-C 2): wider context fills your context for the whole run."
    if TOOLCHAIN_SHELL.search(text):
        return f"Do not read the toolchain to learn how it works: {HOW_TO}."
    for m in ONCE.finditer(text):
        cmd = " ".join(m.group(0).split())
        if cmd in session.runs:
            return (f"You already ran `{cmd}` in this session and its output has not changed: it is still in your "
                    "context above.")
    return None


def remember_runs(text: str, session: "Session") -> None:
    found = [" ".join(m.group(0).split()) for m in ONCE.finditer(text)]
    if found:
        session.runs += [c for c in found if c not in session.runs]
        session.save()


SPEC_FILE = re.compile(r"^planning/mods/[\w-]+\.md$")
SKILL_FILE = re.compile(r"^\.(?:agents|claude)/skills/[\w-]+/SKILL\.md$")
TOOLCHAIN_FILE = re.compile(r"^(?:scripts/|Makefile$|\.agents/(?:fleet-plan|reference)\.md$)")
WHOLE_READ_LINES = 60  # a spec or skill longer than this is read by section


def read_range(args: object) -> tuple[int | None, int | None]:
    if not isinstance(args, dict):
        return None, None
    start = args.get("StartLine") or args.get("offset")
    end = args.get("EndLine") or ((start or 0) + args["limit"] if args.get("limit") else None)
    return start, end


def tool_name(payload: dict) -> str:
    call = payload.get("toolCall") if isinstance(payload.get("toolCall"), dict) else {}
    return str(payload.get("tool_name") or call.get("name") or call.get("toolName") or "")


def read_waste(payload: dict, paths: list[str], session: "Session") -> str | None:
    """Why this read or search wastes tokens (fix-plan A2-A3), or None."""
    tool = tool_name(payload).lower()
    args = tool_input(payload)
    searching = any(t in tool for t in ("grep", "search"))
    globbing = any(t in tool for t in ("glob", "find_by_name"))
    for rel in paths:
        if TOOLCHAIN_FILE.match(rel):
            return f"Do not read {rel} to learn how a command works: {HOW_TO}."
        if searching and rel.startswith(DECOMPILED):
            return "Search the decompiled Java with `make java-find DIR=<decompiled> TEXT=<name>`, not the search tool."
        if searching and SPEC_FILE.match(rel):
            return "Find a spec section with `make spec-toc MOD=<id>`, then `make spec-show MOD=<id> SECTION=\"...\"`."
    if globbing and (not paths or paths == [""]) and "**" in json.dumps(args):
        return ("No glob over the whole checkout: your brief (`make fleet-task`) and `make fleet-context MOD=<id>` "
                "say where things are; glob inside one folder.")
    if searching or globbing:
        return None
    start, end = read_range(args)
    for rel in paths:
        full = ROOT / rel
        if not full.is_file():
            continue
        whole = not start and not end
        if whole and (SPEC_FILE.match(rel) or SKILL_FILE.match(rel)):
            n = full.read_text(encoding="utf-8", errors="replace").count("\n")
            if n > WHOLE_READ_LINES:
                if SPEC_FILE.match(rel):
                    mod = Path(rel).stem
                    return (f"{rel} has {n} lines: read the sections you need, `make spec-toc MOD={mod}` then "
                            f"`make spec-show MOD={mod} SECTION=\"<heading>\"`.")
                skill = Path(rel).parent.name
                return (f"{rel} has {n} lines: your brief has the sections your ticket needs; for another, "
                        f"`make skill-toc SKILL={skill}` then `make skill-show SKILL={skill} SECTION=\"<heading>\"`.")
        key = f"{rel}|{start or ''}|{end or ''}"
        mtime = full.stat().st_mtime
        if session.reads.get(key) == mtime:
            return (f"You already read {rel}{f' lines {start}-{end}' if start or end else ''} and it has not changed "
                    "since: it is still in your context above.")
    return None


def remember_reads(payload: dict, paths: list[str], session: "Session") -> None:
    tool = tool_name(payload).lower()
    if any(t in tool for t in ("grep", "search", "glob", "find_by_name", "list")):
        return
    start, end = read_range(tool_input(payload))
    changed = False
    for rel in paths:
        full = ROOT / rel
        if full.is_file():
            session.reads[f"{rel}|{start or ''}|{end or ''}"] = full.stat().st_mtime
            changed = True
    if changed:
        session.save()


WARNINGS: list[str] = []  # for the conductor: the same advice, not a refusal (it may need to look around)


def tracker_text_removed(text: str) -> str:
    """The command with the quoted arguments of `issuectl` calls emptied: a comment, title or reason that
    quotes "--force" or "git push" is text for the tracker, not a command. Quotes that run something
    ($(...) or backticks) stay."""
    out, i, words, word = [], 0, [], ""
    while i < len(text):
        c = text[i]
        if c in "\"'":
            end = i + 1
            while end < len(text) and text[end] != c:
                end += 2 if c == '"' and text[end] == "\\" else 1
            quoted = text[i:end + 1]
            runs = c == '"' and ("$(" in quoted or "`" in quoted)
            command = (words + [word])[0] if (words or word) else ""
            out.append(c + c if command == "issuectl" and not runs else quoted)
            word += "q"
            i = end + 1
            continue
        if c in ";&|\n":
            words, word = [], ""
        elif c.isspace():
            if word:
                words.append(word)
            word = ""
        else:
            word += c
        out.append(c)
        i += 1
    return "".join(out)


def mod_named(name: str) -> str | None:
    """The mod's id now (a rename moves it), None when there is no such mod. A tracker that cannot answer does
    not free a conductor."""
    try:
        return tracker.current_name(name)
    except tracker.TrackerError:
        return name


def check_shell(payload: dict) -> str | None:
    commands = strings_named(tool_input(payload), lambda k: k in ("command", "commandline", "cmd"))
    # A heredoc's body is text being written, not commands being run.
    text = HEREDOC.sub("", "\n".join(commands)) if commands else json.dumps(payload)
    if BLOCKED_SHELL.search(tracker_text_removed(text) if commands else text):
        return ("Blocked by the Rekkit fleet guard: pushing, releasing, signing, submodule changes, "
                "history rewrites and recursive deletes are for the human. Ask them to run it.")
    session = Session(payload)
    if (m := FLEET_START.search(text)) and (mod := mod_named(m.group(1))):
        if session.fleet != mod:
            session.fleet, session.idle_stops, session.progress = mod, 0, ""
        session.fleets = list(dict.fromkeys([*session.fleets, mod])) if MULTI_MOD else [mod]
        # A conductor is never a role subagent: drop a bead it took by looking at a brief.
        session.tasks, session.role = [], None
        session.save()
    elif (taken := FLEET_TASK.findall(text)) and not session.fleet and not flat_mode():
        # A conductor that runs `make fleet-task` is only reading the brief; a subagent takes the bead, and each
        # of them when one command fetches several.
        for bead, role in taken:
            if bead not in session.tasks:
                session.tasks.append(bead)
            session.role = role or session.role
        session.save()
    if budget := over_budget(payload, session, text):
        return budget
    if SWARM_TOPOLOGY in ("workmax", "workit") and DETACHED_CHAIN.search(tracker_text_removed(text) if commands else text):
        return ("Refused (detached setsid/nohup or tmp/qa/*_chain.sh background chain): detached build chains "
                "pile up on the single horizon build lock, stall every other mod, and freeze mods/<id>/ behind "
                "stacked scratch apply scripts. Edit mods/<id>/ directly and run `scripts/qa/native_build.sh`, "
                "`scripts/qa/run_part.py`, or `scripts/qa/suite.sh` in the foreground (OS locks serialize safely).")
    if SWARM_TOPOLOGY in ("workmax", "workit") and payload.get("agent_id") and not session.fleet and SLEEP_POLL.search(text):
        return ("Refused (sleep/ps/tail polling loop wastes worker turns): run `scripts/qa/native_build.sh`, "
                "`scripts/qa/try.py`, `scripts/qa/run_part.py`, or `python scripts/checkout.py build|quiet -- ...` "
                "directly in the foreground — OS file locks queue builds and games automatically with 0 extra turns.")
    # A session that conducts keeps the conductor's rights even if a subagent shares its id.
    if session.tasks and not session.fleet and ISSUECTL_CMD.search(text):
        return ("Role subagents do not use the issue tracker (not even to read or for --help): your bead and what it needs "
                f"are in your prompt. Put anything for the tracker in your report (follow_ups, notes): {INBOX_HINT}")
    if session.tasks or session.fleet:
        plain = tracker_text_removed(text) if commands else text
        if why := waste(plain, session):
            if session.tasks and not session.fleet:
                return why
            WARNINGS.append(why)
        remember_runs(plain, session)
    journal(session, "run", text.strip())
    return None


def earlier_work(bead: str, limit: int = 40) -> str:
    """What earlier sessions did on a bead: its progress notes and the files they wrote."""
    out = []
    lines = [ln for state in reversed(tracker.STATE_DIRS) if (notes := state / "progress" / f"{bead}.md").is_file()
             for ln in notes.read_text(encoding="utf-8", errors="replace").splitlines() if ln.strip()]
    if lines:
        out += ["Progress notes:"] + [f"  {ln}" for ln in lines[-limit:]]
    files: dict[str, str] = {}
    for journal_file in (f for state in reversed(tracker.STATE_DIRS) if (f := state / JOURNAL.name).is_file()):
        for line in journal_file.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("kind") == "write" and bead in (e.get("tasks") or []):
                files[e["text"]] = e["t"]
    if files:
        out += ["Files written (last write):"] + [f"  {t}  {f}" for f, t in sorted(files.items(), key=lambda x: x[1])[-limit:]]
    return "\n".join(out)


def flat_mode() -> bool:
    """Flat mode: the session does every role itself, so a `make fleet-task` makes it no role subagent."""
    import flat
    return flat.is_flat()


def check_spawn(payload: dict) -> str | None:
    """A subagent is being started (denied in flat mode, scripts/fleet/flat.py): keep its prompt under each bead it names, for a restart after a crash."""
    import flat
    if flat.is_flat():
        return flat.HOW
    args = tool_input(payload)
    if not isinstance(args, dict):
        return None
    prompt = args.get("Prompt") or args.get("prompt") or ""
    role = args.get("TypeName") or args.get("subagent_type") or args.get("Role") or "subagent"
    if SWARM_TOPOLOGY == "workmax":
        want = "sonnet-worker" if payload.get("agent_id") else "opus-worker"
        if str(role).strip().lower() != want:
            if payload.get("agent_id"):
                return ("workmax tier guard: opus-worker subagents may only spawn subagent_type='sonnet-worker' "
                        "(up to 2 concurrent Sonnet leaf workers; sonnet-worker cannot spawn grandchildren).")
            return ("workmax tier guard: the Fable 5.2 root orchestrator may only spawn subagent_type='opus-worker' "
                    "(up to 3 concurrent Opus workers; each opus-worker spawns its own sonnet-worker leaves).")
        if not payload.get("agent_id") and str(args.get("run_in_background", "")).strip().lower() == "false":
            return ("workmax guard: do not set run_in_background=false on opus-worker Agent calls so all 3 slots "
                    "run as an event-driven sliding window instead of a synchronized foreground wave.")
    elif SWARM_TOPOLOGY == "workit":
        if payload.get("agent_id"):
            return "workit tier guard: haiku-worker subagents are leaf workers and may not spawn nested subagents."
        if str(role).strip().lower() != "haiku-worker":
            return (f"workit tier guard: spawn subagent_type='haiku-worker' (up to {MAX_SUBAGENTS} parallel "
                    "Haiku leaf workers capped at 35 turns / 190k context).")
        if str(args.get("run_in_background", "")).strip().lower() == "false":
            return (f"workit guard: do not set run_in_background=false on haiku-worker calls so all {MAX_SUBAGENTS} slots "
                    "run as an event-driven sliding window instead of a synchronized foreground wave.")
    session = Session(payload)
    found = sorted(set(BEAD_ID.findall(prompt)))
    busy = [b for b in running_tasks() if b not in found]
    if found and len(busy) >= MAX_SUBAGENTS:
        return (f"{len(busy)} subagents are already working ({', '.join(busy)}); at most {MAX_SUBAGENTS} at once. "
                "End your turn: the stop hook waits for a report. File it (`make fleet-inbox`), then start the next.")
    PROMPTS.mkdir(parents=True, exist_ok=True)
    for bead in found:
        (PROMPTS / f"{bead}.md").write_text(f"<!-- role: {role}; started {time.strftime('%Y-%m-%dT%H:%M:%S')} -->\n"
                                            f"{prompt}\n", encoding="utf-8")
    journal(session, "spawn", f"{role} on {', '.join(found) or 'no bead'}")
    return None


def check_paths(payload: dict) -> str | None:
    if budget := over_budget(payload, Session(payload), " ".join(repo_paths(payload))):
        return budget
    units = set()
    for rel in repo_paths(payload):
        if rel == "horizon" or rel.startswith("horizon/"):
            return "horizon/ is read-only. File the gap as a bug labelled horizon (via your report)."
        if re.match(r"mods/[^/]+/content/", rel) and (rel.endswith("Cargo.toml") or rel.endswith(".rs")):
            return "No Cargo.toml or .rs files under mods/<id>/content/."
        if rel == ALLOWED_WARNINGS:
            return f"{ALLOWED_WARNINGS} is changed only by a person. Report the warning instead."
        if unit := owner(rel):
            units.add(unit)
    session = Session(payload)
    rust = {p.as_posix() for p in full_paths(payload) if p.suffix == ".rs"
            and (p.is_relative_to(ROOT) or p.is_relative_to(MAIN))} if payload.get("agent_id") else set()
    if session.id and not (units <= session.touched and rust <= session.wrote):
        session.touched |= units
        session.wrote |= rust
        session.save()
    for rel in repo_paths(payload):
        journal(session, "write", rel)
    return None


BIG_READ_LINES = 400  # lines of one file a single read may take (a 1,700-line file is ~25k tokens of context)
IMAGE_EXTS = {".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".ico", ".svg"}


def big_read(payload: dict, paths: list[str]) -> str | None:
    """A read that pulls hundreds of lines of one file into the context, where it stays for every later
    turn (and a local model runs out of GPU memory): refused for every agent, with how to find the part."""
    tool_name = str(payload.get("tool_name") or payload.get("tool") or "").lower()
    if any(k in tool_name for k in ("grep", "glob", "find")):
        return None
    args = tool_input(payload)
    if not isinstance(args, dict):
        return None
    start, end = read_range(args)
    candidates = list(paths)
    for raw in strings_named(args, lambda k: k in ("path", "file_path", "filepath", "file", "absolutepath", "targetfile")):
        m = re.match(r"(.+?):(\d+)(?:-(\d+))?$", raw)  # omp's "file:1-1887"
        if m:
            rel = os.path.relpath(m.group(1), ROOT) if os.path.isabs(m.group(1)) else m.group(1)
            candidates.append(rel)
            start, end = int(m.group(2)), int(m.group(3)) if m.group(3) else None
    for rel in candidates:
        full = ROOT / rel
        if not full.is_file() or full.suffix.lower() in IMAGE_EXTS or SPEC_FILE.match(rel) or SKILL_FILE.match(rel) or rel.startswith(DECOMPILED):
            continue
        try:
            n = full.read_text(encoding="utf-8", errors="replace").count("\n") + 1
        except OSError:
            continue
        first, last = int(start or 1), int(end or n)
        if min(last, n) - first + 1 > BIG_READ_LINES:
            hint = (f"`grep -n \"^pub \\|^    pub fn\\|^impl\\|^mod \" {rel}` for its map" if rel.endswith(".rs")
                    else f"`grep -n \"<name>\" {rel}`")
            return (f"{rel} has {n} lines: do not read {min(last, n) - first + 1} of them at once (they stay in your "
                    f"context for every later turn). Find what you need first ({hint}, or grep the name you are "
                    f"after), then read at most {BIG_READ_LINES} lines around it (offset/limit, or {rel}:<from>-<to>).")
    return None


def check_read(payload: dict) -> str | None:
    session = Session(payload)
    paths = repo_paths(payload)
    if budget := over_budget(payload, session, " ".join(paths)):
        return budget
    if why := whole_java_read(payload, paths):
        return why
    if why := big_read(payload, paths):
        return why
    if session.tasks or session.fleet:
        if why := read_waste(payload, paths, session):
            if session.tasks and not session.fleet:
                return why
            WARNINGS.append(why)
        remember_reads(payload, paths, session)
    return None


def whole_java_read(payload: dict, paths: list[str]) -> str | None:
    """Whole decompiled classes fill an agent's context for the rest of its run: read them in pieces."""
    args = tool_input(payload)
    if not isinstance(args, dict):
        return None
    start, end = read_range(args)
    for rel in paths:
        full = MAIN / rel
        if not (rel.startswith(DECOMPILED) and rel.endswith(".java") and full.is_file()):
            continue
        size = full.read_text(encoding="utf-8", errors="replace").count("\n")
        span = (end - (start or 1) + 1) if end else size
        if size > MAX_JAVA_READ and span > MAX_JAVA_READ:
            folder = "/".join(rel.split("/")[:3])
            name = Path(rel).stem
            return (f"{rel} has {size} lines. Read decompiled Java in pieces: `make java-outline DIR={folder} "
                    f"GREP={name}` (members with line ranges), then `make java-show DIR={folder} "
                    f"MEMBER={name}#<method>`, or read at most {MAX_JAVA_READ} lines at a time.")
    return None


# ---------------------------------------------------------------- gate

INBOX_HINT = f"write your report to {tracker.INBOX}/<bead>.json as {REPORT_SHAPE}"


def reported(bead: str, checkout: str | None = None) -> bool:
    """Whether the bead has a report, waiting or filed; `checkout`: the worktree its agent works in."""
    boxes = {state / "inbox" for state in tracker.STATE_DIRS} | ({Path(checkout) / "target" / "fleet" / "inbox"} if checkout else set())
    return any((box / f"{bead}.json").is_file() or any((box / "done").glob(f"{bead}-*.json")) for box in boxes)


def uncommitted() -> set[str]:
    def lines(*args: str) -> list[str]:
        r = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True)
        return r.stdout.splitlines() if r.returncode == 0 else []
    changed = lines("diff", "--name-only", "HEAD") + lines("ls-files", "--others", "--exclude-standard")
    return {u for p in changed if (u := owner(p))}


def contract_differences(mod: str) -> int:
    """How the mod differs from its contract: the static check, plus the last harness run's live screen,
    shape and scenario failures for it."""
    import contract_check
    count = len(contract_check.check(mod))
    try:
        summary = json.loads((MAIN / "target" / "e2e-report" / "summary.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return count
    for session in summary.get("phases", {}).get("isolated", []):
        if mod in session.get("mods", []):
            count += sum(str(e.get("stage", "")).startswith(tracker.LIVE_CONTRACT_STAGES) for e in session.get("errors", []))
    return count


def hooks_steps(units: set[str]) -> tuple[list[tuple[str, list]], list[str]]:
    """The build steps of these mods' hooks crates, and the mods whose hooks cannot be built here (no Horizon
    source). Only `make agent-gate` runs them: a first build takes minutes, more than a stop may wait."""
    import checkout
    mods = sorted(u for u in units if u.startswith("mods/") and (ROOT / u / "hooks" / "Cargo.toml").is_file())
    if not (checkout.shared("horizon") / "crates" / "horizon-mod-api" / "Cargo.toml").is_file():
        return [], mods
    run = [sys.executable, "scripts/hooks_cargo.py"]
    return [(u, [*run, u.split("/")[1], *cmd]) for u in mods
            for cmd in (["fmt", "--check"], ["clippy", "--locked", "--all-targets", "--", "-D", "warnings"], ["test", "--locked"])], []


def run_checks(units: set[str], extra: list[tuple[str, list]] | tuple = ()) -> tuple[list[str], str]:
    """Failed mods/crates (of `units`, as mods/<id> and crates/<name>) and the end of their output: the
    syntax checks (rustfmt, clippy -D warnings, tests) and check-mods."""
    py = sys.executable
    steps: list[tuple[str, list]] = []
    if "crates/rekkit_core" in units:
        # A core change must keep every mod that uses it building and passing.
        units = set(units) | {f"mods/{m.parent.name}" for m in (ROOT / "mods").glob("*/Cargo.toml")
                              if "rekkit_core" in m.read_text(encoding="utf-8", errors="replace")}
    for unit in sorted(units):
        kind, name = unit.split("/")
        manifest = f"{unit}/Cargo.toml"
        if not (ROOT / manifest).is_file():
            continue
        steps += [(unit, ["cargo", "fmt", "--manifest-path", manifest, "--check"]),
                  (unit, ["cargo", "clippy", "--manifest-path", manifest, "--all-targets", "--", "-D", "warnings"]),
                  (unit, ["cargo", "test", "--manifest-path", manifest])]
        hooks = f"{unit}/hooks/Cargo.toml"
        # A mod on the 26.4.1 API: its glue is a crate of its own. A worktree's horizon/ is empty: there only
        # hooks_steps (make agent-gate) can build it, through the main checkout's.
        here = (ROOT / "horizon" / "crates" / "horizon-mod-api" / "Cargo.toml").is_file()
        if kind == "mods" and here and (ROOT / hooks).is_file():
            steps += [(unit, ["cargo", "fmt", "--manifest-path", hooks, "--check"]),
                      (unit, ["cargo", "clippy", "--locked", "--manifest-path", hooks, "--all-targets", "--", "-D", "warnings"]),
                      (unit, ["cargo", "test", "--locked", "--manifest-path", hooks])]
        bundle = ROOT / unit / "native" / "mixins" / name
        if kind == "mods" and bundle.is_dir():
            # The mixin helpers only compile inside Horizon (the harness build); rustfmt still parses them.
            rs = sorted(str(p) for p in bundle.rglob("*.rs"))
            if rs:
                steps.append((unit, ["rustfmt", "--check", "--edition", "2024", *rs]))
        if kind == "mods":
            steps += [(unit, [py, "scripts/pack_mod.py", "--check-only", "--mod", name]),
                      (unit, [py, "scripts/e2e_harness.py", "--phase", "isolated", "--mod", name, "--dry-run"])]
    failed: list[str] = []
    log: list[str] = []
    import checkout
    env = {**os.environ, "CARGO_BUILD_JOBS": checkout.build_jobs(3)}
    for unit, cmd in [*steps, *extra]:
        if unit in failed:
            continue
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
        if r.returncode:
            failed.append(unit)
            log += [f"$ {' '.join(map(str, cmd))}", *(r.stdout + r.stderr).strip().splitlines()[-40:]]
    return failed, "\n".join(log[-60:])


MOD_FILE = re.compile(rb"\bmod\s+(?:r#)?\w+\s*;")  # `mod name;`: the module is a file of its own


def crate_edition(path: Path) -> str | None:
    """The Rust edition of the crate a file is in; None for a file in no crate."""
    found = None
    for folder in path.parents:
        if (manifest := folder / "Cargo.toml").is_file():
            if m := re.search(r'^edition\s*=\s*"(\d+)"', manifest.read_text(encoding="utf-8", errors="replace"), re.M):
                return m.group(1)
            found = "2015"  # what Cargo takes when neither the crate nor its workspace says
    return found


def own_format(session: Session) -> str | None:
    """Which of the files this subagent wrote are not formatted, and the command that formats them. rustfmt gets
    each file on stdin: given its name it goes on into the files of its `mod` lines, which may be another agent's."""
    names, errors, commands = [], [], []
    plain: dict[str, list[str]] = {}
    for path in sorted({Path(f).resolve() for f in session.wrote if Path(f).is_file()}):
        if not (edition := crate_edition(path)):
            continue
        code = path.read_bytes()
        try:
            r = subprocess.run(["rustfmt", "--check", "--edition", edition], cwd=path.parent, input=code,
                               capture_output=True)
        except FileNotFoundError:
            print("Rekkit guard: no rustfmt here, so your files' format is not checked.", file=sys.stderr)
            return None
        if not r.returncode and not r.stdout.strip():  # on stdin a difference is only printed, no exit code
            continue
        names.append(path.as_posix())
        if r.returncode:
            error = r.stderr.decode("utf-8", "replace").replace("<stdin>", path.as_posix())
            errors += error.strip().splitlines()[:8]
        if MOD_FILE.search(code):
            folder, name, new = (shlex.quote(s) for s in (path.parent.as_posix(), path.name, f"{path.name}.new"))
            commands.append(f"(cd {folder} && rustfmt --edition {edition} < {name} > {new} && mv {new} {name} || rm {new})")
        else:
            plain.setdefault(edition, []).append(shlex.quote(path.as_posix()))
    if not names:
        return None
    commands = [f"rustfmt --edition {edition} {' '.join(files)}" for edition, files in plain.items()] + commands
    return "\n".join([f"Files you wrote are not formatted: {', '.join(names)}. Before you stop, run exactly this in Bash "
                      "(`cargo fmt` would change other agents' files too):", *(f"  {c}" for c in commands), *errors])


def progress_mark() -> str:
    """Changes whenever the issues or the inbox change, so a working agent is never taken for a stuck one."""
    newest = max((p.stat().st_mtime_ns for p in tracker.ISSUES_DIR.rglob("*") if p.is_file()),
                 default=0) if tracker.ISSUES_DIR.is_dir() else 0
    reports = sorted(p.name for p in tracker.INBOX.rglob("*.json")) if tracker.INBOX.is_dir() else []
    return hashlib.sha256(f"{newest}{reports}".encode()).hexdigest()[:16]


def running_tasks(mod: str | None = None) -> list[str]:
    """Tasks that subagents took (`make fleet-task`) and have not reported on yet, while they still act: every
    checkout's (what the limit on subagents counts), or only those of the conductor of `mod` in this one."""
    now, out = time.time(), []
    for f in STATE.glob("*.json") if STATE.is_dir() else []:
        try:
            data = read_record(f)
        except OSError:
            continue
        if data is None:
            continue
        if now - (data.get("last_seen") or f.stat().st_mtime) < LIVE_WINDOW:
            if mod and data.get("checkout", str(ROOT)) != str(ROOT):
                continue
            out += [t for t in data.get("tasks") or [] if not reported(t, data.get("checkout"))
                    and (not mod or tracker.mod_of(t) in (mod, tracker.CORE, None))]
    return sorted(set(out))


PARKED = re.compile(r"\btail\s+-[fF]|--follow\b|--watch\b|http\.server\b")  # these never end by themselves


def wakes_itself(payload: dict) -> list[str]:
    """What Claude Code runs in the background for this session and will wake it for when it ends: then the turn may
    end now. Holding it here, or sending it back to work, only makes the agent poll, and a message from the user or
    another session waits until it is done. Not in `claude -p`, which gives background work ten minutes and exits;
    other tools send no such list."""
    if payload.get("agent_id") or os.environ.get("CLAUDE_CODE_ENTRYPOINT", "").startswith("sdk"):
        return []
    tasks = payload.get("background_tasks")
    return [str(t.get("description") or t.get("command") or t.get("id"))[:120] for t in tasks if isinstance(t, dict)
            and t.get("type") in ("shell", "subagent", "workflow", "monitor")
            and str(t.get("status", "running")).lower() in ("running", "pending", "in_progress", "queued")
            and not PARKED.search(str(t.get("command") or ""))] if isinstance(tasks, list) else []


def wait_for_reports(mods: list[str], fully_idle: object) -> list[str]:
    """Wait while the mods' subagents run and none has reported; the tasks still running when it stops waiting."""
    end = time.time() + WAIT_FOR_REPORTS
    while True:
        running = sorted({t for mod in mods for t in running_tasks(mod)})
        if not (running or fully_idle is False) or STOP_FILE.is_file() \
                or any(tracker.reports(mod) for mod in mods):
            return running
        if time.time() >= end:
            return running or ["background work"]
        time.sleep(min(10, max(end - time.time(), 0.5)))


def gate(payload: dict, units: set[str] | None) -> str | None:
    """Why the agent must keep working, or None when it may stop."""
    session = Session(payload)
    # Renamed mods by their name now, without those there are none of (a command misread as conducting one).
    named = {f: mod_named(f) for f in [*session.fleets, session.fleet] if f}
    fleets = list(dict.fromkeys(mod for mod in named.values() if mod))
    fleet = named.get(session.fleet) or (fleets[0] if fleets else None)
    if (fleets, fleet) != (session.fleets, session.fleet):
        session.fleets, session.fleet = fleets, fleet
        session.save()
    if payload.get("terminationReason", "") in AGY_FINAL or STOP_FILE.is_file():
        if session.fleet or session.fleets:
            session.fleet = None
            session.fleets = []
            session.save()
        return None

    problems = []
    if session.tasks:
        missing = [t for t in session.tasks if not reported(t)]
        if missing:
            problems.append(f"Before you stop, report on {', '.join(missing)}: {INBOX_HINT}. Report partial or "
                            "failed work honestly; the conductor decides what happens next.")
    still_running: list[str] = []
    active_fleets = list(session.fleets)
    if active_fleets:
        # In workmax/workit, do NOT sleep waiting on 1-2 workers when empty slots and ready work exist — refill first!
        if SWARM_TOPOLOGY in ("workmax", "workit") and not payload.get("agent_id"):
            worker_label = "haiku-worker" if SWARM_TOPOLOGY == "workit" else "opus-worker"
            cur_running = sorted({t for mod in active_fleets for t in running_tasks(mod)})
            cur_waiting = sorted({p.stem for mod in active_fleets for p in tracker.reports(mod)})
            if cur_waiting:
                files = " and ".join(f"`make fleet-inbox MOD={mod}`" for mod in active_fleets if tracker.reports(mod))
                problems.append(f"Unfiled subagent reports ({', '.join(cur_waiting)}): run {files}, then refill empty worker slots.")
            if len(cur_running) < MAX_SUBAGENTS:
                free_slots = MAX_SUBAGENTS - len(cur_running)
                ready_mods = []
                for mod_id in active_fleets:
                    try:
                        st = tracker.mod_status(mod_id)
                        if not st["finished"] and st.get("next"):
                            ready_mods.append(f"{mod_id} ({st['next']})")
                    except tracker.TrackerError:
                        pass
                if ready_mods:
                    problems.append(
                        f"{SWARM_TOPOLOGY} slot-refill guard: only {len(cur_running)}/{MAX_SUBAGENTS} worker slot(s) active "
                        f"({free_slots} idle). Refill empty slots immediately with fresh {worker_label} calls for: "
                        f"{', '.join(ready_mods)}."
                    )
        # Where the end of the work wakes the agent by itself, the turn may end while nothing else is due.
        pausing = not problems and bool(wakes_itself(payload))
        if not problems and not pausing:
            # Spend the wait here, not in empty turns: return as soon as a report lands.
            still_running = wait_for_reports(active_fleets, payload.get("fullyIdle"))
        waiting = sorted({p.stem for mod in active_fleets for p in tracker.reports(mod)})
        if pausing and not waiting:
            return None
        if waiting:
            files = " and ".join(f"`make fleet-inbox MOD={mod}`" for mod in active_fleets if tracker.reports(mod))
            problems.append(f"Unfiled subagent reports ({', '.join(waiting)}): run {files}, then act on them.")
        remaining_fleets: list[str] = []
        for mod_id in active_fleets:
            try:
                st = tracker.mod_status(mod_id)
                if not st["finished"]:
                    remaining_fleets.append(mod_id)
                    problems.append(
                        f"{mod_id} is not finished (next: {st['next']}). Keep working: do not stop to report "
                        "progress or to ask whether to continue. Stop only when step 9 Package is closed, when the "
                        "user tells you to, or when only a person can unblock it: then set the epic to blocked with "
                        "the reason as a comment.")
                elif st["epic"]["status"] != "blocked" and (differs := contract_differences(mod_id)):
                    # Closed in the tracker is not done: the port must be the original, block by block.
                    remaining_fleets.append(mod_id)
                    filed = tracker.contract(mod_id)
                    problems.append(
                        f"{mod_id} is closed in the tracker but differs from the original in {differs} way(s) "
                        f"(make contract-check MOD={mod_id}, and the last harness run's screen, shape and "
                        f"scenario checks). {filed} Work those issues; do not stop.")
            except tracker.TrackerError as exc:
                remaining_fleets.append(mod_id)
                problems.append(f"Could not read {mod_id} in the tracker: {exc}")
        session.fleets = remaining_fleets
        session.fleet = remaining_fleets[0] if remaining_fleets else None
        if still_running and session.fleet and not waiting:
            problems.append(
                f"Subagents are still working ({', '.join(still_running)}); this stop already waited "
                f"{WAIT_FOR_REPORTS // 60} minutes for them. Start any other step whose inputs are ready; if "
                "none is, end your turn again to keep waiting. Do not repeat status messages or invent work.")
    if payload.get("agent_id"):
        # Its own files only: clippy, the tests and the mod's checks also see what other agents have half done, so
        # they are the conductor's (`make agent-gate`). Past its budget it may run nothing, so not rustfmt either.
        if (why := own_format(session)) and not over_budget(payload, session, ""):
            problems.append(why)
    elif not session.tasks and not session.fleet:
        failed, log = run_checks(units if units is not None else session.touched)
        if failed:
            problems.append(f"Checks fail for {', '.join(failed)}; fix them before stopping.\n{log}")

    if not problems:
        session.idle_stops = 0
        session.save()
        return None
    mark = progress_mark()
    if still_running and still_running != ["background work"]:
        session.progress = mark  # waiting on live subagents is not being stuck
        session.save()
        return "\n\n".join(problems)
    session.idle_stops = 1 if mark != session.progress else session.idle_stops + 1
    session.progress = mark
    session.save()
    if session.idle_stops > MAX_IDLE_STOPS:
        return None  # stuck: nothing changed in issues/ or the inbox for MAX_IDLE_STOPS turns
    return "\n\n".join(problems)


def my_claims() -> list[str]:
    """The mods this person holds an unexpired claim on, from the claims/* refs git last saw: no network
    and no `gh`, since every session start waits for this."""
    import mod_claim  # lazy: only prime needs it (scripts/, beside version_sync)
    me = {"email": mod_claim.git("config", "user.email").stdout.strip()}
    mine: set[str] = set()
    for prefix in (mod_claim.REMOTE_PREFIX, "refs/remotes/origin/claims/"):
        refs = mod_claim.git("for-each-ref", "--format=%(refname)%00%(contents)%1e", prefix)
        for block in refs.stdout.split("\x1e") if refs.returncode == 0 else []:
            ref, _, body = block.strip().partition("\x00")
            try:
                claim = json.loads(body)
            except ValueError:
                continue
            if not isinstance(claim, dict):
                continue
            expires = mod_claim.parse_iso(claim.get("expires_at"))
            if mod_claim.is_same_owner(claim, me) and not (expires and expires <= mod_claim.utc_now()):
                mine.add(ref.removeprefix(prefix))
    return sorted(mine)


def whose_mod(session: Session) -> str:
    """What a starting or compacted session is told about the mods in progress. An epic in progress may be
    another person's or another session's, so only a session that already conducts a mod is told to go on."""
    if session.fleet:
        text = (f"This session conducts {session.fleet}; carry on without waiting to be told. "
                f"`make fleet-resume MOD={session.fleet}` (below) shows what to file and what to restart. "
                "Leave every other mod in progress alone.")
        try:
            import resume  # lazy: resume imports this module
            return f"{text}\n\n{resume.digest(session.fleet)}"
        except Exception:  # noqa: BLE001 (best effort: the tracker may be down)
            return text
    epics = tracker.epics()
    active = sorted(m for m, e in epics.items() if e["status"] == "in_progress")
    try:
        import mod_claim
        raw_mine = my_claims()
        mine_all: set[str] = set()
        for m in raw_mine:
            mine_all.update(mod_claim.mod_aliases(m))
        mine = sorted({
            next((a for a in mod_claim.mod_aliases(m) if a in epics), m)
            for m in raw_mine
            if epics.get(next((a for a in mod_claim.mod_aliases(m) if a in epics), m), {}).get("status") != "closed"
        })
    except Exception:  # noqa: BLE001 (best effort: no claims is the safe answer)
        mine, mine_all = [], set()
    others = [m for m in active if m not in mine_all]
    lines = []
    if mine:
        lines.append(f"This person holds the claim on: {', '.join(mine)}. Another session may already be conducting "
                     "it, and this one is not its conductor: do what the person asks. Only when they ask you to "
                     "conduct or continue it, run `make fleet-resume MOD=<id>`.")
    if others:
        lines.append(f"In progress, not claimed by this person: {', '.join(others)}. They may be someone else's work: "
                     "do not conduct or change them unless the person asks for that mod.")
    return "\n".join(lines)


def prime(fmt: str, payload: dict) -> int:
    text = ""
    if tracker.available():
        try:
            # Its "Mod in progress" line names the first epic in progress, whoever's it is; whose_mod says it better.
            text = "\n".join(line for line in tracker.prime_text().strip().splitlines()
                             if not line.startswith("Mod in progress:"))
            if whose := whose_mod(Session(payload)):
                text += f"\n\n{whose}"
        except Exception:  # noqa: BLE001 (best effort: the tracker may be down)
            pass
    if not text:
        return 0
    if fmt == "agy":
        print(json.dumps({"injectSteps": [{"systemMessage": {"systemMessage": text}}]}))
    else:
        print(text)
    return 0


def worktree_guard(payload: dict) -> Path | None:
    """The guard of the git worktree the session works in, when that is not this checkout. A session started in the
    main checkout and moved to a worktree still runs the main checkout's hooks, but its files, checks and reports
    are the worktree's."""
    if os.environ.get(HANDED_OVER) or not payload.get("cwd"):
        return None
    here = Path(str(payload["cwd"]))
    top = next((d for d in (here, *here.parents) if (d / ".git").exists()), None)
    if top is None or not (top / ".git").is_file() or top.resolve() == ROOT.resolve():
        return None
    try:
        gitdir = Path((top / ".git").read_text(encoding="utf-8").partition("gitdir:")[2].strip())
        ours = gitdir.parent.resolve() == (MAIN / ".git" / "worktrees").resolve()  # not a submodule or another repository
    except OSError:
        return None
    guard = top / "scripts" / "fleet" / "guard.py"
    return guard if ours and guard.is_file() else None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("check", choices=["shell", "paths", "read", "spawn", "gate", "prime", "claim", "task", "stop"])
    parser.add_argument("target", nargs="?", help="claim: the mod; task: the bead")
    parser.add_argument("--role", help="task: the role working the bead")
    parser.add_argument("--format", choices=["plain", "agy", "claude"], default="plain")
    parser.add_argument("--mod", action="append", default=[],
                        help="gate: these mod ids (or crates/<name>) instead of every uncommitted one")
    args = parser.parse_args()

    if args.check == "claim":
        try:
            tracker.epic(args.target or "")
        except tracker.TrackerError as exc:
            print(exc, file=sys.stderr)
            return 1
        STOP_FILE.unlink(missing_ok=True)
        print(f"Fleet run on {args.target}. Agents with hooks keep working until it is finished; "
              "`make fleet-stop` stops them.")
        return 0
    if args.check == "task":
        if not args.target:
            print("make fleet-task BEAD=<id> ROLE=<role>", file=sys.stderr)
            return 1
        tracker.INBOX.mkdir(parents=True, exist_ok=True)
        notes = PROGRESS / f"{args.target}.md"
        notes.parent.mkdir(parents=True, exist_ok=True)
        rel = notes.as_posix()
        import flat
        if flat.is_flat():  # one linear session: its context is the cost, so keep it small and go on
            print(f"Flat mode: you work {args.target}{' as ' + args.role if args.role else ''} in this session, "
                  f"no subagent. Read your role file once. Append a line to {PROGRESS.as_posix()}/"
                  f"{args.target}.md per piece finished, write {tracker.INBOX / (args.target + '.json')} as "
                  f"{REPORT_SHAPE} when done, run `make fleet-inbox`, then take the next ticket without "
                  "stopping. The report goes to the inbox, not to issuectl by hand.")
        else:
          print(f"You work {args.target}{' as ' + args.role if args.role else ''}. After each piece of work you finish "
              f"(a file, a block, a test passing), append one line saying what is done to {rel}: if you are "
              "interrupted, the next agent continues from it. When you finish (or cannot go on), write "
              f"{tracker.INBOX / (args.target + '.json')} as {REPORT_SHAPE}. Do not write to the tracker yourself. This is "
              "one ticket: report everything when it is done and stop; a fresh agent takes the next. "
              f"Your budget: {TASK_TURNS} turns or {TASK_BILLED:,} tokens billed (each call's fresh input, cached reads at a tenth), "
              "whichever comes first; past it the hooks let you only write your notes and a partial report. "
              "Each turn re-sends everything before it, so do the work in few turns: everything your ticket "
              "needs is below. Read nothing else unless a check fails and names the file; never list folders "
              "or read the scripts.")
        import brief  # lazy: brief imports tracker and the Java outline
        text = brief.brief(args.target, args.role)
        if text:
            print("\n" + text)
        earlier = earlier_work(args.target)
        if earlier:
            print("\nAn earlier agent worked this bead and was interrupted. Continue from its work; do not redo "
                  "what is listed as done (check a file before rewriting it):\n" + earlier)
        return 0
    if args.check == "stop":
        STOP_FILE.parent.mkdir(parents=True, exist_ok=True)
        STOP_FILE.write_text("stop\n", encoding="utf-8")
        print(f"Fleet agents of {tracker.HOME.as_posix()} may stop at the end of their current turn; headless runs end "
              "after it. Another worktree's run is stopped from that worktree. "
              "`make fleet-start MOD=<id>` clears this.")
        return 0
    payload = read_payload() if args.format != "plain" else {}
    if args.format != "plain" and (guard := worktree_guard(payload)):
        return subprocess.run([sys.executable, str(guard), *sys.argv[1:]], input=json.dumps(payload), text=True,
                              encoding="utf-8", env={**os.environ, HANDED_OVER: "1", "PYTHONUTF8": "1"}).returncode

    if args.check == "prime":
        return prime(args.format, payload)

    if args.check == "gate":
        units = None
        if args.mod:
            units = {m if "/" in m else f"mods/{m}" for v in args.mod for m in v.split(",") if m}
        elif args.format == "plain" or not session_id(payload):
            units = uncommitted()
        if args.format == "plain":
            hooks, unbuilt = hooks_steps(units)
            failed, log = run_checks(units, hooks)
            if unbuilt:
                print(f"NOT CHECKED: the hooks crate of {', '.join(unbuilt)}: no Horizon source here.")
            print(f"Checks fail for {', '.join(failed)}.\n{log}" if failed else
                  f"Gate passed ({', '.join(sorted(units)) or 'no changes under mods/ or crates/'}).")
            for due in version_sync.sync_units(sorted(u.split("/", 1)[1] for u in units), check=True):
                print(f"Before the build that ships (native_build.sh <id> --final, or make version-sync): {due}")
            return 1 if failed else 0
        reason = gate(payload, units)
        if args.format == "agy":
            print(json.dumps({"decision": "continue", "reason": reason} if reason else {"decision": "allow"}))
            return 0
        if reason:
            print(reason, file=sys.stderr)
            return 2
        return 0

    check = {"shell": check_shell, "paths": check_paths, "read": check_read, "spawn": check_spawn}[args.check]
    reason = check(payload)
    Session(payload).seen()
    warning = "Token note from the fleet guard: " + " ".join(WARNINGS) if WARNINGS and not reason else ""
    if args.format == "agy":
        if reason:
            print(json.dumps({"decision": "deny", "reason": reason}))
        else:
            print(json.dumps({"decision": "allow", **({"reason": warning} if warning else {})}))
        return 0
    if reason:
        print(reason, file=sys.stderr)
        return 2 if args.format == "claude" else 1
    if warning:
        if args.format == "claude":  # extra context for the model; the call goes ahead as usual
            print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext": warning}}))
        else:
            print(warning, file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
