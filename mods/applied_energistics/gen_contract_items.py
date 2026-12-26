#!/usr/bin/env python3
"""Write applied_energistics' item contracts (planning/mods/applied_energistics.contract/<item>.json) and the
outline (planning/mods/applied_energistics.features.json). Item rows are read from gen_items.py's ITEMS table
without running it. Keys `attributes` and `scenarios` already in a contract are kept.

    python gen_contract_items.py
"""
import ast
import json
from pathlib import Path

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
PLAN = ROOT / "planning/mods"
CONTRACT = PLAN / "applied_energistics.contract"
FEATURES = PLAN / "applied_energistics.features.json"
ITEM_JSON = MOD / "content/data/applied_energistics/horizon/item"
LANG = MOD / "content/assets/applied_energistics/lang/en_us.json"

JAVA = {
    "storage_cell_1k": "ItemCell1k", "storage_cell_4k": "ItemCell4k", "storage_cell_16k": "ItemCell16k",
    "storage_cell_64k": "ItemCell64k", "encoded_pattern": "ItemEncodedAssemblerPattern",
    "wireless_access_terminal": "ItemWirelessTerminal", "quartz_wrench": "toolQuartzWrench",
    "quartz_sword": "toolQuartzSword", "quartz_shovel": "toolQuartzShovel", "quartz_pickaxe": "toolQuartzPick",
    "quartz_axe": "toolQuartzAxe", "quartz_hoe": "toolQuartzHoe", "quartz_cutting_knife": "toolQuartzKnife",
    "entropy_accelerator": "toolEntropyAccelerator", "vibration_catalyst": "toolVibrationCatalyst",
}
USE = {
    "storage_cell_1k": "sneak right-click an empty cell: it becomes a Storage Cell Housing and its internal part goes to the inventory",
    "storage_cell_4k": "sneak right-click an empty cell: it becomes a Storage Cell Housing and its internal part goes to the inventory",
    "storage_cell_16k": "sneak right-click an empty cell: it becomes a Storage Cell Housing and its internal part goes to the inventory",
    "storage_cell_64k": "sneak right-click an empty cell: it becomes a Storage Cell Housing and its internal part goes to the inventory",
    "encoded_pattern": "sneak right-click returns a Blank Pattern; otherwise it stays in the hand",
    "wireless_access_terminal": "right-click opens the linked network's terminal when its controller is in range, else says 'No Signal'",
    "quartz_wrench": "right-click a block to rotate it or cycle its orientation",
    "quartz_cutting_knife": "stays in the crafting grid and loses 1 durability per craft",
    "entropy_accelerator": "right-click a block to convert it through the entropy table and ignite it; no effect on entities",
    "vibration_catalyst": "right-click a block to heat-convert it, or to replace it with its smelted drops",
}
NOT_SHARED = {
    "wooden_gear": "the grindstone's gear of Applied Energistics; BuildRust's Wooden Gear is its own item",
    "iron_dust": "Applied Energistics' own grinder dust; IC2's dust is a separate item of its own",
    "gold_dust": "Applied Energistics' own grinder dust; IC2's dust is a separate item of its own",
}
BLOCK_JAVA = {
    "blue_cable": "blockMultiA 0", "pattern_provider": "blockMultiA 1", "controller": "blockMultiA 2",
    "drive": "blockMultiA 3", "pattern_encoder": "blockMultiA 4", "wireless_access_point": "blockMultiA 5",
    "access_terminal": "blockMultiA 6", "chest": "blockMultiA 7", "interface": "blockMultiA 8",
    "preformatter": "blockMultiA 9", "black_cable": "blockMultiA 10", "white_cable": "blockMultiA 11",
    "brown_cable": "blockMultiA 12", "red_cable": "blockMultiA 13", "yellow_cable": "blockMultiA 14",
    "green_cable": "blockMultiA 15", "export_bus": "blockMultiB 0", "import_bus": "blockMultiB 1",
    "crank_top": "blockMultiB 2 (Phantom; its item is the wooden crank)", "crafting_terminal": "blockMultiB 3",
    "level_emitter": "blockMultiB 4", "crafting_cpu": "blockMultiB 5", "heat_vent": "blockMultiB 6",
    "containment_wall": "blockMultiB 7", "dark_cable": "blockMultiB 8", "storage_bus": "blockMultiB 9",
    "io_port": "blockMultiB 10", "crafting_monitor": "blockMultiB 11", "storage_monitor": "blockMultiB 12",
    "cable": "blockMultiB 13", "quartz_ore": "blockWorld 0", "quartz_grindstone": "blockWorld 1",
}
FEATURES_LIST = [
    ("me_network", "ME network: cables, controller and grid", "network.md"),
    ("autocrafting", "Autocrafting: patterns, crafting CPU and terminal", "network.md"),
    ("storage_cells", "Storage cells: 1k, 4k, 16k and 64k", "registry.md 2.1"),
    ("power_conversion", "Power conversion of the network", "devices.md"),
    ("quartz_ore_worldgen", "Quartz ore in the overworld", "registry.md 4"),
]


def load_items():
    """The ITEMS table of gen_items.py, read as data."""
    tree = ast.parse((MOD / "gen_items.py").read_text(encoding="utf-8"))
    for node in tree.body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") == "ITEMS":
            return {row[0]: row for row in ast.literal_eval(node.value)}
    raise SystemExit("ITEMS not found in gen_items.py")


def java_of(row):
    if row[1] == "material":
        return f"AppEngMaterials meta {row[2]}"
    return JAVA[row[0]]


def write_contracts(items, names):
    CONTRACT.mkdir(parents=True, exist_ok=True)
    for path in sorted(ITEM_JSON.glob("*.json")):
        item_id = path.stem
        row = items[item_id]
        sheet = "material.png" if row[1] == "material" else "item.png"
        contract_path = CONTRACT / f"{item_id}.json"
        old = json.loads(contract_path.read_text(encoding="utf-8")) if contract_path.exists() else {}
        new = {
            "id": item_id, "name": names[f"item.applied_energistics.{item_id}"], "java": java_of(row),
            "sprite": f"appeng/gfx/{sheet}#{row[2]}", "max_stack": row[5], "durability": row[6],
            "use": USE.get(item_id),
        }
        if item_id in NOT_SHARED:
            new["not_shared"] = NOT_SHARED[item_id]
        for key in ("attributes", "scenarios"):
            if key in old:
                new[key] = old[key]
        contract_path.write_text(json.dumps(new, indent=2) + "\n", encoding="utf-8")


def write_features(items, names):
    blocks = [{"id": b, "name": names[f"block.applied_energistics.{b}"], "java": BLOCK_JAVA[b]}
              for b in BLOCK_JAVA]
    item_rows = [{"id": i, "name": names[f"item.applied_energistics.{i}"], "java": java_of(items[i])}
                 for i in items]
    features = [{"id": i, "name": n, "spec": s} for i, n, s in FEATURES_LIST]
    data = {"mod": "applied_energistics", "version": "rv9-i (Minecraft 1.4.7)", "blocks": blocks,
            "items": item_rows, "features": features}
    FEATURES.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main():
    items = load_items()
    names = json.loads(LANG.read_text(encoding="utf-8"))
    write_contracts(items, names)
    write_features(items, names)
    print("contracts", len(list(ITEM_JSON.glob("*.json"))), "blocks", len(BLOCK_JAVA), "items", len(items))


main()
