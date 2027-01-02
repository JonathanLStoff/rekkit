#!/usr/bin/env python3
"""Writes Thermal Foundation's fluids under mods/thermal_rustpansion/content/: the fluid files
(data/thermal_rustpansion/horizon/fluid/<name>.json; "world" makes the source and flowing blocks, and the bucket
item unless the fluid is steam), the still and flow sprites, each bucket's item, model and sprite, the c: fluid and
bucket tags, the lang and the bucket entries of the creative tab. Ids, names, light and bucket come from names.py
FLUIDS; sprites are copied from assets/extracted/thermalfoundation/textures/blocks/fluid and items/bucket. A missing
one is printed as a problem, never replaced.

Importing gen_blocks imports gen_items and runs both, so one run writes all three in this order: gen_items,
gen_blocks, gen_fluids.

    python mods/thermal_rustpansion/gen_fluids.py
"""
import json
import shutil
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD))
import gen_blocks as gb  # noqa: E402  (runs gen_items' and gen_blocks' main(), which write the shared files)
from names import FLUIDS  # noqa: E402

g = gb.g
NS = g.NS
DATA = g.DATA
ASSETS = g.ASSETS
FLUID_TEX = g.TEX / "blocks/fluid"
BUCKET_TEX = g.TEX / "items/bucket"
LANG = {}
TAB = []


def ours(name):
    return f"{NS}:{name}"


def copy_with_meta(src, dst):
    """Copies a sprite and its .mcmeta (animation) when the original has one."""
    g.copy_texture(src, dst)
    meta = src.with_name(src.name + ".mcmeta")
    if meta.exists() and dst.exists():
        shutil.copyfile(meta, dst.with_name(dst.name + ".mcmeta"))


def write_fluid(name, english, light, bucket):
    cap = name.title()
    copy_with_meta(FLUID_TEX / f"Fluid_{cap}_Still.png", ASSETS / "textures/block" / f"{name}_still.png")
    copy_with_meta(FLUID_TEX / f"Fluid_{cap}_Flow.png", ASSETS / "textures/block" / f"{name}_flow.png")
    data = {"sprite": f"{NS}:block/{name}_still"}
    if bucket:
        data["bucket_item"] = ours(f"{name}_bucket")
    data["light_level"] = light
    data["world"] = {} if bucket else {"bucket": False}
    g.write(DATA / NS / "horizon/fluid" / f"{name}.json", data)
    LANG[f"fluid.{NS}.{name}"] = english
    if bucket:
        item = f"{name}_bucket"
        copy_with_meta(BUCKET_TEX / f"Bucket{cap}.png", ASSETS / "textures/item" / f"{item}.png")
        g.write(ASSETS / "models/item" / f"{item}.json",
                {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{item}"}})
        g.write(ASSETS / "items" / f"{item}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item}"}})
        LANG[f"item.{NS}.{item}"] = f"{english} Bucket"
        TAB.append(ours(item))


def write_tags():
    for name, (_, _, bucket) in FLUIDS.items():
        values = [ours(name)]
        if name == "steam":
            values.append({"id": "rustyrails:steam", "required": False})  # RustyRails's steam, shared as c:steam
        g.write(DATA / "c/tags/fluid" / f"{name}.json", {"values": values})
        if bucket:
            g.write(DATA / "c/tags/item/buckets" / f"{name}.json", {"values": [ours(f"{name}_bucket")]})


def merge_lang():
    path = ASSETS / "lang/en_us.json"
    lang = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    lang.update(LANG)
    g.write(path, dict(sorted(lang.items())))


def merge_tab():
    path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(path.read_text(encoding="utf-8"))
    tab["items"] = list(dict.fromkeys(tab["items"] + TAB))
    g.write(path, tab)


def main():
    for name, (english, light, bucket) in FLUIDS.items():
        write_fluid(name, english, light, bucket)
    write_tags()
    merge_lang()
    merge_tab()
    print(f"fluids {len(FLUIDS)}, buckets {len(TAB)}")
    print(f"problems {len(g.PROBLEMS)}")
    for p in g.PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
