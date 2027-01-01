#!/usr/bin/env python3
"""Pack every mod into one file the Horizon launcher's Import button takes, for internal testing.

python scripts/internal_pack.py <folder of .hmod files> <out.mrpack>

A .hpack only lists mods Horizon has accepted, by version and hash. This one carries the files themselves, so it can hold
the original-texture builds: a .mrpack without a mod loader, which the launcher imports as a new instance.
It holds other authors' artwork and mods: for the internal draft release only.
"""
import hashlib
import json
import sys
import tomllib
import urllib.request
import zipfile
from pathlib import Path

import pack_hpack

GAME = "26.4.1"
NAME = "Rekkit internal test"


def ours(folder):
    """Mod id -> (version, data) of each .hmod in the folder."""
    found = {}
    for path in sorted(folder.glob("*.hmod")):
        with zipfile.ZipFile(path) as package:
            manifest = tomllib.loads(package.read("horizon-mod.toml").decode("utf-8"))
        if manifest["id"] in found:
            sys.exit(f"{folder} holds two versions of {manifest['id']}: {found[manifest['id']][0]} and {manifest['version']}")
        found[manifest["id"]] = manifest["version"], path.read_bytes()
    return found


def theirs(ids):
    """Mod id -> (version, data) of other people's mods, from Horizon's registry."""
    found = {}
    for mod in pack_hpack.resolve_external_mods(ids, GAME, pack_hpack.REGISTRY_INDEX_URL):
        if "url" not in mod:
            sys.exit(f"Horizon's index has no {mod['id']} for Minecraft {GAME}, or could not be read")
        with urllib.request.urlopen(mod["url"], timeout=60) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() != mod["sha256"]:
            sys.exit(f"{mod['id']} {mod['version']}: the download does not match the registry's sha256")
        found[mod["id"]] = mod["version"], data
    return found


def pack(folder, out):
    mods = ours(folder)
    if not mods:
        sys.exit(f"no .hmod files in {folder}")
    mods |= theirs([i for i in pack_hpack.PACK_PROFILES["all"]["external_ids"] if i not in mods])
    index = {"formatVersion": 1, "game": "minecraft", "versionId": "1", "name": NAME, "summary": f"{len(mods)} mods",
             "files": [], "dependencies": {"minecraft": GAME}}
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as file:
        file.writestr("modrinth.index.json", json.dumps(index, indent=2))
        file.writestr("overrides/horizon-mods.txt", "".join(f"mod.{i}:true\n" for i in sorted(mods)))
        for mod_id, (version, data) in sorted(mods.items()):
            file.writestr(f"overrides/horizon-mods/{mod_id}-{version}.hmod", data, zipfile.ZIP_STORED)
            print(f"{mod_id} {version}")
    print(f"{out.name}: {len(mods)} mods, {out.stat().st_size >> 20} MiB")
    return len(mods)


if __name__ == "__main__":
    pack(Path(sys.argv[1]), Path(sys.argv[2]))
