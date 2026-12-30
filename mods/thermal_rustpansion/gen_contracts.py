#!/usr/bin/env python3
"""Writes planning/mods/thermal_rustpansion.contract/<id>.json for every block and item of Thermal Rustpansion that the
port has (content/data/thermal_rustpansion/horizon: block, fluid and item files), from the notes in
planning/mods/thermal_rustpansion.parts/*.md and the original texture paths the generators write from
(gen_items.py, gen_blocks.py, gen_power.py, gen_fluid_machines.py, gen_tanks.py, gen_fluids.py).

A field the notes do not give is left out, so contract_check still reports it; nothing is guessed. A file's
`scenarios` are kept. Textures are whole-file references ("<mod>/textures/...png") into assets/extracted; a path that
is not on disk is dropped and printed.

    python mods/thermal_rustpansion/gen_contracts.py
"""
import json
from pathlib import Path

import gen_equipment as equipment
import gen_gear as gear

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
ID = "thermal_rustpansion"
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
    "extruder": [[80, 49], [50, 19], [80, 19], [110, 19]],  # ContainerExtruder: output, then 3 custom slots; no charge
    "insolator": [[32, 26], [56, 26], [116, 26], [116, 53], [8, 53]],  # ContainerInsolator:ctor 29-37: 2 inputs, 2 outputs, charge
    "precipitator": [[80, 49], [8, 53], [50, 19], [80, 19], [110, 19]],  # ContainerPrecipitator:ctor 17-21: output, charge, 3 custom
    # ContainerAssembler:ctor 32-51: schematic, output, charge, two rows of nine (its 3x3 grid is drawn by TabSchematic, not placed).
    "assembler": [[56, 34], [116, 35], [8, 53], *[[8 + 18 * c, y] for y in (74, 92) for c in range(9)]],
    "accumulator": [],  # ContainerTEBase, no item slot (GuiAccumulator draws only the tank)
}
PLAIN = {"facing": "none", "gui": None}  # a block that does not turn and has no GUI (BlockFrame, BlockTank)
MACHINES = ["furnace", "pulverizer", "sawmill", "smelter", "crucible", "transposer", "precipitator", "extruder",
            "charger", "insolator", "accumulator", "assembler"]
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
    if b == "frame_illuminator":  # BlockFrame ILLUMINATOR (meta 12): getFrameIcon -> FrameIlluminator on every face
        return PLAIN | {"shape": CUBE, "faces": all_faces(f"{TE}/blocks/light/Illuminator_Frame.png")}
    if b in ("illuminator", "lamp_lumium_radiant", "lamp_lumium"):  # TileLight#alignment is the clicked face; GuiLight has no slots
        return {"shape": CUBE, "facing": "all", "gui": {"slots": []},
                "faces": all_faces(f"{TE}/blocks/light/{'Illuminator_Frame' if b == 'illuminator' else 'Lamp_Effect'}.png")}
    if b in ("air_signal", "air_force"):  # BlockAirBase draws nothing
        return PLAIN | {"shape": None, "faces": {}}
    if b.startswith("plate_"):  # TilePlateBase#alignment is the clicked face; the powered plates show the circle
        top = "Circle" if b in ("plate_frame", "plate_charge", "plate_excursion", "plate_teleport") else "Up"
        return {"shape": [0, 0, 0, 16, 1, 16], "facing": "all", "gui": None if b == "plate_frame" else {"slots": []},
                "faces": {"bottom": f"{TE}/blocks/plate/Plate_Bottom.png", "top": f"{TE}/blocks/plate/Plate_Top_{top}.png"}}
    if b.startswith("machine_frame"):  # gen_power/gen_blocks: Machine_Frame_Bottom, _Top, _Side
        return PLAIN | {"shape": CUBE, "faces": {"bottom": f"{TE}/blocks/machine/Machine_Frame_Bottom.png",
                                                 "top": f"{TE}/blocks/machine/Machine_Frame_Top.png",
                                                 "side": f"{TE}/blocks/machine/Machine_Frame_Side.png"}}
    if b in CELL_FRAME:
        return PLAIN | {"shape": CUBE, "faces": all_faces(f"{TE}/blocks/cell/{CELL_FRAME[b]}.png")}
    if b == "tesseract":  # TileTesseract extends TileRSControl (no facing); GuiTesseract places no slots
        return {"shape": CUBE, "facing": "none", "gui": {"slots": []},
                "faces": all_faces(f"{TE}/blocks/tesseract/Tesseract.png")}
    if b.startswith("frame_tesseract"):  # FrameTesseract: the Tesseract sprite on every face
        return PLAIN | {"shape": CUBE, "faces": all_faces(f"{TE}/blocks/tesseract/Tesseract.png")}
    if b in MACHINES:  # gen_blocks.machine_model: bottom, top, side and the facing side's front
        out = {"shape": CUBE, "facing": "horizontal",  # TileMachineBase -> TileReconfigurable (allowYAxisFacing false)
               "faces": {"bottom": f"{TE}/blocks/machine/Machine_Bottom.png",
                         "top": f"{TE}/blocks/machine/Machine_Top.png",
                         "side": f"{TE}/blocks/machine/Machine_Side.png",
                         "front": f"{TE}/blocks/machine/Machine_Face_{b.title()}.png"}}
        if b in MACHINE_SLOTS:
            out["gui"] = {"slots": MACHINE_SLOTS[b]}
        return out
    if b.startswith("dynamo_"):  # allowYAxisFacing true (energy.md Dynamos)
        # shape: the bounding box of the body (0..1 x 0..0.625 x 0..1) and the coil (0.25..0.75, 0.5..1), which is a cube;
        # the checker takes one box only. Steam, reactant and enervation have one fuel slot at (44,35) (energy.md).
        # RenderDynamo.renderBase draws textureBase[type] (BlockDynamo#func_149651_a) on the whole body; the coil
        # (Dynamo_Coil_Redstone) and the active fluid are extra layers the one-sprite-per-face form cannot state.
        out = {"facing": "all", "shape": CUBE, "faces": all_faces(f"{TE}/blocks/dynamo/Dynamo_{b[len('dynamo_'):].title()}.png")}
        if b in ("dynamo_steam", "dynamo_reactant", "dynamo_enervation"):
            out["gui"] = {"slots": [[44, 35]]}
        elif b in ("dynamo_compression", "dynamo_magmatic"):  # TileDynamo*#getGuiServer: ContainerTEBase, no item slot
            out["gui"] = {"slots": []}
        return out
    if b.startswith("cell_"):  # allowYAxisFacing false; GuiCell via ContainerTEBase with no item slot (energy.md Energy cells)
        tier = {"creative": "Cell_Creative", "basic": "Cell_Basic", "hardened": "Cell_Hardened",
                "reinforced": "Cell_Reinforced", "resonant": "Cell_Resonant"}[b[len("cell_"):]]
        faces = {"top": f"{TE}/blocks/cell/{tier}.png", "side": f"{TE}/blocks/cell/{tier}.png"}  # layer 1: Cell<type*2>
        # The first argument of getTexture is the side, the second the layer: layer 0 (Cell_Center_Solid, FluidRedstone) is the
        # core seen through the frame on every side, so the bottom shows the tier's frame as the other sides do.
        faces["bottom"] = f"{TE}/blocks/cell/{tier}.png"
        return {"shape": CUBE, "facing": "horizontal", "gui": {"slots": []}, "faces": faces}
    if b.startswith("conduit_"):  # the centre box, 0.25 to 0.75 of a block (BlockConduit); no GUI (TileConduitRoot)
        # no rotation in BlockConduit; RenderBlockConduit binds one texture per type for every part
        return {"shape": [4, 4, 4, 12, 12, 12], "facing": "none", "gui": None,
                "faces": all_faces(f"thermalexpansion/gfx/render/{b}.png")}
    if b.startswith("tank_"):  # BlockTank setBlockBounds 0.125..0.875; RenderTank: blue at mode 0
        t = b[len("tank_"):].title()
        return PLAIN | {"shape": [2, 0, 2, 14, 16, 14],  # TileTank implements no facing; hasGui false (energy.md Tanks)
                        "faces": {"bottom": f"{TE}/blocks/tank/Tank_{t}_Bottom_Blue.png",
                                  "side": f"{TE}/blocks/tank/Tank_{t}_Side_Blue.png",
                                  "top": f"{TE}/blocks/tank/Tank_{t}_Top_Blue.png"}}
    if b in fluids:  # gen_fluids: the still sprite; BlockFluid* override no bounds (CoFHCore BlockFluidCoFHBase): a full cube
        return {"shape": CUBE, "facing": "none", "gui": None,
                "faces": all_faces(f"{TF}/blocks/fluid/Fluid_{b.title()}_Still.png")}
    return {}


# The original has no art of these: the sprite is our own (`art/`), and the outline's note says so.
OWN_ART = ("miner", "diagram_pattern")


def item_fields(i):
    """The sprite of item `i` (the original's file, as gen_items.py and gen_blocks.py copy it)."""
    if i in gear.SPECS:
        spec = gear.SPECS[i]
        out = {"max_stack": spec["stack"]}
        if i in OWN_ART:
            out["sprite"] = f"{ID}/textures/item/{i}.png"
        elif spec["tex"]:
            out["sprite"] = spec["tex"].relative_to(EXTRACTED).as_posix()
        return out | ({"durability": spec["dmg"]} if spec["dmg"] else {})
    if i in equipment.NAMES:
        metal, piece = i.split("_", 1)
        _, uses, _, _, _, mult, _ = equipment.MATERIALS[metal]
        folder, table = ("armor", equipment.ARMOUR) if piece in equipment.ARMOUR else ("tool", equipment.TOOLS)
        name = metal.title() + table[piece][0] + ("_Uncast" if piece == "fishing_rod" else "")
        return {"max_stack": 1, "sprite": f"{TF}/items/{folder}/{metal}/{name}.png",
                "durability": table[piece][3] * mult if folder == "armor" else uses}
    if i.endswith("_bucket"):  # ItemBucket (CoFHCore) calls setMaxStackSize(1); the sprite gen_fluids copies
        return {"max_stack": 1, "sprite": f"{TF}/items/bucket/Bucket{i[:-len('_bucket')].title()}.png"}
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
    # The conduits are from the 1.4.7 jar, whose pictures are under gfx/ (extracted to textures/).
    return ref.startswith("minecraft:") or (EXTRACTED / ref.replace("/gfx/", "/textures/")).is_file()


def main():
    outline = json.loads(OUTLINE.read_text(encoding="utf-8"))
    blocks = {p.stem for p in (HORIZON / "block").glob("*.json")}
    fluids = {p.stem for p in (HORIZON / "fluid").glob("*.json")}
    items = {p.stem for p in (HORIZON / "item").glob("*.json")}
    # A fluid's file makes its bucket: the item has no file of its own.
    items |= {json.loads(p.read_text(encoding="utf-8")).get("bucket_item", "").partition(":")[2]
              for p in (HORIZON / "fluid").glob("*.json")} - {""}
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
            if fields.get("faces"):
                faces = {k: v for k, v in fields["faces"].items() if existing(v) or PROBLEMS.append(
                    f"{entry['id']}: {v} is not in assets/extracted (side {k} left out)")}
                if faces:
                    fields["faces"] = faces
                else:
                    del fields["faces"]
            if "sprite" in fields and entry["id"] not in OWN_ART and not existing(fields["sprite"]):
                PROBLEMS.append(f"{entry['id']}: {fields.pop('sprite')} is not in assets/extracted")
            out = {"id": entry["id"], "name": entry["name"]}
            if "java" in entry:
                out["java"] = entry["java"]
            if "note" in entry:
                out["note"] = entry["note"]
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
