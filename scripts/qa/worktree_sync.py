#!/usr/bin/env python3
"""Crash-safe worktree manager and file sync for multi-lane `make workmax-turbo`.

Guarantees zero work is left stranded on a secondary drive (e.g. X:/rekkit-workmax-b) if a worker
dies, stops, or the machine reboots:
  - `rescue`: copies all modified/untracked mod, planning, issue, and inbox files back into main
              (never overwrites a newer dirty file in main; logs any conflict).
  - `ensure`: rescues any stranded edits from an existing worktree first, then ensures the worktree
              exists on the target drive at current HEAD with `.env` synced.
  - `queue-split`: splits the live unclaimed incomplete mod queue into two disjoint mod lists
              (`LANE_A` and `LANE_B`) for two parallel workmax lanes.
"""
from __future__ import annotations

import argparse
import datetime
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time

ALLOWED_PREFIXES = (
    "mods/",
    "planning/mods/",
    "issues/",
    "target/fleet/inbox/",
    "target/fleet/progress/",
)
APPEND_LINE_FILES = (
    "tmp/qa/swarm-completed.txt",
    "tmp/qa/workmax-pending-finish.txt",
)


def git(cwd: pathlib.Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["git", "-C", str(cwd), *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )


def dirty_files(repo: pathlib.Path) -> set[str]:
    r = git(repo, "status", "--porcelain", "-uall")
    out: set[str] = set()
    if r.returncode != 0:
        return out
    for line in r.stdout.splitlines():
        if len(line) < 4:
            continue
        raw = line[3:].strip()
        if " -> " in raw:
            raw = raw.split(" -> ", 1)[1].strip()
        raw = raw.strip('"').replace("\\", "/")
        if raw:
            out.add(raw)
    return out


def mod_matches(rel: str, mods: set[str]) -> bool:
    if not mods:
        return True
    if rel.startswith(("issues/", "target/fleet/inbox/", "target/fleet/progress/")):
        return True
    for m in mods:
        if rel.startswith(f"mods/{m}/") or rel.startswith(f"planning/mods/{m}"):
            return True
    return False


def cmd_rescue(wt: pathlib.Path, main: pathlib.Path, mods: set[str]) -> int:
    if not wt.is_dir():
        print(f"[sync] worktree not present yet ({wt}); nothing to rescue.")
        return 0
    if wt.resolve() == main.resolve():
        return 0

    wt_dirty = dirty_files(wt)
    main_dirty = dirty_files(main)
    copied = 0
    conflicts: list[str] = []

    # Also include ignored target/fleet/{inbox,progress} files created in the worktree.
    candidates = set(wt_dirty)
    for extra in ("target/fleet/inbox", "target/fleet/progress"):
        d = wt / extra
        if d.is_dir():
            for p in d.rglob("*"):
                if p.is_file():
                    candidates.add(p.relative_to(wt).as_posix())

    # Also skip submodule root entries so graduated mod submodules are never synced as files
    sub_roots: set[str] = set()
    gm = main / ".gitmodules"
    if gm.is_file():
        for ln in gm.read_text(encoding="utf-8", errors="replace").splitlines():
            mm = re.match(r"^\s*path\s*=\s*(.+?)\s*$", ln)
            if mm:
                sub_roots.add(mm.group(1).replace("\\", "/").strip("/"))

    for rel in sorted(candidates):
        if rel in sub_roots or any(rel.startswith(sr + "/") for sr in sub_roots):
            continue
        if not rel.startswith(ALLOWED_PREFIXES):
            continue
        if not mod_matches(rel, mods):
            continue
        src = wt / rel
        if not src.is_file():
            continue
        dst = main / rel
        if rel in main_dirty and dst.is_file():
            # Never clobber a newer dirty edit in main.
            if dst.stat().st_mtime > src.stat().st_mtime + 1.0:
                conflicts.append(rel)
                continue
        dst.parent.mkdir(parents=True, exist_ok=True)
        if dst.is_file() and dst.stat().st_size == src.stat().st_size and abs(dst.stat().st_mtime - src.stat().st_mtime) < 0.5:
            continue
        shutil.copy2(src, dst)
        copied += 1

    # Merge append-only marker files without clobbering Lane A.
    for rel in APPEND_LINE_FILES:
        src = wt / rel
        if not src.is_file():
            continue
        dst = main / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        existing = set(dst.read_text(encoding="utf-8", errors="replace").splitlines()) if dst.is_file() else set()
        additions = [ln for ln in src.read_text(encoding="utf-8", errors="replace").splitlines() if ln.strip() and ln not in existing]
        if additions:
            with dst.open("a", encoding="utf-8") as fh:
                for ln in additions:
                    fh.write(ln + "\n")
            copied += len(additions)

    log_path = main / "tmp" / "qa" / "worktree-sync.log"
    log_path.parent.mkdir(parents=True, exist_ok=True)
    ts = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    msg = f"[{ts}] rescue {wt} -> {main}: synced={copied}, conflicts={len(conflicts)}"
    if conflicts:
        msg += f" ({', '.join(conflicts[:5])})"
    with log_path.open("a", encoding="utf-8") as fh:
        fh.write(msg + "\n")
    print(msg)
    return 0


def _target_ref(main: pathlib.Path) -> str:
    for ref in ("origin/main", "HEAD"):
        r = git(main, "rev-parse", "--verify", ref)
        if r.returncode == 0 and r.stdout.strip():
            return r.stdout.strip()
    return "HEAD"


def _normalize_windows_gitdir(wt: pathlib.Path, main: pathlib.Path) -> None:
    """Convert MSYS2 `/c/...` paths in worktree .git files to `C:/...` so both MSYS2 git and Git for Windows work."""
    if os.name != "nt":
        return
    dot_git = wt / ".git"
    if not dot_git.is_file():
        return
    txt = dot_git.read_text(encoding="utf-8", errors="replace")
    fixed = re.sub(r"gitdir:\s*/([A-Za-z])/", lambda m: f"gitdir: {m.group(1).upper()}:/", txt)
    if fixed != txt:
        dot_git.write_text(fixed, encoding="utf-8", newline="\n")
    # Also normalize the reverse gitdir pointer under main/.git/worktrees/<name>/gitdir
    m = re.search(r"gitdir:\s*(.+)", fixed)
    if m:
        rev = pathlib.Path(m.group(1).strip()) / "gitdir"
        if rev.is_file():
            rtxt = rev.read_text(encoding="utf-8", errors="replace")
            rfixed = re.sub(r"^/([A-Za-z])/", lambda mm: f"{mm.group(1).upper()}:/", rtxt.strip()) + "\n"
            if rfixed != rtxt:
                rev.write_text(rfixed, encoding="utf-8", newline="\n")


def cmd_ensure(wt: pathlib.Path, main: pathlib.Path) -> int:
    target = _target_ref(main)
    if wt.is_dir() and (wt / ".git").exists():
        _normalize_windows_gitdir(wt, main)
        cmd_rescue(wt, main, set())
        # Refresh worktree cleanly to origin/main (or HEAD) after rescuing dirty files.
        r = git(wt, "checkout", "--detach", "--force", target)
        if r.returncode != 0:
            print(f"[sync] warning: could not advance {wt} to {target[:8]}: {r.stderr.strip()}", file=sys.stderr)
        else:
            git(wt, "clean", "-fd", "mods", "planning/mods", "issues")
            print(f"[sync] refreshed {wt} at {target[:8]}")
    else:
        wt.parent.mkdir(parents=True, exist_ok=True)
        git(main, "worktree", "prune")
        r = git(main, "worktree", "add", "--detach", str(wt), target)
        if r.returncode != 0:
            print(f"ERROR: git worktree add failed: {r.stderr.strip()}", file=sys.stderr)
            return 1
        _normalize_windows_gitdir(wt, main)
        print(f"[sync] created worktree {wt} at {target[:8]} (0 MB on C:)")
    _normalize_windows_gitdir(wt, main)

    # Mirror .env so CARGO_TARGET_DIR stays on X:
    env_src = main / ".env"
    env_dst = wt / ".env"
    if env_src.is_file() and not env_dst.is_file():
        shutil.copy2(env_src, env_dst)
    # Mirror local Claude settings (gitignored) so MCPs/hooks match.
    local_src = main / ".claude" / "settings.local.json"
    local_dst = wt / ".claude" / "settings.local.json"
    if local_src.is_file():
        local_dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(local_src, local_dst)
    # Link gitignored assets/ via zero-byte junction/symlink so Java decompiles work in the worktree.
    assets_src = main / "assets"
    assets_dst = wt / "assets"
    if assets_src.is_dir() and not assets_dst.exists():
        if os.name == "nt":
            subprocess.run(["cmd", "/c", "mklink", "/J", str(assets_dst), str(assets_src)], capture_output=True)
        else:
            assets_dst.symlink_to(assets_src, target_is_directory=True)
    return 0


def cmd_queue_split(main: pathlib.Path, lane_a_n: int, lane_b_n: int) -> int:
    sys.path.insert(0, str(main / "scripts" / "fleet"))
    sys.path.insert(0, str(main / "scripts"))
    try:
        import tracker
    except Exception:
        tracker = None

    qa = main / "tmp" / "qa"
    completed = set()
    for fp in (qa / "swarm-completed.txt", qa / "swarm-needs-live.txt"):
        if fp.is_file():
            for line in fp.read_text(encoding="utf-8", errors="replace").splitlines():
                name = line.strip().split()[0].rstrip(":,") if line.strip() else ""
                if name and not name.startswith("#"):
                    completed.add(name)

    priority_name_map = {
        "redpower 2": "rustpower_2",
        "rustpower 2": "rustpower_2",
        "buildrust": "buildrust",
        "industrialcraft 2": "inrustrialcraft_2",
        "inrustrialcraft 2": "inrustrialcraft_2",
        "equivalent exchange 2": "equivalent_rust_2",
        "equivalent rust 2": "equivalent_rust_2",
        "rustyrails": "rustyrails",
        "railcraft": "rustyrails",
        "thermal expansion": "thermal_rustpansion",
        "forestry": "forestry",
        "rustbm (icbm) & voltz/mekanism companions": "icbm",
        "blood rust (blood magic) & agrarian skies 2 suite": "blood_magic",
    }
    priority_order: list[str] = []
    prio_file = main / "planning" / "priority.md"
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
            pass

    skip = {
        "rekkit_core",
        "agrarian_skies_2_triage",
        "enderstorage",
        "computercraft",
        "not_enough_items",
        "applied_energistics",
    }
    if os.environ.get("REKKIT_NO_CLAIMS") != "1":
        try:
            import mod_claim as _mc
            _claims = _mc.fetch_claims()
            _ident = _mc.local_identity()
            for _cm, _info in _claims.items():
                if not _info.get("expired") and not _mc.is_same_owner(_info, _ident):
                    skip.add(_cm)
        except Exception:
            pass

    queue: list[str] = []

    def add(mod_id: str) -> None:
        if not mod_id or mod_id in skip or mod_id in completed or mod_id in queue:
            return
        e = epics.get(mod_id)
        if e and e.get("status") in ("closed", "deferred", "blocked"):
            return
        queue.append(mod_id)

    if active:
        add(active)
    for m in priority_order:
        add(m)
    if epics:
        ordered = sorted(epics.items(), key=lambda kv: (kv[1].get("priority", 99), kv[1].get("created_at", ""), kv[0]))
        for mod_id, _ in ordered:
            add(mod_id)

    lane_a = queue[:lane_a_n]
    lane_b = queue[lane_a_n : lane_a_n + lane_b_n]
    print(f"LANE_A={' '.join(lane_a)}")
    print(f"LANE_B={' '.join(lane_b)}")
    return 0


def _pid_alive(pid: int) -> bool:
    if pid <= 0:
        return False
    if os.name == "nt":
        try:
            import ctypes
            PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
            h = ctypes.windll.kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, int(pid))
            if not h:
                return False
            code = ctypes.c_ulong()
            ok = ctypes.windll.kernel32.GetExitCodeProcess(h, ctypes.byref(code))
            ctypes.windll.kernel32.CloseHandle(h)
            return bool(ok and code.value == 259)  # STILL_ACTIVE
        except Exception:
            return False
    try:
        os.kill(pid, 0)
        return True
    except OSError:
        return False


def _lane_claims_path(main: pathlib.Path) -> pathlib.Path:
    p = main / "target" / "locks" / "lane-claims.json"
    p.parent.mkdir(parents=True, exist_ok=True)
    return p


def _load_live_lanes(path: pathlib.Path) -> dict[str, dict]:
    if not path.is_file():
        return {}
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    if not isinstance(raw, dict):
        return {}
    now = time.time()
    live: dict[str, dict] = {}
    for lane_id, info in raw.items():
        if not isinstance(info, dict):
            continue
        pid = int(info.get("pid") or 0)
        updated = float(info.get("updated") or 0)
        # Keep only lanes whose owner PID is still alive (and touched within 24h).
        if _pid_alive(pid) and (now - updated) < 86400:
            live[str(lane_id)] = info
    return live


def cmd_lane_claim(main: pathlib.Path, lane: str, pid: int, mods: list[str], worktree: str) -> int:
    sys.path.insert(0, str(main / "scripts"))
    import checkout
    real_pid = pid if pid > 0 else os.getppid()
    with checkout.machine_lock("lane-claims"):
        path = _lane_claims_path(main)
        live = _load_live_lanes(path)
        if mods:
            live[lane] = {"pid": real_pid, "worktree": worktree, "mods": mods, "updated": time.time()}
        else:
            live.pop(lane, None)
        path.write_text(json.dumps(live, indent=2) + "\n", encoding="utf-8")
    return 0


def cmd_lane_others(main: pathlib.Path, lane: str) -> int:
    sys.path.insert(0, str(main / "scripts"))
    import checkout
    with checkout.machine_lock("lane-claims"):
        path = _lane_claims_path(main)
        live = _load_live_lanes(path)
        others: list[str] = []
        for lid, info in live.items():
            if lid == lane:
                continue
            for m in info.get("mods") or []:
                if m and m not in others:
                    others.append(str(m))
        print(" ".join(others))
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest="cmd", required=True)

    p_rescue = sub.add_parser("rescue", help="Sync dirty mod/issue/inbox files from worktree back to main")
    p_rescue.add_argument("--path", required=True)
    p_rescue.add_argument("--main", required=True)
    p_rescue.add_argument("--mods", default="")

    p_ensure = sub.add_parser("ensure", help="Rescue stranded edits, then ensure worktree exists at HEAD")
    p_ensure.add_argument("--path", required=True)
    p_ensure.add_argument("--main", required=True)

    p_split = sub.add_parser("queue-split", help="Split live mod queue into disjoint LANE_A and LANE_B")
    p_split.add_argument("--main", required=True)
    p_split.add_argument("--lane-a", type=int, default=3)
    p_split.add_argument("--lane-b", type=int, default=3)

    p_lclaim = sub.add_parser("lane-claim", help="Record or release active mods for a local worktree lane")
    p_lclaim.add_argument("--main", required=True)
    p_lclaim.add_argument("--lane", required=True)
    p_lclaim.add_argument("--pid", type=int, default=0, help="Owner PID (0 = auto-detect real Win32/POSIX parent PID)")
    p_lclaim.add_argument("--mods", default="")
    p_lclaim.add_argument("--worktree", default="")

    p_lothers = sub.add_parser("lane-others", help="Print mods currently claimed by other live local lanes")
    p_lothers.add_argument("--main", required=True)
    p_lothers.add_argument("--lane", default="")

    args = ap.parse_args()
    if args.cmd == "rescue":
        mods = {m.strip() for m in re.split(r"[\s,]+", args.mods) if m.strip()}
        return cmd_rescue(pathlib.Path(args.path), pathlib.Path(args.main), mods)
    if args.cmd == "ensure":
        return cmd_ensure(pathlib.Path(args.path), pathlib.Path(args.main))
    if args.cmd == "queue-split":
        return cmd_queue_split(pathlib.Path(args.main), args.lane_a, args.lane_b)
    if args.cmd == "lane-claim":
        mods = [m.strip() for m in re.split(r"[\s,]+", args.mods) if m.strip()]
        return cmd_lane_claim(pathlib.Path(args.main), args.lane, args.pid, mods, args.worktree)
    if args.cmd == "lane-others":
        return cmd_lane_others(pathlib.Path(args.main), args.lane)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
