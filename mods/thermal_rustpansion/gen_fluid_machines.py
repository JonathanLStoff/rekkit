#!/usr/bin/env python3
"""Writes Thermal Rustpansion's five fluid and energy machines (Magma Crucible, Fluid Transposer, Glacial
Precipitator, Igneous Extruder, Energetic Infuser) as furnace-style machines (facing and active states, each
with its own front texture), the Tesseract block (a frame cube around a centre cube, with an active variant),
and its two frames (empty and full, one texture on every face), under mods/thermal_rustpansion/content/: block and
item JSON, blockstates, models, textures, loot tables, recipes, pickaxe and iron-tool tags, lang and the creative
tab. Ids and names come from names.py (MORE_MACHINES, TESSERACT_FRAMES).

Importing gen_blocks runs it first (its main() writes the shared files), so this script only merges its own
entries into lang, the creative tab and the mining tags:

    python mods/thermal_rustpansion/gen_fluid_machines.py
"""
import json
import shutil
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD))
import gen_blocks as gb  # noqa: E402  (runs gen_blocks' main(), which runs gen_items' main())
from names import MORE_MACHINES, TESSERACT_FRAMES  # noqa: E402

g = gb.g
NS, DATA, ASSETS = g.NS, g.DATA, g.ASSETS
ours, block_ref = gb.ours, gb.block_ref
TF_BLOCKS = g.ROOT / "assets/extracted/thermalfoundation/textures/blocks"
SIDES = ["down", "up", "north", "south", "west", "east"]

MACHINES = [m for m in MORE_MACHINES if m != "tesseract"]
# Light while active (machines.md, each machine's block light); gen_blocks reads it from its LIGHT dict.
LIGHT = {"crucible": 15, "transposer": 1, "extruder": 14, "charger": 7}
# Shaped recipes as gen_blocks' furnace: " X ", "YCY", "IPI", C = the machine frame tag. Piston is field_150331_J
# and bucket is field_151133_ar (registry.md, as gen_blocks reads the pulverizer's piston). The crucible's Y is
# Blocks.field_150385_bj, which is nether_brick (BlockMachine#postInit 337; PulverizerManager 79 gives blaze powder
# from it, SmelterManager 96 gives it from soul sand and sulfur).
RECIPE = {
    "crucible": dict(X=ours("frame_cell_basic"), Y="minecraft:nether_bricks", I="#c:ingots/invar",
                     P=ours("power_coil_gold")),
    "transposer": dict(X="minecraft:bucket", Y="minecraft:glass", I="#c:ingots/copper", P=ours("power_coil_gold")),
    "precipitator": dict(X="minecraft:piston", Y="#c:ingots/invar", I="#c:ingots/copper",
                         P=ours("power_coil_gold")),
    "extruder": dict(X="minecraft:piston", Y="minecraft:glass", I="#c:ingots/copper", P=ours("pneumatic_servo")),
    "charger": dict(X=ours("frame_cell_basic"), Y=ours("power_coil_silver"), I="#c:ingots/copper",
                    P=ours("power_coil_gold")),
}


def merge_list(path, values):
    cur = json.loads(path.read_text(encoding="utf-8"))["values"] if path.exists() else []
    g.write(path, {"values": list(dict.fromkeys(cur + values))})


def copy_tf_tex(src_rel, name):
    # thermalfoundation's fluid sprites (the ender fluid centre); animated sprites keep their .mcmeta.
    src = TF_BLOCKS / src_rel
    g.copy_texture(src, ASSETS / "textures/block" / f"{name}.png")
    anim = src.with_name(src.name + ".mcmeta")
    if anim.exists():
        shutil.copyfile(anim, ASSETS / "textures/block" / f"{name}.png.mcmeta")


def tesseract_model(frame, centre):
    # RenderTesseract: the frame is the 16 px cube of `frame`; the centre is a cube from 2.4 to 13.6 px
    # (modelCenter generateBlock 0.15..0.85) with the fluid texture. The inner faces (3 px in) are not modelled.
    # The frame has see-through pixels: cut out, as the glass models (applied_energistics' cutouts).
    return {"render_type": "minecraft:cutout",
            "textures": {"particle": block_ref(frame), "frame": block_ref(frame), "centre": block_ref(centre)},
            "elements": [
                {"from": [0, 0, 0], "to": [16, 16, 16], "faces": {s: {"texture": "#frame"} for s in SIDES}},
                {"from": [2.4, 2.4, 2.4], "to": [13.6, 13.6, 13.6],
                 "faces": {s: {"texture": "#centre"} for s in SIDES}}]}


def write_tesseract():
    # BlockEnder: hardness 15 and resistance 2000 (ctor), no light level, the default sound (stone), any pickaxe.
    # Icons (func_149651_a): Tesseract / Tesseract_Active on the frame; the centre is FluidEnder (inactive) or
    # SkyEnder (active). The frame's inner walls are not modelled.
    spec = dict(hard=15.0, res=2000, sounds="minecraft:stone", template="minecraft:iron_block", tier=None)
    gb.write_block_data("tesseract", spec, {"active": {"type": "boolean"}}, {"active": "false"})
    gb.write_no_loot("tesseract")  # its glue drops it (pre_remove_side_effects in glue/tesseracts.rs)
    gb.copy_block_tex("tesseract/Tesseract.png", "tesseract")
    gb.copy_block_tex("tesseract/Tesseract_Active.png", "tesseract_active")
    copy_tf_tex("fluid/Fluid_Ender_Still.png", "tesseract_centre")
    gb.copy_block_tex("tesseract/Sky_Ender.png", "tesseract_centre_active")
    g.write(ASSETS / "models/block" / "tesseract.json", tesseract_model("tesseract", "tesseract_centre"))
    g.write(ASSETS / "models/block" / "tesseract_active.json",
            tesseract_model("tesseract_active", "tesseract_centre_active"))
    g.write(ASSETS / "blockstates" / "tesseract.json", {"variants": {
        "active=false": {"model": block_ref("tesseract")}, "active=true": {"model": block_ref("tesseract_active")}}})


def write_frame(b):
    # BlockFrame HARDNESS and RESISTANCE at meta 10 and 11 (15, 2000). Icons: FrameTesseract is the Tesseract sprite
    # on every face (getFrameIcon); the full frame's centre (FrameCenter11, ender fluid) is not modelled.
    # Written as gen_power's write_frame writes the cell frames.
    spec = dict(hard=15.0, res=2000, sounds="minecraft:iron_block", template="minecraft:iron_block", tier="iron")
    gb.write_block_data(b, spec)
    gb.copy_block_tex("tesseract/Tesseract.png", b)
    g.write(ASSETS / "models/block" / f"{b}.json", {"parent": "minecraft:block/cube_all",
                                                   "textures": {"all": block_ref(b)}})
    g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": {"": {"model": block_ref(b)}}})


def shaped_recipes():
    # BlockFrame#postInit: the empty frame "IGI / GXG / IGI" (I enderium, G hardened glass, X diamond).
    gb.shaped("frame_tesseract_empty", ["IGI", "GXG", "IGI"],
              {"I": "#c:ingots/enderium", "G": "#c:glass_blocks/hardened", "X": "#c:gems/diamond"},
              ours("frame_tesseract_empty"))
    # The full frame is only made by TransposerManager's ender fill (meta 10 to 11, 16000 RF, 1000 mB ender,
    # BlockFrame#postInit 333), which this mod does not write yet.
    g.PROBLEMS.append("frame_tesseract_full: no crafting recipe; the transposer fills the empty frame with ender "
                      "fluid (TransposerManager.addTEFillRecipe), which this mod does not write")
    # BlockEnder#postInit 166-175: "BIB / ICI / BIB", C the full frame, I silver, B bronze.
    gb.shaped("tesseract", ["BIB", "ICI", "BIB"],
              {"B": "#c:ingots/bronze", "I": "#c:ingots/silver", "C": ours("frame_tesseract_full")}, ours("tesseract"))


def merge_shared(ids):
    keys = {f"block.{NS}.{b}" for b in ids}
    lang_path = ASSETS / "lang/en_us.json"
    lang = json.loads(lang_path.read_text(encoding="utf-8"))
    lang.update({k: v for k, v in gb.LANG.items() if k in keys})
    g.write(lang_path, dict(sorted(lang.items())))
    tab_path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(tab_path.read_text(encoding="utf-8"))
    tab["items"] = list(dict.fromkeys(tab["items"] + [ours(b) for b in ids]))
    g.write(tab_path, tab)
    merge_list(DATA / "minecraft/tags/block/mineable/pickaxe.json", [ours(b) for b in ids])
    merge_list(DATA / "minecraft/tags/block/needs_iron_tool.json", [ours(b) for b in ids if b != "tesseract"])


# Slots each fluid machine holds (fluid_machines.rs `spec.slot_count`, fluid_machine.rs FluidSpec). Data ints
# synced: fluid_machines.rs `shown` (energy, progress, two tanks of code and height, selection, mode).
FLUID_SLOTS = {"crucible": 2, "transposer": 4, "precipitator": 2, "extruder": 2, "charger": 4}
FLUID_DATA_SLOTS = 16
GUI = g.ROOT / "assets/extracted/thermalexpansion/textures/gui/machine"
GUI_SRC = {"crucible": "Crucible.png", "transposer": "Transposer.png", "precipitator": "Precipitator.png",
           "extruder": "Extruder.png", "charger": "Charger.png"}


def write_menus():
    # `thermal_rustpansion:fluid_<name>` (fluid_machines.rs `menu`), and the slots_2 and slots_4 menus that
    # screens.rs MENUS pads a screen to.
    for m, n in FLUID_SLOTS.items():
        g.write(DATA / NS / "horizon/menu" / f"fluid_{m}.json", {"slots": n, "data_slots": FLUID_DATA_SLOTS})
    for n in (2, 4):
        g.write(DATA / NS / "horizon/menu" / f"slots_{n}.json", {"slots": n, "data_slots": FLUID_DATA_SLOTS})


def write_gui():
    # The machine GUIs, 176 x 166 on their sheets; a picture already under content/ is kept as it is.
    for m, src in GUI_SRC.items():
        dst = ASSETS / "textures/gui" / f"{m}.png"
        if not dst.exists():
            g.copy_texture(GUI / src, dst)


def check(ids):
    """Every block's blockstate, model, item model and textures exist; every model texture named exists."""
    bad = []
    for b in ids:
        for p in (DATA / NS / "horizon/block" / f"{b}.json", ASSETS / "blockstates" / f"{b}.json",
                  ASSETS / "items" / f"{b}.json"):
            if not p.exists():
                bad.append(f"missing {p.relative_to(MOD)}")
        models = [v["model"] for v in json.loads((ASSETS / "blockstates" / f"{b}.json").read_text(
            encoding="utf-8"))["variants"].values()]
        models.append(json.loads((ASSETS / "items" / f"{b}.json").read_text(encoding="utf-8"))["model"]["model"])
        for m in models:
            mp = ASSETS / "models/block" / (m[len(f"{NS}:block/"):] + ".json")
            if not mp.exists():
                bad.append(f"{b}: missing model {m}")
                continue
            data = json.loads(mp.read_text(encoding="utf-8"))
            for v in data.get("textures", {}).values():
                if isinstance(v, str) and v.startswith(f"{NS}:block/"):
                    if not (ASSETS / "textures/block" / (v[len(f"{NS}:block/"):] + ".png")).exists():
                        bad.append(f"{mp.name}: missing texture {v}")
    return bad


def main():
    gb.MACHINES.update(MORE_MACHINES)  # gen_blocks' lang lookup reads MACHINES[id]
    gb.MACHINES.update(TESSERACT_FRAMES)
    gb.LIGHT.update(LIGHT)
    ids = list(MORE_MACHINES) + list(TESSERACT_FRAMES)
    for m in MACHINES:
        gb.write_machine(m)
    write_tesseract()
    for f in TESSERACT_FRAMES:
        write_frame(f)
    for m, r in RECIPE.items():
        gb.shaped(m, [" X ", "YCY", "IPI"], {"X": r["X"], "Y": r["Y"], "C": f"#{NS}:machine_frame", "I": r["I"],
                                             "P": r["P"]}, ours(m))
    shaped_recipes()
    write_menus()
    write_gui()
    merge_shared(ids)
    bad = check(ids)
    print(f"machines {len(MACHINES)}, tesseract 1, frames {len(TESSERACT_FRAMES)}; "
          f"problems {len(g.PROBLEMS)}, check {len(bad)}")
    for p in g.PROBLEMS:
        print("  " + p)
    for p in bad:
        print("  CHECK " + p)


if __name__ == "__main__":
    main()
