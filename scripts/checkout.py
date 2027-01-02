#!/usr/bin/env python3
"""What every checkout of this repository shares, so several mods can be ported at once, each in a git worktree.

A worktree has the tracked files only. What is large, slow to make or the player's own stays in the main
checkout, and a worktree reads it there: horizon/ (the engine's source), assets/ (the original mods and
their Java), the prepared game resources and the launcher's builds. Nothing here writes to horizon/.
The issue tracker is not shared: a worktree on its own branch has its own (TRACKER), committed with its mod.

  shared(rel)        this checkout's own copy when it has one, else the main checkout's
  machine_lock(name) one holder at a time on this machine, whichever checkout asks. "horizon": one build
  game_slot()        a test game's place: games run side by side, up to game_slots() of them; while a build
                     compiles, no new one starts beside BESIDE_A_BUILD others
  quiet()            the computer to oneself, for a performance test: no other game or build runs meanwhile
  build_jobs(share)  how many cores one build may use, so the player can still use the computer

Usage:
  python3 scripts/checkout.py path horizon              # where this checkout finds it
  python3 scripts/checkout.py jobs 2                    # CARGO_BUILD_JOBS for a build that gets half the cores
  python3 scripts/checkout.py build -- CMD...           # run CMD, a build, while no other checkout builds; it
                                                        # gives way to the games and the player (low priority)
  python3 scripts/checkout.py quiet -- CMD...           # run CMD, a performance test, with no other game or build
Test games need neither: the harness takes a place for each by itself.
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
BESIDE_A_BUILD = 3  # with 8 games beside it, a compile of one minute took six to eleven
SLOT_FILES = 32  # more than any computer runs games; quiet() takes them all, whatever each checkout's own limit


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


def _tracker_checkout() -> Path:
    """The checkout whose issues/, board and stop request this one works with: its own when it is on a branch, so
    a mod's tickets are committed with the mod and never show up as changes on another branch. A worktree without
    a branch (a swarm lane, wiped and refreshed from main between mods) uses the main checkout's. Read from git's
    files, not by running git: every hook asks."""
    dot_git = ROOT / ".git"
    if ROOT.resolve() == MAIN.resolve() or not dot_git.is_file():
        return MAIN if MAIN.is_dir() else ROOT
    named = dot_git.read_text(encoding="utf-8").partition("gitdir:")[2].strip()
    if sys.platform.startswith("win"):
        named = re.sub(r"^/([A-Za-z])/", r"\1:/", named)
    gitdir = ROOT / named
    try:
        on_branch = (gitdir / "HEAD").read_text(encoding="utf-8").startswith("ref:")
    except OSError:
        return MAIN
    rebasing = any((gitdir / d).is_dir() for d in ("rebase-merge", "rebase-apply"))  # its branch is back after it
    return ROOT if (on_branch or rebasing) and (ROOT / "issues" / ".schema.yaml").is_file() else MAIN


TRACKER = _tracker_checkout()


def build_jobs(share: int) -> str:
    """CARGO_BUILD_JOBS for a build that gets 1/share of the cores: cargo takes them all by default, and several
    agents build at once. The caller's own CARGO_BUILD_JOBS wins; a CI machine has nobody to leave room for."""
    cores = os.cpu_count() or 4
    return os.environ.get("CARGO_BUILD_JOBS") or str(cores if os.environ.get("CI") else max(2, cores // share))


def give_way() -> None:
    """This process, and what it starts from now on, gets the processor after the games and the player."""
    if os.name == "nt":
        import ctypes
        k = ctypes.WinDLL("kernel32")
        k.GetCurrentProcess.restype = ctypes.c_void_p
        k.SetPriorityClass(ctypes.c_void_p(k.GetCurrentProcess()), 0x4000)  # BELOW_NORMAL_PRIORITY_CLASS
    else:
        os.nice(5)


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
    with _locks_dir().joinpath(f"{name}.lock").open("a+b") as f:
        _wait_for(name, lambda: _try_lock(f), f"another checkout is using {name}")
        os.environ[HELD] = ",".join([*held, name])
        try:
            with _children_tied():
                yield
        finally:
            os.environ[HELD] = ",".join(held)
            _unlock(f)


def game_slots() -> int:
    """How many test games may run at once on this machine: they mostly wait, but each takes 1.5 GB of memory.
    REKKIT_GAMES sets it, also for the time of a build."""
    return min(SLOT_FILES, max(1, int(os.environ.get("REKKIT_GAMES") or max(2, (os.cpu_count() or 4) * 2 // 3))))


def building() -> bool:
    """Whether another process holds the build's lock right now."""
    if "horizon" in os.environ.get(HELD, "").split(","):
        return False  # ours: this game is part of the job that holds it
    with _locks_dir().joinpath("horizon.lock").open("a+b") as f:
        if not _try_lock(f):
            return True
        _unlock(f)
        return False


@contextlib.contextmanager
def game_slot():
    """One test game's place. Not inherited by child processes: each game takes its own."""
    if "quiet" in os.environ.get(HELD, "").split(","):
        yield
        return
    files = [_locks_dir().joinpath(f"game{i}.lock").open("a+b") for i in range(game_slots())]
    try:
        mine = []

        def take() -> bool:
            if os.environ.get("REKKIT_GAMES") or len(files) <= BESIDE_A_BUILD or not building():
                mine.extend(next(([f] for f in files if _try_lock(f)), []))
                return bool(mine)
            # Games already running when a build starts go on; the next ones wait until fewer than the limit are left.
            free = [f for f in files if _try_lock(f)]
            if free and len(files) - len(free) < BESIDE_A_BUILD:
                mine.append(free.pop(0))
            for f in free:
                _unlock(f)
            return bool(mine)
        _wait_for("game", take, f"{len(files)} test games are running, or {BESIDE_A_BUILD} beside a build: as many as this "
                                "computer takes (REKKIT_GAMES)")
        try:
            with _children_tied():
                yield
        finally:
            _unlock(mine[0])
    finally:
        for f in files:
            f.close()


@contextlib.contextmanager
def quiet():
    """No other test game and no build on this machine: it waits for those that run, and new ones wait for it."""
    held = os.environ.get(HELD, "")
    if "quiet" in held.split(","):
        yield
        return
    with machine_lock("horizon"):
        files = [_locks_dir().joinpath(f"game{i}.lock").open("a+b") for i in range(SLOT_FILES)]
        mine = []

        def take() -> bool:
            mine.extend([f for f in files if f not in mine and _try_lock(f)])  # keeps what is free already
            return len(mine) == len(files)
        try:
            _wait_for("game", take, "test games still run, and this needs the computer to itself")
            os.environ[HELD] += ",quiet"
            yield
        finally:
            os.environ[HELD] = os.environ[HELD].removesuffix(",quiet")
            for f in mine:
                _unlock(f)
            for f in files:
                f.close()


def _locks_dir() -> Path:
    folder = MAIN / "target" / "locks"
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def _wait_for(queue: str, take, why: str) -> None:
    """Wait in `queue`, first come first served, until `take()` succeeds."""
    with _turn(_locks_dir() / f"{queue}.queue") as first:
        said = 0.0
        while not (first() and take()):
            if time.time() - said > 300:
                print(f"[lock] waiting: {why}", file=sys.stderr, flush=True)
                said = time.time()
            time.sleep(2)


_tied = 0  # how many of this process's locks and places have children to end with us


@contextlib.contextmanager
def _children_tied():
    global _tied
    _tied += 1
    _children_end_with_us(True)
    try:
        yield
    finally:
        _tied -= 1
        if not _tied:
            _children_end_with_us(False)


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


def playing(fn):
    """Decorator: the function runs with a test game's place."""
    @functools.wraps(fn)
    def run(*args, **kwargs):
        with game_slot():
            return fn(*args, **kwargs)
    return run


def run(command: list[str]) -> int:
    """Run a command with this one's output; its exit code."""
    # Named, because Windows hands them to a windowed program (Horizon's launcher) only then: it would print nothing.
    # which: Windows would otherwise find System32's bash (WSL) before Git's
    return subprocess.run([shutil.which(command[0]) or command[0], *command[1:]], stdout=sys.stdout, stderr=sys.stderr).returncode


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
            return run(args[3:])
    if len(args) > 2 and args[0] == "build" and args[1] == "--":
        with machine_lock("horizon"):
            give_way()
            return run(args[2:])
    if len(args) > 2 and args[0] == "quiet" and args[1] == "--":
        with quiet():
            return run(args[2:])
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
