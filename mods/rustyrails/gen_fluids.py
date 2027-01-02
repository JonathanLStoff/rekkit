#!/usr/bin/env python3
"""Write rustyrails's fluids, creosote oil and steam: data/rustyrails/horizon/fluid/<name>.json and their still
sprites. Neither is a block in the world (LiquidItems has no block), so the files have no "world".

Sprites are cells of client/textures/liquids.png, index = row*16+column, from the item icons the Java gives
the fluids: creosote oil c(0) (LiquidItems.initCreosoteOil), steam c(16) (LiquidItems.initSteam).
Creosote's bucket is rustyrails:creosote_bucket; steam has no bucket in the original.

    python gen_fluids.py
"""
import json
import sys
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
sys.path.insert(0, str(MOD))
from names import ITEMS  # noqa: E402

NS = "rustyrails"
ASSETS = MOD / "content" / "assets" / NS
DATA = MOD / "content" / "data" / NS / "horizon" / "fluid"
LIQUIDS = ROOT / "assets/extracted/rustyrails/rustyrails/client/textures/liquids.png"

# name: (cell in liquids.png, English name, bucket item or None)
FLUIDS = {
    "creosote": (0, "Creosote Oil", f"{NS}:creosote_bucket"),
    "steam": (16, "Steam", None),
}
# Lang keys in BuildRust's form: fluid.<namespace>.<name>.
FLUID_NAMES = {f"fluid.{NS}.{name}": english for name, (_, english, _) in FLUIDS.items()}
PROBLEMS = []


def write_fluids():
    sheet = Image.open(LIQUIDS).convert("RGBA")
    for name, (cell, _, bucket) in FLUIDS.items():
        col, row = cell % 16, cell // 16
        tex = ASSETS / "textures/block" / f"{name}_still.png"
        tex.parent.mkdir(parents=True, exist_ok=True)
        if not tex.exists():  # our own art (gen_art.py): never overwrite it with the original
            sheet.crop((col * 16, row * 16, col * 16 + 16, row * 16 + 16)).save(tex)
        data = {"sprite": f"{NS}:block/{name}_still"}
        if bucket:
            data["bucket_item"] = bucket
        DATA.mkdir(parents=True, exist_ok=True)
        (DATA / f"{name}.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")

    # The liquid firebox's fuel filter. A tag may name a liquid of a mod that is not installed; a filter may not.
    tag = MOD / "content/data" / NS / "tags/fluid/boiler_fuel.json"
    tag.parent.mkdir(parents=True, exist_ok=True)
    values = [f"{NS}:creosote", {"id": "buildrust:fuel", "required": False}]
    tag.write_text(json.dumps({"values": values}, indent=2) + "\n", encoding="utf-8")


def check():
    for name, (_, _, bucket) in FLUIDS.items():
        if not (ASSETS / "textures/block" / f"{name}_still.png").exists():
            PROBLEMS.append(f"no sprite for fluid {name}")
        if bucket and bucket.split(":")[1] not in ITEMS:
            PROBLEMS.append(f"fluid {name} names a bucket that is not an item: {bucket}")


def main():
    write_fluids()
    check()
    print(f"fluids {len(FLUIDS)}")
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
