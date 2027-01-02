"""Writes the static fields of the Applied Energistics block contracts (planning/mods/applied_energistics.contract/).

Run: python mods/applied_energistics/gen_contract_blocks.py
Each file is merged: keys this script does not write (attributes, scenarios) are kept. Sprites are the original's
block.png cells (the same numbers as gen_blocks.py); shapes are the default state's outline in pixels.
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gen_blocks import CABLE_CELL, COLOURS, DARK_CELL  # noqa: E402

OUT = HERE.parents[1] / "planning" / "mods" / "applied_energistics.contract"
SHEET = "appeng/gfx/block.png#{}"
FULL = "full"
CABLE_SHAPE = [5.12, 5.12, 5.12, 10.88, 10.88, 10.88]
BUS_SHAPE = [5.12, 5.12, 0, 10.88, 10.88, 10.88]  # the core plus the arm to the facing side
CRANK_SHAPE = [2.88, 0, 2.88, 13.12, 9.6, 13.12]
CONSUMER, CONDUCTOR = {"role": "consumer"}, {"role": "conductor"}


def sprites(**cells):
    """Face name -> sheet reference; `cells` maps a face name to a cell number."""
    return {face: SHEET.format(cell) for face, cell in cells.items()}


def grid(x, y, columns, rows):
    return [[x + 18 * c, y + 18 * r] for r in range(rows) for c in range(columns)]


def gui(size, slots, title):
    return {"size": size, "title": title, "slots": slots}


BLOCK_FACING_ALL = "all"
# id -> (name, java, shape, facing, faces, gui, energy); gui None opens nothing (or only on a powered network).
BLOCKS = {
    "pattern_provider": ("ME Pattern Provider", "BlockAssembler (TileAssembler)", FULL, "none",
                         sprites(top=6, bottom=0, side=19), gui([176, 222], grid(8, 18, 9, 6), "ME Pattern Provider"), None),
    "controller": ("ME Controller", "BlockController (TileController)", FULL, "horizontal",
                   sprites(top=6, bottom=0, front=8, side=5),
                   gui([222, 196], [[192, 10], [192, 68]], "ME Controller"), None),
    "drive": ("ME Drive", "BlockDrive (TileDrive)", FULL, "horizontal",
              sprites(top=6, bottom=0, front=7, left=24, side=5),
              gui([176, 199], grid(71, 14, 2, 5), "ME Drive"), CONSUMER),
    "pattern_encoder": ("ME Pattern Encoder", "BlockPatternEncoder (TilePatternEncoder)", FULL, "none",
                        sprites(top=16, bottom=0, side=5),
                        gui([176, 166], [[151, 35]] + grid(30, 17, 3, 3), "ME Pattern Encoder"), None),
    "wireless_access_point": ("ME Wireless Access Point", "BlockWireless (TileWireless)", FULL, "none",
                              sprites(**{"all": 21}), gui([176, 166], [[80, 37]], "ME Wireless Access Point"), CONSUMER),
    "access_terminal": ("ME Access Terminal", "BlockTerminal (TileTerminal)", FULL, BLOCK_FACING_ALL,
                        sprites(top=6, bottom=0, front=15, side=5), None, CONSUMER),
    "crafting_terminal": ("ME Crafting Terminal", "BlockCraftingTerminal (TileCraftingTerminal)", FULL, BLOCK_FACING_ALL,
                          sprites(top=6, bottom=0, front=23, side=5), None, CONSUMER),
    "crafting_monitor": ("ME Crafting Monitor", "BlockCraftingMonitor (TileCraftingMonitor)", FULL, BLOCK_FACING_ALL,
                         sprites(top=6, bottom=0, front=70, side=5), None, CONSUMER),
    "storage_monitor": ("ME Storage Monitor", "BlockStorageMonitor (TileStorageMonitor)", FULL, BLOCK_FACING_ALL,
                        sprites(top=6, bottom=0, front=126, side=5), None, CONSUMER),
    "chest": ("ME Chest", "BlockChest (TileChest)", FULL, "horizontal",
              sprites(top=3, bottom=0, front=1, side=2), gui([176, 246], [[152, 8]], "ME Chest"),
              {"role": "storage"}),
    "interface": ("ME Interface", "BlockInterface (TileInterface)", FULL, "none",
                  sprites(**{"all": 14}), gui([176, 196], grid(98, 35, 4, 2) + grid(8, 84, 9, 1) + grid(8, 35, 4, 2),
                                             "ME Interface"), CONSUMER),
    "preformatter": ("ME Preformatter", "BlockPreformatter (TilePreformatter)", FULL, "none",
                     sprites(top=22, bottom=0, side=5),
                     gui([176, 246], [[152, 8]] + grid(8, 44, 9, 6), "ME Preformatter"), None),
    "io_port": ("ME IO Port", "BlockIOPort (TileIOPort)", FULL, "none", sprites(top=53, bottom=0, side=52),
                gui([176, 166], grid(19, 17, 2, 3) + grid(122, 17, 2, 3), "ME IO Port"), CONSUMER),
    "crafting_cpu": ("ME Crafting CPU", "BlockCraftingAccelerator (TileAssemblerMB)", FULL, "none",
                     sprites(**{"all": 18}), None, None),
    "heat_vent": ("ME Heat Vent", "BlockHeatVent (TileAssemblerMB)", FULL, "none",
                  sprites(**{"all": 35}), None, None),
    "containment_wall": ("ME Assembler Containment Wall", "BlockAssemblerFieldWall (TileAssemblerMB)", FULL, "none",
                         sprites(**{"all": 37}), None, None),
    "quartz_ore": ("Quartz Crystal", "tech1.BlockQuartz", FULL, "none", sprites(**{"all": 32}), None, None),
    "quartz_grindstone": ("Quartz Grind Stone", "tech1.BlockGrinder (TileGrinder)", FULL, "horizontal",
                          sprites(top=49, bottom=65, front=64, side=48),
                          gui([176, 166], grid(12, 17, 3, 1) + grid(112, 53, 3, 1) + [[79, 35]], "Quartz Grind Stone"),
                          None),
    "dark_cable": ("ME Dark Cable", "BlockDarkCable (TileDarkCable)", CABLE_SHAPE, "none",
                   sprites(**{"all": DARK_CELL[0]}), None, CONDUCTOR),
    "cable": ("ME Cable", "BlockColorlessCable (TileColorlessCable)", CABLE_SHAPE, "none",
              sprites(**{"all": 17}), None, CONDUCTOR),
    "import_bus": ("ME Import Bus", "BlockInputCable (TileInputCable)", BUS_SHAPE, BLOCK_FACING_ALL,
                   sprites(**{"all": 14}), gui([176, 166], grid(53, 26, 4, 2), "ME Import Bus"),
                   CONSUMER),
    "export_bus": ("ME Export Bus", "BlockOutputCable (TileOutputCable)", BUS_SHAPE, BLOCK_FACING_ALL,
                   sprites(**{"all": 14}), gui([176, 166], grid(53, 26, 4, 2), "ME Export Bus"),
                   CONSUMER),
    "storage_bus": ("ME Storage Bus", "BlockStorageBus (TileStorageBus)", BUS_SHAPE, BLOCK_FACING_ALL,
                    sprites(**{"all": 14}),
                    gui([176, 222], grid(8, 18, 9, 6), "ME Storage Bus"), CONSUMER),
    "level_emitter": ("ME Level Emitter", "BlockLevelEmitter (TileLevelEmitter)", BUS_SHAPE, BLOCK_FACING_ALL,
                      sprites(**{"all": 17}), gui([176, 166], [[80, 37]], "ME Level Emitter"), CONSUMER),
    "crank_top": ("Phantom Block!", "tech1.BlockPhantom (TilePhantom)", CRANK_SHAPE, "none",
                  sprites(**{"all": 80}), None, None),
}
for index, colour in enumerate(COLOURS):
    BLOCKS[f"{colour}_cable"] = (f"ME Cable - {colour.capitalize()}", "BlockCable (TileCable)", CABLE_SHAPE, "none",
                                 sprites(**{"all": CABLE_CELL[index]}), None, CONDUCTOR)
# Same-named things in vanilla or another mod, said once (contract_check requires the reason).
EXTRA = {
    "chest": {"not_vanilla": "the ME Chest is an AE storage block with a cell, not vanilla's chest"},
    "heat_vent": {"not_shared": "the ME Heat Vent is a part of the ME Assembler multiblock, not IC2's heat vent"},
    "quartz_ore": {"not_vanilla": "the Quartz Crystal block is an AE world block, not vanilla's nether quartz ore"},
}


def write_contract(block_id, spec):
    name, java, shape, facing, faces, gui_entry, energy = spec
    path = OUT / f"{block_id}.json"
    data = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    data.update({"id": block_id, "name": name, "java": java, "shape": shape, "facing": facing,
                 "faces": faces, "gui": gui_entry, "energy": energy})
    data.update(EXTRA.get(block_id, {}))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main():
    for block_id, spec in BLOCKS.items():
        write_contract(block_id, spec)
    print(f"wrote {len(BLOCKS)} contracts to {OUT}")


if __name__ == "__main__":
    main()
