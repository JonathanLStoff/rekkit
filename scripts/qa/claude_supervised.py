#!/usr/bin/env python3
"""Foreground supervisor for `claude --remote-control` with idle/limit/stop-time watchdog.

Runs `claude` directly attached to the caller's real terminal/console (no bash `&` backgrounding,
which redirects stdin to /dev/null and breaks Windows Console input in Claude Code).

Exit codes:
  42  usage/rate limit detected in ~/.claude/projects/*.jsonl
  43  idle timeout reached with no active child processes
  44  wall-clock stop_epoch reached
  45  stdin is not an interactive terminal/console (caller should fall back to `-p` mode)
  46  max compactions reached (rotate to fresh pass before compaction amnesia)
  47  max assistant turns reached (rotate to fresh pass to keep Opus context lean)
  130 interrupted (SIGINT/SIGTERM)
  otherwise: claude's own exit code
"""
from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import time

LIMIT_RE = re.compile(
    r"usage limit|rate limit|out of usage|credit balance|quota exceeded|hit your limit|resets at|too many requests|rate_limit_error",
    re.I,
)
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


def latest_jsonl(projects_dir: pathlib.Path, since: float) -> tuple[float, pathlib.Path | None]:
    best_m = 0.0
    best_p: pathlib.Path | None = None
    if projects_dir.is_dir():
        for p in projects_dir.rglob("*.jsonl"):
            if "subagents" in p.parts:
                continue
            try:
                m = p.stat().st_mtime
            except OSError:
                continue
            if m >= since and m > best_m:
                best_m, best_p = m, p
    return best_m, best_p


def session_stats(path: pathlib.Path) -> tuple[int, int]:
    """Return (compactions, assistant_turns) recorded in the active main session JSONL."""
    compactions = 0
    turns = 0
    try:
        for ln in path.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                d = json.loads(ln)
            except Exception:
                continue
            if d.get("type") == "system" and "compact" in str(d.get("subtype", "")):
                compactions += 1
            elif (d.get("message") or {}).get("role") == "assistant":
                turns += 1
    except OSError:
        pass
    return compactions, turns


def tail_lines(path: pathlib.Path, n: int = 25) -> str:
    try:
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        return "\n".join(lines[-n:])
    except OSError:
        return ""


def has_child_processes(pid: int) -> bool:
    if os.name == "nt":
        try:
            r = subprocess.run(
                ["powershell", "-NoProfile", "-Command",
                 f"(Get-CimInstance Win32_Process -Filter 'ParentProcessId={pid}' -ErrorAction SilentlyContinue).Count"],
                capture_output=True, text=True, timeout=5,
            )
            return r.returncode == 0 and int((r.stdout or "0").strip() or "0") > 0
        except Exception:
            return False
    if shutil.which("pgrep"):
        r = subprocess.run(["pgrep", "-P", str(pid)], capture_output=True)
        return r.returncode == 0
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
    pass_start = args.pass_start or int(time.time())
    proc = subprocess.Popen([claude_bin, *cmd_args])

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

            mtime, log_path = latest_jsonl(projects_dir, pass_start - 5)
            if log_path is not None and mtime > 0:
                tail = tail_lines(log_path, 25)
                if LIMIT_RE.search(tail) and API_ERR_RE.search(tail):
                    stop_proc(proc)
                    return 42
                busy = has_child_processes(proc.pid)
                if (now - mtime) >= args.idle_seconds and not busy:
                    stop_proc(proc)
                    return 43
                if (args.max_compactions > 0 or args.max_turns > 0) and not busy:
                    compactions, turns = session_stats(log_path)
                    if args.max_compactions > 0 and compactions >= args.max_compactions:
                        stop_proc(proc)
                        return 46
                    if args.max_turns > 0 and turns >= args.max_turns:
                        stop_proc(proc)
                        return 47

        return proc.returncode if proc.returncode is not None else 0
    except KeyboardInterrupt:
        stop_proc(proc)
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
