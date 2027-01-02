#!/usr/bin/env python3
"""Writes Thermal Rustpansion's atmospheric accumulator and phytogenic insolator (furnace-style machines with
facing and active states, as gen_fluid_machines' machines) under mods/thermal_rustpansion/content/: block and item
JSON, blockstates, models, block and GUI textures, loot tables, menus, recipes, lang, the creative tab and the
mining tags. Block textures that already exist under content/ are never overwritten.

Importing gen_fluid_machines runs gen_blocks first (its main() writes the shared files), so this script only
merges its own entries into lang, the creative tab and the mining tags:

    python mods/thermal_rustpansion/gen_growers.py
"""
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD))
import gen_fluid_machines as fm  # noqa: E402  (runs gen_blocks' main(), which runs gen_items' main())
import gen_blocks as gb  # noqa: E402

g = gb.g
NS, DATA, ASSETS = g.NS, g.DATA, g.ASSETS
ours, block_ref = gb.ours, gb.block_ref
GUI = g.ROOT / "assets/extracted/thermalexpansion/textures/gui/machine"
# Names as the spec and the GUI use them (machines.md: Accumulator, Insolator).
GROWERS = {"accumulator": "Atmospheric Accumulator", "insolator": "Phytogenic Insolator"}
# Light while active (machines.md: the insolator gives 15; the accumulator none).
LIGHT = {"accumulator": 0, "insolator": 15}
# Recipes as registry.md 780-815: " X ", "YCY", "IPI", C = the machine frame tag.
RECIPE = {
    "accumulator": dict(X="minecraft:bucket", Y="minecraft:glass", I="#c:ingots/copper",
                        P=ours("pneumatic_servo")),
    "insolator": dict(X="#c:gears/lumium", Y="minecraft:dirt", I="#c:ingots/copper", P=ours("power_coil_gold")),
}
# Menus: the slots the container holds and the data ints the block entity syncs (growers.rs `shown`).
MENUS = {"accumulator": dict(slots=1, data_slots=16), "insolator": dict(slots=5, data_slots=16)}


def block_tex(src_rel, name):
    # A block texture is written once: a texture already under content/ is kept as it is.
    if (ASSETS / "textures/block" / f"{name}.png").exists():
        return
    gb.copy_block_tex(src_rel, name)


def write_grower(m):
    title = m.title()
    block_tex(f"machine/Machine_Face_{title}.png", f"{m}_face")
    block_tex(f"machine/Machine_Active_{title}.png", f"{m}_face_active")
    g.write(ASSETS / "models/block" / f"{m}.json", gb.machine_model(f"{m}_face"))
    g.write(ASSETS / "models/block" / f"{m}_active.json", gb.machine_model(f"{m}_face_active"))
    variants = {}
    for active in ("false", "true"):
        for f in gb.FACINGS:
            v = {"model": block_ref(m + ("_active" if active == "true" else ""))}
            if gb.ROT[f]:
                v["y"] = gb.ROT[f]
            variants[f"facing={f},active={active}"] = v
    g.write(ASSETS / "blockstates" / f"{m}.json", {"variants": variants})
    states = {"facing": {"type": "enum", "values": gb.FACINGS}, "active": {"type": "boolean"}}
    light = {"property": "active", "values": {"true": LIGHT[m], "false": 0}}
    gb.write_block_data(m, dict(hard=5.0, res=15, sounds="minecraft:iron_block", template="minecraft:iron_block",
                                tier="iron"), states, {"facing": "north", "active": "false"}, light)
    gb.write_no_loot(m)  # the grower's glue drops it (pre_remove_side_effects in glue/growers.rs)
    g.write(DATA / NS / "horizon/menu" / f"{m}.json", MENUS[m])


def write_gui():
    # The machine GUIs, 176 x 166 on their sheets; the screens draw them as thermal_rustpansion:gui/<name>.
    for name, src in (("accumulator", "Accumulator.png"), ("insolator", "Insolator.png")):
        g.copy_texture(GUI / src, ASSETS / "textures/gui" / f"{name}.png")


def main():
    gb.MACHINES.update(GROWERS)  # gen_blocks' lang lookup reads MACHINES[id]
    gb.LIGHT.update(LIGHT)
    ids = list(GROWERS)
    for m in ids:
        write_grower(m)
    write_gui()
    for m, r in RECIPE.items():
        gb.shaped(m, [" X ", "YCY", "IPI"], {"X": r["X"], "Y": r["Y"], "C": f"#{NS}:machine_frame", "I": r["I"],
                                             "P": r["P"]}, ours(m))
    fm.merge_shared(ids)
    bad = fm.check(ids)
    print(f"growers {len(ids)}; problems {len(g.PROBLEMS)}, check {len(bad)}")
    for p in g.PROBLEMS:
        print("  " + p)
    for p in bad:
        print("  CHECK " + p)


if __name__ == "__main__":
    main()
