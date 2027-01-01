#!/usr/bin/env python3
"""Draw a finished permission mod's item textures with the drawing kit (texture_kit.py), in the background of `make workit`.

A mod waiting for it has "asset_status": "pending" in rekkit-release.json. Only item names go in: no AI, no original picture.
The original mods' archives are looked up under REKKIT_JARS (a folder holding assets/<pack>/...), else under this checkout.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts" / "qa")]
import mod_license  # noqa: E402

STOP = ROOT / "tmp" / "qa" / "item-assets.stop"
JARS = Path(os.environ.get("REKKIT_JARS") or ROOT)
ASSET_VERSION = 3  # raise it when this process changes, and describe the new one in VERSIONS
VERSIONS = ROOT / "planning" / "asset-versions.json"


def release(mod):
    path = ROOT / "mods" / mod / "rekkit-release.json"
    try:
        return path, json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return path, None


def set_status(mod, status):
    path, data = release(mod)
    if data is None and path.is_file():
        return
    data = data or {}
    data["asset_status"] = status
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def pending():
    return [p.parent.name for p in sorted((ROOT / "mods").glob("*/rekkit-release.json"))
            if (release(p.parent.name)[1] or {}).get("asset_status") == "pending"]


def mark_generated(mod, outs):
    for path in (ROOT / "mods" / mod / "asset-map.json", ROOT / "planning" / "mod-meta" / mod / "asset-map.json"):
        if not path.is_file():
            continue
        amap = json.loads(path.read_text(encoding="utf-8"))
        kept = [e for e in amap.get("generated", []) if e.get("out") not in outs]
        amap["generated"] = kept + [{"out": o, "origin": "generated", "method": "texture-kit"} for o in sorted(outs)]
        path.write_text(json.dumps(amap, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def record_version(mod):
    data = json.loads(VERSIONS.read_text(encoding="utf-8"))
    data["mods"].setdefault(mod, {"released": None})["working"] = ASSET_VERSION
    data["mods"] = dict(sorted(data["mods"].items()))
    VERSIONS.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def original_id(mod):
    return (release(mod)[1] or {}).get("original_id") or mod


def archives(mod):
    """(archives that are this mod's, every archive)."""
    every = sorted(p for p in (JARS / "assets").rglob("*") if p.suffix.lower() in (".zip", ".jar"))
    named = []
    for path in (ROOT / "mods" / mod / "asset-map.json", ROOT / "planning" / "mod-meta" / mod / "asset-map.json"):
        if path.is_file():
            for entry in json.loads(path.read_text(encoding="utf-8")).get("source_archives", []):
                named += [p for p in sorted(JARS.glob(str(entry))) if p.is_file()]
    stem = original_id(mod).split("_")[0].lower()
    return named + [p for p in every if stem in p.name.lower()], every


def sprites(mod):
    """Texture name -> (item, sprite), for the mod's own item textures whose contract names an original picture."""
    assets = ROOT / "mods" / mod / "content" / "assets" / mod
    found = {}
    for folder in sorted((ROOT / "planning" / "mods").glob(mod + ".contract*")):
        for path in sorted(folder.glob("*.json")):
            data = json.loads(path.read_text(encoding="utf-8"))
            sprite = data.get("sprite") if isinstance(data, dict) else None
            sprite = sprite[0] if isinstance(sprite, list) and sprite else sprite
            if not isinstance(sprite, str) or ".png" not in sprite:
                continue
            texture = path.stem
            model = assets / "models" / "item" / f"{path.stem}.json"
            if model.is_file():
                layer = json.loads(model.read_text(encoding="utf-8")).get("textures", {}).get("layer0", "")
                if not layer.startswith(f"{mod}:item/"):
                    continue
                texture = layer.split("/", 1)[1]
            if (assets / "textures" / "item" / f"{texture}.png").is_file():
                found.setdefault(texture, (path.stem, sprite))
    return found


def originals(mod, wanted=None):
    """Texture name -> (item, its picture cut out of the original mod's archive), for sprites(mod) or the given ones."""
    import io
    import zipfile

    from PIL import Image

    wanted = sprites(mod) if wanted is None else wanted
    sheets, listed, found = {}, {}, {}
    mine, every = archives(mod) if wanted else ([], [])
    old = original_id(mod)

    def names(archive):
        if archive not in listed:
            try:
                with zipfile.ZipFile(archive) as z:
                    listed[archive] = z.namelist()
            except zipfile.BadZipFile:
                listed[archive] = []
        return listed[archive]

    def sheet_for(member):
        renamed = member.replace(mod, old).replace(mod.split("_")[0], old.split("_")[0])
        wants = [v for m in (member, renamed) for v in (m, m.replace("item/", "textures/items/", 1))]
        for archive in mine + (every if member.count("/") >= 2 else []):
            for want in wants:
                entry = next((n for n in names(archive) if n == want or n.endswith("/" + want)), None)
                if entry:
                    with zipfile.ZipFile(archive) as z:
                        return Image.open(io.BytesIO(z.read(entry))).convert("RGBA")
        return None

    for texture, (item, sprite) in wanted.items():
        member, _, index = sprite.partition("#")
        if member not in sheets:
            sheets[member] = sheet_for(member)
        sheet, number = sheets[member], int(index) if index.isdigit() else 0
        if sheet is None:
            continue
        if sheet.width >= 256 and sheet.width % 256 == 0:
            side = sheet.width // 16
            x, y = number % 16 * side, number // 16 * side
            if y + side <= sheet.height:
                found[texture] = (item, sheet.crop((x, y, x + side, y + side)))
        elif number == 0 and sheet.width == sheet.height:
            found[texture] = (item, sheet)
    return found


def process(mod):
    from PIL import Image

    import sounds
    import texture_kit

    wanted = {texture: item for texture, (item, _) in sprites(mod).items()}
    folder = ROOT / "mods" / mod / "content" / "assets" / mod / "textures" / "item"
    drawn = texture_kit.icons({t: n for t, n in wanted.items() if not (folder / f"{t}.png.mcmeta").is_file()})
    for texture, art in drawn.items():
        Image.fromarray(art).save(folder / f"{texture}.png")
    ores = {p: texture_kit.nether_ore(p.stem[7:-4]) for p in folder.parent.glob("block/nether_*_ore.png")}
    for path, art in ores.items():
        if art is not None:
            Image.fromarray(art).save(path)
    mark_generated(mod, {f"content/assets/{mod}/textures/item/{t}.png" for t in drawn}
                   | {p.relative_to(ROOT / "mods" / mod).as_posix() for p, art in ores.items() if art is not None})
    record_version(mod)
    sounds.edit(mod)
    set_status(mod, "ready")
    subprocess.run([sys.executable, str(ROOT / "scripts" / "update_asset_ledger.py"), "--mod", mod])
    subprocess.run([sys.executable, str(ROOT / "scripts" / "qa" / "stage_mod.py"), mod])
    left = sorted(wanted[t] for t in wanted if t not in drawn)
    print(f"[item-assets] {mod}: {len(drawn)} of {len(wanted)} items and {len(ores)} ores drawn" + (f"; kept as they were: {', '.join(left)}" if left else ""), flush=True)


def drain(failed):
    waiting = [m for m in pending() if m not in failed]
    if not waiting:
        return
    for mod in waiting:
        try:
            process(mod)
        except (subprocess.CalledProcessError, OSError, ValueError) as error:
            print(f"[item-assets] {mod} failed, stays pending: {error}", flush=True)
            failed.add(mod)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--mark", metavar="MOD", help="queue a finished mod (permission mods only)")
    group.add_argument("--drain", action="store_true", help="texture everything pending, then exit")
    group.add_argument("--watch", action="store_true", help="drain until the stop file appears")
    group.add_argument("--draw", metavar="MOD", help="draw one mod's items now")
    args = parser.parse_args()
    if args.mark:
        import sounds

        if sounds.waiting(args.mark) or not mod_license.is_open_source(args.mark) and sprites(args.mark):
            set_status(args.mark, "pending")
            print(f"[item-assets] {args.mark} queued for item textures and sounds")
    elif args.draw:
        process(args.draw)
    else:
        failed = set()
        while True:
            stop = STOP.exists()
            drain(failed)
            if args.drain or stop:
                return
            time.sleep(60)


if __name__ == "__main__":
    main()
