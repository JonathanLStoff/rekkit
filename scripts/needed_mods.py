#!/usr/bin/env python3
"""needed_mods.py MOD[+MOD...] [DIR]: the mods of other people that MOD cannot run without ([dependencies] in its horizon-mod.toml).

Ours come from mods/ (`--ours` prints them, their own needs too). With DIR, puts each one's newest build for Minecraft 26.4.1 from Horizon's list in DIR/<id>, checked against the listed
sha256, so the game is built with it as a player's is. Without DIR, prints their ids.
"""
import hashlib
import io
import shutil
import sys
import tomllib
import urllib.request
import zipfile
from pathlib import Path

import pack_hpack

ROOT = Path(__file__).resolve().parents[1]


def needed(mod_id: str) -> list[str]:
    manifest = ROOT / "mods" / mod_id / "content" / "horizon-mod.toml"
    if not manifest.is_file():
        return []
    rows = tomllib.loads(manifest.read_text(encoding="utf-8")).get("dependencies", {})
    return [i for i, row in rows.items() if not (isinstance(row, dict) and row.get("optional"))]


def theirs(mods: str) -> list[str]:
    return sorted({i for mod in mods.split("+") for i in needed(mod) if not (ROOT / "mods" / i / "content").is_dir()})


def ours(mods: str) -> list[str]:
    asked = mods.split("+")
    found = list(asked)
    for mod in found:
        found += [i for i in needed(mod) if i not in found and (ROOT / "mods" / i / "content").is_dir()]
    return found[len(asked):]


def fetch(mod: dict, folder: Path) -> None:
    kept = ROOT / "target" / "needed" / f"{mod['id']}-{mod['version']}.hmod"
    if not kept.is_file():
        with urllib.request.urlopen(mod["url"], timeout=60) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() != mod["sha256"]:
            raise SystemExit(f"{mod['id']} {mod['version']}: the file is not the one Horizon lists")
        kept.parent.mkdir(parents=True, exist_ok=True)
        kept.write_bytes(data)
    data = kept.read_bytes()
    if hashlib.sha256(data).hexdigest() != mod["sha256"]:
        raise SystemExit(f"{kept}: not the file Horizon lists; delete it and run this again")
    out = folder / mod["id"]
    if out.exists():
        shutil.rmtree(out)
    with zipfile.ZipFile(io.BytesIO(data)) as zf:
        zf.extractall(out)


def main() -> None:
    if sys.argv[1] == "--ours":
        print("\n".join(ours(sys.argv[2])))
        return
    ids = theirs("+".join([sys.argv[1], *ours(sys.argv[1])]))
    if not sys.argv[2:]:
        print("\n".join(ids))
        return
    found = pack_hpack.resolve_external_mods(ids, "26.4.1", pack_hpack.REGISTRY_INDEX_URL)
    missing = set(ids) - {m["id"] for m in found if "url" in m}
    if missing:
        raise SystemExit(f"Horizon lists no 26.4.1 build of {', '.join(sorted(missing))}")
    for mod in found:
        fetch(mod, Path(sys.argv[2]))


if __name__ == "__main__":
    main()
