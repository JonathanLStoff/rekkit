#!/usr/bin/env python3
"""Foreground supervisor for `claude --remote-control` with idle/limit/stop-time watchdog.

Runs `claude` directly attached to the caller's real terminal/console (no bash `&` backgrounding,
which redirects stdin to /dev/null and breaks Windows Console input in Claude Code).

Exit codes:
  42  usage/rate limit detected in the log of the session started here
  43  idle timeout reached with no running shell command
  44  wall-clock stop_epoch reached
  45  stdin is not an interactive terminal/console (caller should fall back to `-p` mode)
  46  max compactions reached (rotate to fresh pass before compaction amnesia)
  47  max assistant turns reached (rotate to fresh pass to keep Opus context lean)
  48  max wall-clock pass minutes reached (rotate to fresh pass before subagents bloat)
  130 interrupted (SIGINT/SIGTERM)
  otherwise: claude's own exit code
"""
from __future__ import annotations

import argparse
import datetime
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import time
import uuid

LIMIT_RE = re.compile(
    r"usage limit|rate limit|out of usage|credit balance|quota exceeded|hit your limit|resets at|too many requests|rate_limit_error|5-hour limit",
    re.I,
)
RESET_CLOCK_RE = re.compile(r"resets\s+(?:at\s+)?(\d{1,2})(?::(\d{2}))?\s*(am|pm)\b", re.I)
API_ERR_RE = re.compile(
    r'"isApiErrorMessage"\s*:\s*true|rate_limit|credit balance|hit your limit|resets ',
    re.I,
)


def has_real_console_stdin() -> bool:
    if os.name == "nt":
        try:
            import ctypes
            from ctypes import wintypes

            k32 = ctypes.windll.kernel32
            h = k32.GetStdHandle(-10)  # STD_INPUT_HANDLE
            mode = wintypes.DWORD()
            return bool(k32.GetConsoleMode(h, ctypes.byref(mode)))
        except Exception:
            return False
    return sys.stdin.isatty()


def session_jsonl(projects_dir: pathlib.Path, session_id: str) -> pathlib.Path | None:
    """The log of the session this supervisor started, never another Claude session's."""
    return next(projects_dir.glob(f"*/{session_id}.jsonl"), None)


def subagents_last_mtime(main_log: pathlib.Path) -> float:
    """Most recent mtime of active subagent (including nested) JSONLs only (0.0 if none)."""
    best = 0.0
    sub_dir = main_log.with_suffix("") / "subagents"
    if sub_dir.is_dir():
        for sp in sub_dir.rglob("*.jsonl"):
            try:
                m = sp.stat().st_mtime
            except OSError:
                continue
            if m > best:
                best = m
    return best


def last_activity_mtime(main_log: pathlib.Path) -> float:
    """Most recent mtime of the main session JSONL or any of its active (including nested) subagent JSONLs,
    so the idle watchdog never kills the orchestrator while background workers or leaves are actively working."""
    best = 0.0
    try:
        best = main_log.stat().st_mtime
    except OSError:
        pass
    return max(best, subagents_last_mtime(main_log))


def session_stats(path: pathlib.Path) -> tuple[int, int]:
    """Return (compactions, unique_assistant_turns) recorded in the active main session JSONL.
    Deduplicates by `message.id` because Claude Code writes 2-4 JSONL records per assistant turn
    (thinking, text, tool_use)."""
    compactions = 0
    seen_ids: set[str] = set()
    no_id_turns = 0
    try:
        for ln in path.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                d = json.loads(ln)
            except Exception:
                continue
            if d.get("type") == "system" and "compact" in str(d.get("subtype", "")):
                compactions += 1
            else:
                msg = d.get("message") or {}
                if msg.get("role") == "assistant":
                    mid = msg.get("id")
                    if mid:
                        seen_ids.add(str(mid))
                    else:
                        no_id_turns += 1
    except OSError:
        pass
    return compactions, len(seen_ids) + no_id_turns


def parse_reset_wait_seconds(blob: str) -> int | None:
    """Parse 'resets 4:50am' / 'resets 10am' from a Claude limit message -> seconds until reset + 180s buffer."""
    m = RESET_CLOCK_RE.search(blob)
    if not m:
        return None
    hour = int(m.group(1))
    minute = int(m.group(2) or 0)
    ampm = m.group(3).lower()
    if ampm == "pm" and hour != 12:
        hour += 12
    elif ampm == "am" and hour == 12:
        hour = 0
    now = datetime.datetime.now()
    target = now.replace(hour=hour, minute=minute, second=0, microsecond=0)
    if target <= now:
        target += datetime.timedelta(days=1)
    secs = int((target - now).total_seconds()) + 180
    # Sanity bound: between 3 minutes and 6 hours.
    return secs if 180 <= secs <= 21600 else None


def find_usage_limit_error(path: pathlib.Path, n: int = 25) -> tuple[bool, int | None]:
    """Return (hit, exact_wait_seconds_or_None) ONLY if one of the last `n` JSONL records is
    an actual Claude API error message matching LIMIT_RE."""
    try:
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()[-n:]
    except OSError:
        return False, None
    for ln in reversed(lines):
        try:
            d = json.loads(ln)
        except Exception:
            continue
        is_api_err = bool(d.get("isApiErrorMessage")) or d.get("type") == "error" or bool(d.get("error"))
        if not is_api_err:
            continue
        blob = json.dumps(d)
        if LIMIT_RE.search(blob):
            return True, parse_reset_wait_seconds(blob)
    return False, None


def has_running_command(pid: int) -> bool:
    """True while Claude runs a shell command. MCP and language servers are children for the
    whole session, so counting every child would mean the idle watchdog never fires."""
    if os.name == "nt":
        try:
            r = subprocess.run(
                ["powershell", "-NoProfile", "-Command",
                 f"(Get-CimInstance Win32_Process -Filter 'ParentProcessId={pid}' -ErrorAction SilentlyContinue).Name"],
                capture_output=True, text=True, timeout=15,
            )
        except Exception:
            return True
        return bool({"bash.exe", "pwsh.exe", "powershell.exe"} & set(r.stdout.lower().split()))
    if shutil.which("pgrep"):
        r = subprocess.run(["pgrep", "-l", "-P", str(pid)], capture_output=True, text=True)
        return bool({"bash", "zsh", "sh"} & set(r.stdout.split()))
    return False


def stop_proc(proc: subprocess.Popen) -> None:
    if proc.poll() is not None:
        return
    try:
        proc.terminate()
        proc.wait(timeout=8)
    except Exception:
        try:
            proc.kill()
        except Exception:
            pass


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--idle-seconds", type=int, default=180)
    ap.add_argument("--stop-epoch", type=int, default=0)
    ap.add_argument("--until-limit", action="store_true")
    ap.add_argument("--pass-start", type=int, default=0)
    ap.add_argument("--max-compactions", type=int, default=2)
    ap.add_argument("--max-turns", type=int, default=120)
    ap.add_argument("--max-minutes", type=int, default=0)
    ap.add_argument("claude_args", nargs=argparse.REMAINDER)
    args = ap.parse_args()

    cmd_args = list(args.claude_args)
    if cmd_args and cmd_args[0] == "--":
        cmd_args = cmd_args[1:]

    if not has_real_console_stdin():
        return 45

    claude_bin = shutil.which("claude")
    if not claude_bin:
        print("claude CLI not found on PATH.", file=sys.stderr)
        return 1

    projects_dir = pathlib.Path.home() / ".claude" / "projects"
    session_id = str(uuid.uuid4())
    started_at = float(args.pass_start) if args.pass_start > 0 else time.time()
    proc = subprocess.Popen([claude_bin, "--session-id", session_id, *cmd_args])

    def _on_sig(_signum, _frame):
        stop_proc(proc)
        raise SystemExit(130)

    signal.signal(signal.SIGTERM, _on_sig)

    try:
        while proc.poll() is None:
            time.sleep(10)
            if proc.poll() is not None:
                break

            now = time.time()
            if not args.until_limit and args.stop_epoch > 0 and now >= args.stop_epoch:
                stop_proc(proc)
                return 44

            log_path = session_jsonl(projects_dir, session_id)
            if log_path is not None:
                hit, wait_secs = find_usage_limit_error(log_path, 25)
                if hit:
                    wait_file = pathlib.Path("tmp/qa/.limit-wait-seconds")
                    try:
                        wait_file.parent.mkdir(parents=True, exist_ok=True)
                        if wait_secs is not None:
                            wait_file.write_text(f"{wait_secs}\n", encoding="utf-8")
                        elif wait_file.exists():
                            wait_file.unlink()
                    except OSError:
                        pass
                    stop_proc(proc)
                    return 42
                active_mtime = last_activity_mtime(log_path)
                sub_mtime = subagents_last_mtime(log_path)
                sub_quiet = (sub_mtime == 0.0) or ((now - sub_mtime) >= 20)
                busy = has_running_command(proc.pid) or (now - active_mtime) < 30
                if (now - active_mtime) >= args.idle_seconds and not busy:
                    stop_proc(proc)
                    return 43
                if args.max_minutes > 0:
                    elapsed_s = now - started_at
                    cap_s = args.max_minutes * 60
                    if (elapsed_s >= cap_s and sub_quiet) or elapsed_s >= cap_s + 600:
                        stop_proc(proc)
                        return 48
                if args.max_compactions > 0 or args.max_turns > 0:
                    compactions, turns = session_stats(log_path)
                    # Rotate as soon as caps are reached and no Haiku subagent is mid-batch (or unconditionally at hard cap).
                    if args.max_compactions > 0 and (
                        (compactions >= args.max_compactions and sub_quiet)
                        or compactions >= args.max_compactions + 1
                    ):
                        stop_proc(proc)
                        return 46
                    if args.max_turns > 0 and (
                        (turns >= args.max_turns and sub_quiet)
                        or turns >= args.max_turns + 25
                    ):
                        stop_proc(proc)
                        return 47

        return proc.returncode if proc.returncode is not None else 0
    except KeyboardInterrupt:
        stop_proc(proc)
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
