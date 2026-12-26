#!/usr/bin/env python3
"""Writes planning/mods/thermal_expansion.contract/<id>.json for every block and item of Thermal Expansion that the
port has (content/data/thermal_expansion/horizon: block, fluid and item files), from the notes in
planning/mods/thermal_expansion.parts/*.md and the original texture paths the generators write from
(gen_items.py, gen_blocks.py, gen_power.py, gen_fluid_machines.py, gen_tanks.py, gen_fluids.py).

A field the notes do not give is left out, so contract_check still reports it; nothing is guessed. A file's
`scenarios` are kept. Textures are whole-file references ("<mod>/textures/...png") into assets/extracted; a path that
is not on disk is dropped and printed.

    python mods/thermal_expansion/gen_contracts.py
"""
import json
from pathlib import Path

import gen_equipment as equipment
import gen_gear as gear

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
ID = "thermal_expansion"
OUTLINE = ROOT / "planning" / "mods" / f"{ID}.features.json"
FOLDER = ROOT / "planning" / "mods" / f"{ID}.contract"
HORIZON = MOD / "content" / "data" / ID / "horizon"
EXTRACTED = ROOT / "assets" / "extracted"
TF = "thermalfoundation/textures"
TE = "thermalexpansion/textures"
CUBE = "full"
PROBLEMS = []

METALS = ["tin", "silver", "lead", "nickel", "platinum", "mithril", "electrum", "invar", "bronze", "signalum",
          "lumium", "enderium"]
COLOURS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan",
           "purple", "blue", "brown", "green", "red", "black"]
# Machine GUI slots (machines.md, the Container's `new Slot` places, in container order; the GUI size is not read).
MACHINE_SLOTS = {
    "furnace": [[56, 26], [116, 35], [8, 53]],
    "pulverizer": [[56, 26], [116, 26], [134, 26], [116, 53], [8, 53]],
    "sawmill": [[56, 26], [116, 26], [134, 26], [116, 53], [8, 53]],
    "smelter": [[32, 26], [56, 26], [116, 26], [134, 26], [116, 53], [8, 53]],
    "crucible": [[56, 26], [8, 53]],
    "transposer": [[44, 19], [80, 19], [80, 49], [8, 53]],
    "charger": [[44, 35], [80, 35], [125, 35], [8, 53]],
}
MACHINES = ["furnace", "pulverizer", "sawmill", "smelter", "crucible", "transposer", "precipitator", "extruder",
            "charger"]
CELL_FRAME = {"frame_cell_basic": "Cell_Basic", "frame_cell_hardened": "Cell_Hardened",
              "frame_cell_reinforced_empty": "Cell_Reinforced", "frame_cell_reinforced_full": "Cell_Reinforced",
              "frame_cell_resonant_empty": "Cell_Resonant", "frame_cell_resonant_full": "Cell_Resonant"}
# Machine and material item sprites, as gen_blocks.py and gen_items.py copy them.
MACHINE_ITEM_TEX = {
    "power_coil_gold": "items/material/PowerCoilGold.png", "power_coil_silver": "items/material/PowerCoilSilver.png",
    "power_coil_electrum": "items/material/PowerCoilElectrum.png",
    "pneumatic_servo": "items/material/PneumaticServo.png", "lock": "items/material/Lock.png",
    "sawdust": "items/material/DustWood.png", "compressed_sawdust": "items/material/DustWoodCompressed.png",
    "slag": "items/material/Slag.png", "rich_slag": "items/material/SlagRich.png",
    "fertilizer": "items/material/Fertilizer.png", "rich_fertilizer": "items/material/FertilizerRich.png",
}
ITEM_KIND = {"ingot": "Ingot", "nugget": "Nugget", "dust": "Dust", "gear": "Gear", "rod": "Rod"}


def all_faces(ref):
    return {"all": ref}


def block_fields(b, fluids):
    """The fields the notes give for block `b`; {} when none."""
    if b.endswith("_ore"):
        return {"shape": CUBE, "facing": "none", "gui": None,
                "faces": all_faces(f"{TF}/blocks/ore/Ore_{b[:-4].title()}.png")}
    if b.endswith("_block") and b[:-len("_block")] in METALS:
        return {"shape": CUBE, "facing": "none", "gui": None,
                "faces": all_faces(f"{TF}/blocks/storage/Block_{b[:-len('_block')].title()}.png")}
    if b.startswith("rockwool_"):  # BlockRockwool: the vanilla wool icon of the colour
        return {"shape": CUBE, "facing": "none", "gui": None,
                "faces": all_faces(f"minecraft:block/{b[len('rockwool_'):]}_wool")}
    if b == "hardened_glass":
        return {"shape": CUBE, "facing": "none", "gui": None, "faces": all_faces(f"{TE}/blocks/glass/Glass_Hardened.png")}
    if b == "hardened_glass_illuminated":
        return {"shape": CUBE, "facing": "none", "gui": None,
                "faces": all_faces(f"{TE}/blocks/glass/Glass_Hardened_Lumium.png")}
    if b.startswith("machine_frame"):  # gen_power/gen_blocks: Machine_Frame_Bottom, _Top, _Side
        return {"shape": CUBE, "faces": {"bottom": f"{TE}/blocks/machine/Machine_Frame_Bottom.png",
                                         "top": f"{TE}/blocks/machine/Machine_Frame_Top.png",
                                         "side": f"{TE}/blocks/machine/Machine_Frame_Side.png"}}
    if b in CELL_FRAME:
        return {"shape": CUBE, "faces": all_faces(f"{TE}/blocks/cell/{CELL_FRAME[b]}.png")}
    if b == "tesseract" or b.startswith("frame_tesseract"):  # FrameTesseract: the Tesseract sprite on every face
        return {"shape": CUBE, "faces": all_faces(f"{TE}/blocks/tesseract/Tesseract.png")}
    if b in MACHINES:  # gen_blocks.machine_model: bottom, top, side and the facing side's front
        out = {"shape": CUBE, "faces": {"bottom": f"{TE}/blocks/machine/Machine_Bottom.png",
                                        "top": f"{TE}/blocks/machine/Machine_Top.png",
                                        "side": f"{TE}/blocks/machine/Machine_Side.png",
                                        "front": f"{TE}/blocks/machine/Machine_Face_{b.title()}.png"}}
        if b in MACHINE_SLOTS:
            out["gui"] = {"slots": MACHINE_SLOTS[b]}
        return out
    if b.startswith("dynamo_"):  # allowYAxisFacing true (energy.md Dynamos)
        return {"facing": "all"}
    if b.startswith("cell_"):  # allowYAxisFacing false (energy.md Energy cells)
        return {"shape": CUBE, "facing": "horizontal"}
    if b.startswith("conduit_"):  # the centre box, 0.25 to 0.75 of a block (BlockConduit)
        return {"shape": [4, 4, 4, 12, 12, 12], "faces": all_faces(f"{TE}/render/{b}.png")}
    if b.startswith("tank_"):  # BlockTank setBlockBounds 0.125..0.875; RenderTank: blue at mode 0
        t = b[len("tank_"):].title()
        return {"shape": [2, 0, 2, 14, 16, 14], "faces": {"bottom": f"{TE}/blocks/tank/Tank_{t}_Bottom_Blue.png",
                                                          "side": f"{TE}/blocks/tank/Tank_{t}_Side_Blue.png",
                                                          "top": f"{TE}/blocks/tank/Tank_{t}_Top_Blue.png"}}
    if b in fluids:  # gen_fluids: the still sprite
        return {"faces": all_faces(f"{TF}/blocks/fluid/Fluid_{b.title()}_Still.png")}
    return {}


def item_fields(i):
    """The sprite of item `i` (the original's file, as gen_items.py and gen_blocks.py copy it)."""
    if i in gear.SPECS:
        spec = gear.SPECS[i]
        out = {"max_stack": spec["stack"]}
        if spec["tex"]:
            out["sprite"] = spec["tex"].relative_to(EXTRACTED).as_posix()
        return out | ({"durability": spec["dmg"]} if spec["dmg"] else {})
    if i in equipment.NAMES:
        metal, piece = i.split("_", 1)
        _, uses, _, _, _, mult, _ = equipment.MATERIALS[metal]
        folder, table = ("armor", equipment.ARMOUR) if piece in equipment.ARMOUR else ("tool", equipment.TOOLS)
        name = metal.title() + table[piece][0] + ("_Uncast" if piece == "fishing_rod" else "")
        return {"max_stack": 1, "sprite": f"{TF}/items/{folder}/{metal}/{name}.png",
                "durability": table[piece][3] * mult if folder == "armor" else uses}
    return {"max_stack": 64} | material_sprite(i)


def material_sprite(i):
    """The sprite of a material (the original's ItemBase, which stacks to 64)."""
    if i in MACHINE_ITEM_TEX:
        return {"sprite": f"{TE}/{MACHINE_ITEM_TEX[i]}"}
    if i == "crystal_cinnabar":
        return {"sprite": f"{TF}/items/material/CrystalCinnabar.png"}
    base, _, kind = i.rpartition("_")
    if kind in ITEM_KIND:
        return {"sprite": f"{TF}/items/material/{ITEM_KIND[kind]}{base.title()}.png"}
    return {}


def existing(ref):
    return ref.startswith("minecraft:") or (EXTRACTED / ref).is_file()


def main():
    outline = json.loads(OUTLINE.read_text(encoding="utf-8"))
    blocks = {p.stem for p in (HORIZON / "block").glob("*.json")}
    fluids = {p.stem for p in (HORIZON / "fluid").glob("*.json")}
    items = {p.stem for p in (HORIZON / "item").glob("*.json")}
    FOLDER.mkdir(parents=True, exist_ok=True)
    left = {}
    written = 0
    total = 0
    for kind, port, fields_of, required in (
            ("blocks", blocks | fluids, lambda e: block_fields(e["id"], fluids), ("shape", "facing", "gui", "faces")),
            ("items", items, lambda e: item_fields(e["id"]), ("sprite", "max_stack"))):
        for entry in outline[kind]:
            if entry["id"] not in port:
                continue
            total += 1
            fields = fields_of(entry)
            if "faces" in fields:
                faces = {k: v for k, v in fields["faces"].items() if existing(v) or PROBLEMS.append(
                    f"{entry['id']}: {v} is not in assets/extracted (side {k} left out)")}
                if faces:
                    fields["faces"] = faces
                else:
                    del fields["faces"]
            if "sprite" in fields and not existing(fields["sprite"]):
                PROBLEMS.append(f"{entry['id']}: {fields.pop('sprite')} is not in assets/extracted")
            out = {"id": entry["id"], "name": entry["name"]}
            if "java" in entry:
                out["java"] = entry["java"]
            out.update(fields)
            path = FOLDER / f"{entry['id']}.json"
            if path.exists():
                old = json.loads(path.read_text(encoding="utf-8"))
                if "scenarios" in old:
                    out["scenarios"] = old["scenarios"]
            text = json.dumps(out, indent=2, ensure_ascii=False) + "\n"
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8")
                written += 1
            for key in required:
                if key not in out:
                    left.setdefault(key, []).append(entry["id"])
    print(f"contract files for {total} ported blocks and items, written {written}")
    for key, ids in left.items():
        print(f"  left out {key} ({len(ids)}): " + " ".join(ids))
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
