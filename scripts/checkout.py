#!/usr/bin/env python3
"""What every checkout of this repository shares, so several mods can be ported at once, each in a git worktree.

A worktree has the tracked files only. What is large, slow to make or the player's own stays in the main
checkout, and a worktree reads it there: horizon/ (the engine's source), assets/ (the original mods and
their Java), the prepared game resources and the launcher's builds. Nothing here writes to horizon/.

  shared(rel)        this checkout's own copy when it has one, else the main checkout's
  machine_lock(name) one holder at a time on this machine, whichever checkout asks
  build_jobs(share)  how many cores one build may use, so the player can still use the computer

Usage:
  python3 scripts/checkout.py path horizon              # where this checkout finds it
  python3 scripts/checkout.py jobs 2                    # CARGO_BUILD_JOBS for a build that gets half the cores
  python3 scripts/checkout.py lock horizon -- CMD...    # run CMD while no other checkout builds or runs the game
"""

from __future__ import annotations

import contextlib
import functools
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HELD = "REKKIT_LOCKS_HELD"  # locks a parent process holds for its children: never wait for one's own


def _main_checkout() -> Path:
    r = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--path-format=absolute", "--git-common-dir"],
                       capture_output=True, text=True)
    common = r.stdout.strip()
    if r.returncode != 0 or not common:
        return ROOT
    if sys.platform.startswith("win"):
        common = re.sub(r"^/([A-Za-z])/", r"\1:/", common)  # Git Bash-style /c/... paths
    return Path(common).parent


MAIN = _main_checkout()


def build_jobs(share: int) -> str:
    """CARGO_BUILD_JOBS for a build that gets 1/share of the cores: cargo takes them all by default, and several
    agents build at once. The caller's own CARGO_BUILD_JOBS wins; a CI machine has nobody to leave room for."""
    cores = os.cpu_count() or 4
    return os.environ.get("CARGO_BUILD_JOBS") or str(cores if os.environ.get("CI") else max(2, cores // share))


def filled(path: Path) -> bool:
    """A worktree has horizon/ as an empty folder, which is no copy of it."""
    return path.is_file() or (path.is_dir() and next(path.iterdir(), None) is not None)


def shared(rel: str) -> Path:
    own = ROOT / rel
    return own if ROOT == MAIN or filled(own) or not filled(MAIN / rel) else MAIN / rel


@contextlib.contextmanager
def machine_lock(name: str):
    """Hold target/locks/<name>.lock of the main checkout. The system drops it when the process ends, however
    it ends, so a crashed holder never blocks the next one."""
    held = [h for h in os.environ.get(HELD, "").split(",") if h]
    if name in held:
        yield
        return
    path = MAIN / "target" / "locks" / f"{name}.lock"
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a+b") as f:
        with _turn(path.with_suffix(".queue")) as first:
            said = 0.0
            while not (first() and _try_lock(f)):
                if time.time() - said > 300:
                    print(f"[lock] waiting: another checkout is using {name}", file=sys.stderr, flush=True)
                    said = time.time()
                time.sleep(2)
        os.environ[HELD] = ",".join([*held, name])
        _children_end_with_us(True)
        try:
            yield
        finally:
            os.environ[HELD] = ",".join(held)
            if not held:
                _children_end_with_us(False)
            _unlock(f)


@functools.lru_cache(maxsize=1)
def _job():
    """A Windows job with this process in it, which every process it starts from now on joins too."""
    import ctypes
    from ctypes import wintypes
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.CreateJobObjectW.restype = k.GetCurrentProcess.restype = wintypes.HANDLE
    k.CreateJobObjectW.argtypes = (ctypes.c_void_p, wintypes.LPCWSTR)
    k.AssignProcessToJobObject.argtypes = (wintypes.HANDLE, wintypes.HANDLE)
    k.SetInformationJobObject.argtypes = (wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD)
    job = k.CreateJobObjectW(None, None)
    return (k, job) if job and k.AssignProcessToJobObject(job, k.GetCurrentProcess()) else None


def _children_end_with_us(on: bool) -> None:
    """While we hold a lock: when this process is stopped, the build or game it started stops too. Windows would
    leave it running with the lock free, and the next one would start beside it. After a normal end nothing is."""
    if os.name != "nt" or not (made := _job()):
        return
    import ctypes
    k, job = made
    # JOBOBJECT_EXTENDED_LIMIT_INFORMATION: LimitFlags is the DWORD after two LARGE_INTEGERs.
    info = ctypes.create_string_buffer(144 if ctypes.sizeof(ctypes.c_void_p) == 8 else 112)
    ctypes.c_uint32.from_buffer(info, 16).value = 0x2000 if on else 0  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    k.SetInformationJobObject(job, 9, info, len(info))


@contextlib.contextmanager
def _turn(queue: Path):
    """A place in the queue for a lock: yields a function that says whether nobody who still waits came earlier.
    Without it a holder that takes the lock again at once passes everyone who polls. Each waiter keeps its own
    ticket file locked, so the system frees the ticket of one that died and the next to look removes it."""
    queue.mkdir(parents=True, exist_ok=True)
    mine = queue / f"{time.time_ns():020d}-{os.getpid()}"

    def first() -> bool:
        for ticket in sorted(queue.iterdir()):
            if ticket.name >= mine.name:
                break
            try:
                if time.time() - int(ticket.name.split("-")[0]) / 1e9 < 5:
                    return False  # made a moment ago, perhaps not locked yet
                with ticket.open("a+b") as other:
                    if not _try_lock(other):
                        return False
                    _unlock(other)
                ticket.unlink()
            except (OSError, ValueError):
                continue  # gone, or being removed by another waiter
        return True

    with mine.open("a+b") as f:
        _try_lock(f)
        try:
            yield first
        finally:
            _unlock(f)
    with contextlib.suppress(OSError):  # Windows: another waiter is looking at it; the next one removes it
        mine.unlink()


def _try_lock(f) -> bool:
    try:
        if os.name == "nt":
            import msvcrt
            f.seek(0)
            msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return True
    except OSError:
        return False


def _unlock(f) -> None:
    if os.name == "nt":
        import msvcrt
        f.seek(0)
        msvcrt.locking(f.fileno(), msvcrt.LK_UNLCK, 1)
    else:
        import fcntl
        fcntl.flock(f, fcntl.LOCK_UN)


def locked(name: str):
    """Decorator: the function runs with machine_lock(name)."""
    def wrap(fn):
        @functools.wraps(fn)
        def run(*args, **kwargs):
            with machine_lock(name):
                return fn(*args, **kwargs)
        return run
    return wrap


def main() -> int:
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "path":
        print(shared(args[1]).as_posix())
        return 0
    if len(args) == 2 and args[0] == "jobs" and args[1].isdigit() and int(args[1]):
        print(build_jobs(int(args[1])))
        return 0
    if len(args) > 3 and args[0] == "lock" and args[2] == "--":
        with machine_lock(args[1]):
            # which: Windows would otherwise find System32's bash (WSL) before Git's
            return subprocess.run([shutil.which(args[3]) or args[3], *args[4:]]).returncode
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
