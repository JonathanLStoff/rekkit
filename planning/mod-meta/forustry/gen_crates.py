"""src/machines/crates.rs: what each crate holds (PluginCore.registerCrates and the bee and tree plugins),
from the outline's crated items."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# The crated items whose name is not their content's.
CONTENT = {
    "fertilizer": "forustry:fertilizer_compound", "tin": "#c:ingots/tin", "copper": "minecraft:copper_ingot",
    "bronze": "#c:ingots/bronze", "humus": "forustry:soil_humus", "bogearth": "forustry:soil_bog_earth",
    "cookies": "minecraft:cookie", "redstone": "minecraft:redstone", "lapis": "minecraft:lapis_lazuli",
    "reeds": "minecraft:sugar_cane", "clay": "minecraft:clay_ball", "glowstone": "minecraft:glowstone_dust",
    "apples": "minecraft:apple", "netherwart": "minecraft:nether_wart", "seeds": "minecraft:wheat_seeds",
    "potatoes": "minecraft:potato", "carrots": "minecraft:carrot", "wood": "minecraft:oak_log",
    "brick": "minecraft:bricks", "cacti": "minecraft:cactus", "soulsand": "minecraft:soul_sand",
    "netherbrick": "minecraft:nether_bricks", "saplings": "minecraft:oak_sapling",
    "pollen": "forustry:pollen_cluster", "crystalline_pollen": "forustry:crystalline_pollen_cluster",
    "honeycombs": "forustry:honey_comb",
    **{name: f"minecraft:{name}" for name in (
        "wheat", "charcoal", "coal", "cobblestone", "dirt", "podzol", "stone", "sand", "red_sand", "obsidian",
        "netherrack", "sandstone", "mycelium", "gravel")},
    **{f"{wood}_wood": f"minecraft:{wood}_log" for wood in ("spruce", "birch", "jungle", "acacia", "dark_oak")},
    **{f"{wood}_sapling": f"minecraft:{wood}_sapling" for wood in ("spruce", "birch", "jungle", "acacia", "dark_oak")},
    **{fruit: f"forustry:fruit_{fruit}" for fruit in ("cherry", "walnut", "chestnut", "lemon", "plum", "papaya", "dates")},
}


def main():
    outline = json.loads((ROOT / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))
    ids = {item["id"] for item in outline["items"]}
    rows = []
    for item in outline["items"]:
        name = item["id"].removeprefix("crated_")
        if name == item["id"]:
            continue
        content = CONTENT.get(name) or next(
            f"forustry:{i}" for i in (name, name.removesuffix("s")) if i in ids)
        rows.append(f'    ("forustry:{item["id"]}", "{content}"),\n')
    text = ("//! What each crate holds, written by gen_crates.py.\n\n/// (crate, the item or tag nine of go in).\n"
            f"pub const CRATES: [(&str, &str); {len(rows)}] = [\n{''.join(rows)}];\n")
    (ROOT / "mods/forustry/src/machines/crates.rs").write_text(text, encoding="utf-8", newline="\n")
    print(len(rows), "crates")


if __name__ == "__main__":
    main()
