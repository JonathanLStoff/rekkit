import glob
import json
import os
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
OUT = os.path.join(ROOT, "content", "assets", "tconstruct", "lang", "en_us.json")
PART_GLOBS = [
    os.path.join(ROOT, "lang", "*.part.json"),
    os.path.join(ROOT, "content", "assets", "tconstruct", "lang", "*.part.json"),
]
EXTRA = {
    "itemGroup.tconstruct.blocks": "Tinkers' Ruststruct Blocks",
    "itemGroup.tconstruct.tools": "Tinkers' Ruststruct Tools",
    "itemGroup.tconstruct.parts": "Tinkers' Ruststruct Parts",
    "itemGroup.tconstruct.materials": "Tinkers' Ruststruct Materials",
    "block.tconstruct.multi_brick": "Multi Brick",
    "block.tconstruct.multi_brick_fancy": "Fancy Multi Brick",
    "block.tconstruct.multi_brick_metal": "Metal Multi Brick",
    "block.tconstruct.crafted_soil": "Crafted Soil",
    "block.tconstruct.crafted_soil_slab": "Crafted Soil Slab",
    "block.tconstruct.glass_block": "Clear Glass",
    "block.tconstruct.glass_block_connected": "Connected Glass",
    "block.tconstruct.glass_block_connected_meta": "Connected Meta Glass",
    "block.tconstruct.glass_pane_connected": "Connected Glass Pane",
    "block.tconstruct.glue_block": "Glue Block",
    "block.tconstruct.meatblock": "Meat Block",
    "block.tconstruct.tin_block": "Tin Block",
    "block.tconstruct.aluminum_block": "Aluminum Block",
    "block.tconstruct.bronze_block": "Bronze Block",
    "block.tconstruct.alubrass_block": "Alubrass Block",
    "block.tconstruct.steel_block": "Steel Block",
    "block.tconstruct.cobalt_block": "Cobalt Block",
    "block.tconstruct.ardite_block": "Ardite Block",
    "block.tconstruct.manyullyn_block": "Manyullyn Block",
    "block.tconstruct.alumite_block": "Alumite Block",
    "block.tconstruct.tin_ore": "Tin Ore",
    "block.tconstruct.aluminum_ore": "Aluminum Ore",
    "block.tconstruct.cobalt_ore": "Cobalt Ore",
    "block.tconstruct.iron_gravel_ore": "Iron Gravel Ore",
    "block.tconstruct.gold_gravel_ore": "Gold Gravel Ore",
    "block.tconstruct.copper_gravel_ore": "Copper Gravel Ore",
    "block.tconstruct.tin_gravel_ore": "Tin Gravel Ore",
    "block.tconstruct.aluminum_gravel_ore": "Aluminum Gravel Ore",
    "block.tconstruct.cobalt_gravel_ore": "Cobalt Gravel Ore",
    "block.tconstruct.white_stained_clear_glass": "White Stained Clear Glass",
    "block.tconstruct.white_stained_clear_glass_pane": "White Stained Clear Glass Pane",
    "block.tconstruct.orange_stained_clear_glass": "Orange Stained Clear Glass",
    "block.tconstruct.orange_stained_clear_glass_pane": "Orange Stained Clear Glass Pane",
    "block.tconstruct.magenta_stained_clear_glass": "Magenta Stained Clear Glass",
    "block.tconstruct.magenta_stained_clear_glass_pane": "Magenta Stained Clear Glass Pane",
    "block.tconstruct.light_blue_stained_clear_glass": "Light Blue Stained Clear Glass",
    "block.tconstruct.light_blue_stained_clear_glass_pane": "Light Blue Stained Clear Glass Pane",
    "block.tconstruct.yellow_stained_clear_glass": "Yellow Stained Clear Glass",
    "block.tconstruct.yellow_stained_clear_glass_pane": "Yellow Stained Clear Glass Pane",
    "block.tconstruct.lime_stained_clear_glass": "Lime Stained Clear Glass",
    "block.tconstruct.lime_stained_clear_glass_pane": "Lime Stained Clear Glass Pane",
    "block.tconstruct.pink_stained_clear_glass": "Pink Stained Clear Glass",
    "block.tconstruct.pink_stained_clear_glass_pane": "Pink Stained Clear Glass Pane",
    "block.tconstruct.gray_stained_clear_glass": "Gray Stained Clear Glass",
    "block.tconstruct.gray_stained_clear_glass_pane": "Gray Stained Clear Glass Pane",
    "block.tconstruct.light_gray_stained_clear_glass": "Light Gray Stained Clear Glass",
    "block.tconstruct.light_gray_stained_clear_glass_pane": "Light Gray Stained Clear Glass Pane",
    "block.tconstruct.cyan_stained_clear_glass": "Cyan Stained Clear Glass",
    "block.tconstruct.cyan_stained_clear_glass_pane": "Cyan Stained Clear Glass Pane",
    "block.tconstruct.purple_stained_clear_glass": "Purple Stained Clear Glass",
    "block.tconstruct.purple_stained_clear_glass_pane": "Purple Stained Clear Glass Pane",
    "block.tconstruct.blue_stained_clear_glass": "Blue Stained Clear Glass",
    "block.tconstruct.blue_stained_clear_glass_pane": "Blue Stained Clear Glass Pane",
    "block.tconstruct.brown_stained_clear_glass": "Brown Stained Clear Glass",
    "block.tconstruct.brown_stained_clear_glass_pane": "Brown Stained Clear Glass Pane",
    "block.tconstruct.green_stained_clear_glass": "Green Stained Clear Glass",
    "block.tconstruct.green_stained_clear_glass_pane": "Green Stained Clear Glass Pane",
    "block.tconstruct.red_stained_clear_glass": "Red Stained Clear Glass",
    "block.tconstruct.red_stained_clear_glass_pane": "Red Stained Clear Glass Pane",
    "block.tconstruct.black_stained_clear_glass": "Black Stained Clear Glass",
    "block.tconstruct.black_stained_clear_glass_pane": "Black Stained Clear Glass Pane",
}


def sources():
    for pattern in PART_GLOBS:
        for path in sorted(glob.glob(pattern)):
            with open(path, encoding="utf-8") as f:
                yield os.path.relpath(path, ROOT), json.load(f)
    yield "EXTRA", EXTRA


def main():
    merged = {}
    origin = {}
    clashes = []
    for name, table in sources():
        for key, value in table.items():
            if key in merged:
                clashes.append(f"{key}: {origin[key]} and {name}")
                continue
            merged[key] = value
            origin[key] = name
    if clashes:
        sys.exit("duplicate lang keys:\n" + "\n".join(clashes))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        json.dump(merged, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print(f"wrote {len(merged)} keys to {os.path.relpath(OUT, ROOT)}")


if __name__ == "__main__":
    main()
