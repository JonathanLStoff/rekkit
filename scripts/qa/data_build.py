#!/usr/bin/env python3
"""data_build.py MOD[+MOD...] TAG BUILD_ROOT: a game for a change of data alone, without compiling.

When a finished build on TAG holds exactly these mods' code as it is now, and only their data/ or assets/ files
(recipes, tags, loot, models, textures, language) differ, that build with the new files is the build a compile would
make: the game checks the code libraries against its record when it starts and reads the rest from
horizon-native-mods/<id>/. This makes that copy (the large files are hard links) in BUILD_ROOT/data-builds/ and prints
its folder. It also prints a build that already matches in full.

Exit 3, with the reason, when it must be compiled: Rust, a Cargo.toml or the manifest (so also the version) changed,
or there is no build to start from. native_build.sh calls this before it waits for its turn.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import checkout  # noqa: E402

DATA = ("data/", "assets/")
LINKED = 1 << 20  # files this large, and everything in a subfolder, are hard links: nothing writes to them
STILL_INCLUDES = re.compile(rb"\binclude(?:_str|_bytes)?!\s*\(")  # package_hooks.py inlines the plain ones


def tree(folder: Path) -> dict[str, bytes]:
    """Every file of a packaged mod, by its path; a lock file is written by the tools, not by us."""
    return {p.relative_to(folder).as_posix(): p.read_bytes() for p in folder.rglob("*")
            if p.is_file() and p.name != "Cargo.lock"}


def code(files: dict[str, bytes]) -> dict[str, bytes]:
    return {name: body.replace(b"\r\n", b"\n") for name, body in files.items() if not name.startswith(DATA)}


def data(files: dict[str, bytes]) -> dict[str, bytes]:
    return {name: body for name, body in files.items() if name.startswith(DATA)}


def packaged(mods: list[str], revision: str, folder: Path) -> dict[str, dict[str, bytes]]:
    """The mods as a build would get them, made in a folder of our own: another build may be reading target/package."""
    for mod in mods:
        r = subprocess.run([sys.executable, str(ROOT / "scripts" / "package_hooks.py"), mod, revision], cwd=ROOT,
                           capture_output=True, text=True, env={**os.environ, "REKKIT_PACKAGE_DIR": str(folder)})
        if r.returncode:
            raise SystemExit((r.stdout + r.stderr).strip()[-2000:])
    return {mod: tree(folder / mod) for mod in mods}


def finished_builds(root: Path, mods: list[str], tag: str) -> list[Path]:
    """The builds on `tag` with exactly these mods, newest first."""
    found = []
    for record in [*(root / "launcher" / "versions").glob("native-*/native-mods.json"), *(root / "data-builds").glob("*/native-mods.json")]:
        try:
            made = json.loads(record.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        whole = record.with_name(".installed").exists()  # the launcher writes it last
        if whole and made.get("base") == tag and sorted(m["id"] for m in made.get("mods", [])) == sorted(mods):
            found.append(record.parent)
    return sorted(found, key=lambda p: (p / "native-mods.json").stat().st_mtime, reverse=True)


def link(source: str, dest: str) -> None:
    """A hard link, which reads nothing: a build has 4,000 small files, and reading them the first time (with a virus
    scanner looking) took minutes. The few small files at the top (the records) are real copies."""
    if not Path(source, "..", "native-mods.json").exists() or os.path.getsize(source) >= LINKED:
        try:
            os.link(source, dest)
            return
        except OSError:
            pass  # another drive, or a file system without links
    shutil.copy2(source, dest)


def refreshed(base: Path, mods: dict[str, dict[str, bytes]], folder: Path) -> Path:
    """`base` with the mods' own data."""
    digest = hashlib.sha256((base / "native-mods.json").read_bytes())
    for mod, files in sorted(mods.items()):
        for name, body in sorted(data(files).items()):
            digest.update(f"{mod}/{name}\0{len(body)}\0".encode() + body)
    def copied(at: str, names: list[str]) -> list[str]:
        return list(mods) if Path(at) == base / "horizon-native-mods" else []  # written below, with their own data

    dest = folder / f"native-data-{digest.hexdigest()[:12]}"
    if (dest / ".installed").is_file():
        os.utime(dest / "native-mods.json")  # the newest again
        return dest
    folder.mkdir(parents=True, exist_ok=True)
    making = Path(tempfile.mkdtemp(prefix="making-", dir=folder))
    try:
        built = making / "build"
        shutil.copytree(base, built, copy_function=link, ignore=copied)
        for mod, files in mods.items():
            target = built / "horizon-native-mods" / mod
            shutil.copytree(base / "horizon-native-mods" / mod, target, ignore=lambda at, _, top=base / "horizon-native-mods" / mod:
                            ["data", "assets"] if Path(at) == top else [])
            for name, body in data(files).items():
                path = target / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(body)
        os.utime(built / "native-mods.json")
        if dest.exists():
            shutil.rmtree(dest)  # an unfinished one
        built.rename(dest)
    finally:
        shutil.rmtree(making, ignore_errors=True)
    return dest


def build(mods: list[str], tag: str, root: Path) -> tuple[Path | None, str]:
    """The build to use and what it is, or None and why it must be compiled."""
    # Pruning (prune_builds.py) must not take the build we copy from.
    with checkout.machine_lock("builds"):
        bases = finished_builds(root, mods, tag)
        if not bases:
            return None, f"no build of {'+'.join(mods)} on {tag} to start from"
        with tempfile.TemporaryDirectory(prefix="rekkit-package-") as temp:
            now = packaged(mods, tag.rsplit("-", 1)[-1], Path(temp))
        if odd := next((f"{mod}/{name}" for mod, files in now.items() for name, body in files.items()
                        if name.endswith(".rs") and STILL_INCLUDES.search(body)), None):
            return None, f"{odd} compiles a file in"
        differs, same_code = "", None
        for base in bases:  # the newest first; an older one that is already right beats another copy
            then = {mod: tree(base / "horizon-native-mods" / mod) for mod in mods}
            changed = next((f"{mod}/{name}" for mod in mods for name in sorted(code(now[mod]).keys() | code(then[mod]).keys())
                            if code(now[mod]).get(name) != code(then[mod]).get(name)), None)
            if changed:
                differs = differs or f"{changed} is not as in the last build"
            elif all(data(now[mod]) == data(then[mod]) for mod in mods):
                os.utime(base / "native-mods.json")
                return base, "nothing changed since this build"
            else:
                same_code = same_code or base
        if not same_code:
            return None, differs
        try:
            return refreshed(same_code, now, root / "data-builds"), f"only data changed: no compile (code from {same_code.name})"
        except OSError as exc:  # a full drive, a file in use: a compile still works
            return None, f"could not copy {same_code.name}: {exc}"


def main() -> int:
    if len(sys.argv) != 4 or sys.argv[1].startswith("-"):
        print(__doc__)
        return 0 if sys.argv[1:] in (["-h"], ["--help"]) else 2
    began = time.time()
    made, why = build(sys.argv[1].split("+"), sys.argv[2], Path(sys.argv[3]))
    print(f"[data build] {why} ({time.time() - began:.0f} s)", file=sys.stderr)
    if not made:
        return 3
    print(made.as_posix())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
