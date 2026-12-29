#!/usr/bin/env python3
"""Run cargo on a mod's hooks crate from any checkout, also a git worktree.

A hooks crate depends on ../../../horizon/crates/horizon-mod-api. A worktree's horizon/ is an empty folder
(scripts/checkout.py), so cargo cannot read it there. This copies crates/ and mods/<id>/ to
target/hooks-cargo/ with that path pointing at the main checkout's horizon/, and runs cargo on the copy;
only changed files are copied, so builds stay incremental. hooks/Cargo.lock and what `fmt` changed are copied back. The main checkout
has its own horizon/ and runs cargo on the crate itself.

Usage:
  python3 scripts/hooks_cargo.py <id> [cargo arguments, default: test]
  python3 scripts/hooks_cargo.py <id> clippy --all-targets -- -D warnings
  python3 scripts/hooks_cargo.py rekkit_hooks   (the crate every hooks crate shares)
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import checkout  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
STAGE = ROOT / "target" / "hooks-cargo"
HORIZON_PATH = re.compile(r'(path\s*=\s*")(?:\.\./)+horizon/')


def files(source: Path) -> dict[str, Path]:
    """Every file of a tree but the cargo build folders (target/ beside a Cargo.toml)."""
    found = {}
    for folder, names, leaves in os.walk(source):
        if "Cargo.toml" in leaves and "target" in names:
            names.remove("target")
        for leaf in leaves:
            path = Path(folder, leaf)
            found[path.relative_to(source).as_posix()] = path
    return found


def mirror(source: Path, dest: Path, horizon: Path) -> None:
    """Make dest the same as source, touching only what differs, with horizon's path made absolute."""
    wanted = files(source)
    for rel in files(dest).keys() - wanted.keys() if dest.is_dir() else ():
        (dest / rel).unlink()
    for rel, path in wanted.items():
        data = path.read_bytes()
        if path.name == "Cargo.toml":
            data = HORIZON_PATH.sub(lambda m: f"{m[1]}{horizon.as_posix()}/", data.decode("utf-8")).encode("utf-8")
        copy = dest / rel
        if not copy.is_file() or copy.read_bytes() != data:
            copy.parent.mkdir(parents=True, exist_ok=True)
            copy.write_bytes(data)


def main() -> int:
    if len(sys.argv) < 2 or sys.argv[1].startswith("-"):
        print(__doc__)
        return 0 if sys.argv[1:] in (["-h"], ["--help"]) else 2
    mod, command = sys.argv[1], sys.argv[2:] or ["test"]
    folder = "crates/rekkit_hooks" if mod == "rekkit_hooks" else f"mods/{mod}/hooks"
    hooks = ROOT / folder
    if not (hooks / "Cargo.toml").is_file():
        print(f"no hooks crate: {hooks}", file=sys.stderr)
        return 2
    horizon = checkout.shared("horizon")
    if not (horizon / "crates" / "horizon-mod-api" / "Cargo.toml").is_file():
        print(f"no Horizon source in {horizon}", file=sys.stderr)
        return 2
    checkout.give_way()
    crate, env = hooks, {**os.environ, "CARGO_BUILD_JOBS": checkout.build_jobs(3)}
    if horizon.resolve() != (ROOT / "horizon").resolve():
        mirror(ROOT / "crates", STAGE / "crates", horizon)
        if mod != "rekkit_hooks":
            mirror(ROOT / "mods" / mod, STAGE / "mods" / mod, horizon)
        crate = STAGE / folder
        env.setdefault("CARGO_TARGET_DIR", str(STAGE / "target"))
    # Cargo's own subcommand comes first, then the manifest, then the rest (which may hold `--`).
    code = subprocess.run(["cargo", command[0], "--manifest-path", str(crate / "Cargo.toml"), *command[1:]],
                          cwd=crate, env=env).returncode
    if crate != hooks and command[0] == "fmt":  # it formatted the copy
        for rel, path in files(crate / "src").items():
            if path.read_bytes() != (hooks / "src" / rel).read_bytes():
                shutil.copyfile(path, hooks / "src" / rel)
                print(f"formatted {(hooks / 'src' / rel).relative_to(ROOT).as_posix()}")
    lock = crate / "Cargo.lock"
    if crate != hooks and lock.is_file():
        target = hooks / "Cargo.lock"
        if not target.is_file() or target.read_bytes() != lock.read_bytes():
            shutil.copyfile(lock, target)
    return code


if __name__ == "__main__":
    sys.exit(main())
