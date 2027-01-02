#!/usr/bin/env python3
"""prune_builds.py BUILD_ROOT [--keep N] [--dry]: keep the N newest builds (default 3) of each set of mods.

A build is about 400 MB, and every change of code makes one. native_build.sh runs this after each build. A build that a
game is running is left for the next time. Horizon's own versions (nightly-*) are never touched.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import checkout  # noqa: E402


def builds(root: Path) -> dict[tuple[str, ...], list[Path]]:
    """Finished builds by their mods, newest first."""
    found: dict[tuple[str, ...], list[Path]] = {}
    for record in [*(root / "launcher" / "versions").glob("native-*/native-mods.json"), *(root / "data-builds").glob("native-data-*/native-mods.json")]:
        try:
            mods = tuple(sorted(m["id"] for m in json.loads(record.read_text(encoding="utf-8"))["mods"]))
        except (OSError, ValueError, KeyError):
            continue  # being made, or not a build of ours
        found.setdefault(mods, []).append(record.parent)
    for those in found.values():
        those.sort(key=lambda p: (p / "native-mods.json").stat().st_mtime, reverse=True)
    return found


def running(build: Path) -> bool:
    """Whether a game runs from it: Windows then refuses to open a program or library of it for writing. A data build
    shares its libraries with the build it came from, so this sees a game of either. Elsewhere a running game keeps
    its files when they are deleted."""
    if os.name != "nt":
        return False
    for path in [*build.glob("*.exe"), *build.glob("*.dll")]:
        try:
            with path.open("r+b"):
                pass
        except OSError:
            return True
    return False


def remove(build: Path, root: Path) -> bool:
    """Horizon's launcher removes its own; the data builds are ours."""
    if build.parent.name == "data-builds":
        shutil.rmtree(build, ignore_errors=True)
        return not build.exists()
    exe = root / "horizon-target" / "debug" / ("horizon-launcher.exe" if os.name == "nt" else "horizon-launcher")
    env = {**os.environ, "HORIZON_LAUNCHER_HOME": str(root / "launcher"), "HORIZON_HOME": str(root / "launcher-game"),
           "HORIZON_TELEMETRY_URL": "off", "HORIZON_LAUNCHER_NO_SELF_UPDATE": "1"}
    r = subprocess.run([str(exe), "remove", build.name], env=env, capture_output=True, text=True, errors="replace")
    if r.returncode:
        print(f"[prune] {build.name}: {(r.stderr + r.stdout).strip()[-300:]}", file=sys.stderr)
    return r.returncode == 0 and not build.exists()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("root", type=Path)
    parser.add_argument("--keep", type=int, default=3)
    parser.add_argument("--dry", action="store_true", help="only say what would go")
    args = parser.parse_args()
    if args.keep < 1:
        parser.error("--keep: at least 1")
    gone = 0
    with checkout.machine_lock("builds"):
        for mods, those in sorted(builds(args.root).items()):
            for build in those[args.keep:]:
                if args.dry:
                    print(f"[prune] would remove {build.name} ({'+'.join(mods)})")
                elif running(build):
                    print(f"[prune] {build.name} is being played; left for the next time")
                else:
                    gone += remove(build, args.root)
    if gone:
        print(f"[prune] removed {gone} old build(s); the {args.keep} newest of each set of mods stay")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
