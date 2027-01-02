#!/usr/bin/env python3
"""Writes Thermal Rustpansion's five portable tanks (creative, basic, hardened, reinforced, resonant) under
mods/thermal_rustpansion/content/: block and item JSON, blockstates, models (a thin box, 2 px in from the sides),
textures (bottom, top and side, in the blue or orange colour of the output mode), shapes, loot tables, lang,
creative tab and recipes. Ids and names come from names.py (TANKS).

Importing gen_fluid_machines runs gen_blocks first (its main() writes the shared files), so this script only
merges its own entries into lang and the creative tab:

    python mods/thermal_rustpansion/gen_tanks.py
"""
import json
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD))
import gen_fluid_machines as gfm  # noqa: E402  (runs gen_blocks, which runs gen_items)
import gen_blocks as gb  # noqa: E402
from names import TANKS  # noqa: E402

g = gb.g
NS, DATA, ASSETS = g.NS, g.DATA, g.ASSETS
ours, block_ref = gb.ours, gb.block_ref
TIERS = ["creative", "basic", "hardened", "reinforced", "resonant"]
# BlockTank HARDNESS and RESISTANCE per type (BlockTank 35-36, read by getBlockHardness and getExplosionResistance).
HARD = dict(zip(TIERS, [-1.0, 1.0, 3.0, 4.0, 4.0]))
RES = dict(zip(TIERS, [1200, 15, 90, 120, 120]))
SPEC_SOUND = "minecraft:glass"  # BlockTank ctor: Block.field_149778_k, the glass sound (registry.md, BlockGlass)
# BlockTank ctor setBlockBounds(0.125, 0, 0.125, 0.875, 1, 0.875): the model and the collision are the same thin box.
BOX = [0.125, 0.0, 0.125, 0.875, 1.0, 0.875]
SIDES = ["north", "south", "east", "west"]


def copy_textures(t):
    # RenderTank: bottom and side take the mode's colour (Blue when mode 0, Orange when 1); the top is always Blue.
    for part in ("bottom", "side"):
        for colour in ("blue", "orange"):
            gb.copy_block_tex(f"tank/Tank_{t.title()}_{part.title()}_{colour.title()}.png", f"tank_{t}_{part}_{colour}")
    gb.copy_block_tex(f"tank/Tank_{t.title()}_Top_Blue.png", f"tank_{t}_top_blue")


def tank_model(t, colour):
    # RenderTank#renderFrame: the outer faces only; the inner faces are behind the walls and not modelled.
    tex = {"bottom": block_ref(f"tank_{t}_bottom_{colour}"), "top": block_ref(f"tank_{t}_top_blue"),
           "side": block_ref(f"tank_{t}_side_{colour}")}
    faces = {"down": {"texture": "#bottom"}, "up": {"texture": "#top"}, **{s: {"texture": "#side"} for s in SIDES}}
    # The glass frame has see-through pixels: cut out, as the other glass models (applied_energistics' cutouts).
    return {"render_type": "minecraft:cutout", "textures": {"particle": tex["side"], **tex},
            "elements": [{"from": [2, 0, 2], "to": [14, 16, 14], "faces": faces}]}


def write_tank(b, t):
    # BlockTank: no states but the output mode (TileTank.mode, 1 = eject down), shown by the colour.
    spec = dict(hard=HARD[t], res=RES[t], sounds=SPEC_SOUND, template="minecraft:glass", tier=None)
    # Its light follows the fill level (glue/tanks.rs sets the state).
    gb.write_block_data(b, spec, {"output": {"type": "boolean"}, "light": {"type": "enum", "values": [str(n) for n in range(16)]}},
                        {"output": "false", "light": "0"},
                        light={"property": "light", "values": {str(n): n for n in range(16)}})
    path = DATA / NS / "horizon/block" / f"{b}.json"
    g.write(path, {**json.loads(path.read_text(encoding="utf-8")),
                   "shapes": {"properties": ["output"], "values": {"false": [BOX], "true": [BOX]}}})
    copy_textures(t)
    g.write(ASSETS / "models/block" / f"{b}.json", tank_model(t, "blue"))
    g.write(ASSETS / "models/block" / f"{b}_output.json", tank_model(t, "orange"))
    g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": {
        "output=false": {"model": block_ref(b)}, "output=true": {"model": block_ref(b + "_output")}}})
    # The fluid is kept by the item (pre_remove_side_effects in glue/tanks.rs), so the block drops no loot of its own.
    g.write(DATA / NS / "loot_table/blocks" / f"{b}.json", {"type": "minecraft:block", "pools": []})


def recipes():
    # BlockTank#postInit. The upgrades (RecipeUpgrade) keep the tank's fluid; written as plain shaped recipes here,
    # so the lower tank is only an ingredient and its fluid is lost.
    gb.shaped("tank_basic", [" G ", "GXG", " G "], {"G": "minecraft:glass", "X": "#c:ingots/copper"},
              ours("tank_basic"))
    gb.shaped("tank_hardened", ["IGI", "GXG", "IGI"],
              {"I": "#c:ingots/invar", "G": "minecraft:glass", "X": "#c:ingots/copper"}, ours("tank_hardened"))
    gb.shaped("tank_hardened_from_basic", [" I ", "IXI", " I "],
              {"I": "#c:ingots/invar", "X": ours("tank_basic")}, ours("tank_hardened"))
    gb.shaped("tank_reinforced_from_basic", ["IGI", "GXG", "IGI"],
              {"I": "#c:ingots/invar", "G": "#c:glass_blocks/hardened", "X": ours("tank_basic")},
              ours("tank_reinforced"))
    gb.shaped("tank_reinforced_from_hardened", [" G ", "GXG", " G "],
              {"G": "#c:glass_blocks/hardened", "X": ours("tank_hardened")}, ours("tank_reinforced"))
    gb.shaped("tank_resonant_from_reinforced", [" I ", "IXI", " I "],
              {"I": "#c:ingots/enderium", "X": ours("tank_reinforced")}, ours("tank_resonant"))
    gb.shaped("tank_resonant_from_hardened", ["GIG", "IXI", "GIG"],
              {"I": "#c:ingots/enderium", "G": "#c:glass_blocks/hardened", "X": ours("tank_hardened")},
              ours("tank_resonant"))


def merge_lang_tab(ids):
    # The creative tank has no recipe; every tank is listed in the creative tab (BlockTank#func_149666_a).
    keys = {f"block.{NS}.{b}" for b in ids}
    lang_path = ASSETS / "lang/en_us.json"
    lang = json.loads(lang_path.read_text(encoding="utf-8"))
    lang.update({k: v for k, v in gb.LANG.items() if k in keys})
    g.write(lang_path, dict(sorted(lang.items())))
    tab_path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(tab_path.read_text(encoding="utf-8"))
    tab["items"] = list(dict.fromkeys(tab["items"] + [ours(b) for b in ids]))
    g.write(tab_path, tab)


def main():
    gb.MACHINES.update(TANKS)  # gen_blocks' lang lookup reads MACHINES[id]
    ids = list(TANKS)
    for b in ids:
        write_tank(b, b[len("tank_"):])
    recipes()
    merge_lang_tab(ids)
    bad = gfm.check(ids)
    print(f"tanks {len(ids)}; problems {len(g.PROBLEMS)}, check {len(bad)}")
    for p in g.PROBLEMS:
        print("  " + p)
    for p in bad:
        print("  CHECK " + p)


if __name__ == "__main__":
    main()
