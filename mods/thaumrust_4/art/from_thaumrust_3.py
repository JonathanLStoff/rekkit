"""Give ThaumRust 4 the art of ThaumRust 3 for everything the two mods share. Run it after the paint_*.py scripts.

Usage: python mods/thaumrust_4/art/from_thaumrust_3.py
"""
import json
import shutil
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parents[1]
OURS = MOD / "content/assets/thaumrust_4/textures"
THREE = MOD.parent / "thaumrust_3/content/assets/thaumrust_3/textures"

SAME = {
    "block": """amber_bearing_stone amber_block amber_bricks arcane_door_bottom arcane_door_top arcane_stone_block
        cinderpearl cinnabar_ore flux_goo_all greatwood_log_top greatwood_sapling obsidian_totem_top shimmerleaf
        silverwood_log_top silverwood_sapling warded_stone""",
    "item": """air_shard alumentum amber axe_of_the_stream beef_nugget chicken_nugget earth_shard enchanted_fabric
        fire_shard glass_phial goggles_of_revealing gold_arcane_key golem_bowtie golem_dart_launcher golem_fez
        golem_iron_plating golem_spectacles golem_top_hat golem_visor hoe_of_growth iron_arcane_key
        knowledge_fragment lead_nugget magic_hand_mirror magic_tallow mirrored_glass native_copper_cluster
        native_gold_cluster native_iron_cluster native_lead_cluster native_silver_cluster native_tin_cluster nitor
        pickaxe_of_the_core pork_nugget quicksilver quicksilver_drop research_notes scribing_tools
        shovel_of_the_earthmover silver_nugget sword_of_the_zephyr thaumium_axe thaumium_boots thaumium_chestplate
        thaumium_helmet thaumium_hoe thaumium_ingot thaumium_leggings thaumium_pickaxe thaumium_shovel
        thaumium_sword thaumometer thaumonomicon tin_nugget triple_meat_treat water_shard zombie_brain""",
    "entity/equipment": "humanoid/thaumium humanoid_leggings/thaumium",
}
RENAMED = {
    "block/arcane_pressure_plate": "block/arcane_pressure_plate_all",
    "block/arcane_pressure_plate_on": "block/arcane_pressure_plate_all",
    "block/crucible": "block/crucible_side",
    "block/greatwood_log": "block/greatwood_log_side",
    "block/nitor": "item/nitor",
    "block/obsidian_tile": "block/obsidian_tile_all",
    "block/silverwood_leaves": "block/silverwood_leaves_all",
    "block/silverwood_log": "block/silverwood_log_side",
    "item/boots_of_the_traveler": "item/boots_of_the_traveller",
    "item/phial_of_essentia": "item/essentia_phial",
    "item/phial_of_essentia_overlay": "item/essentia_phial_overlay",
    "item/robe_boots": "item/thaumaturges_boots",
    "item/robe_chestplate": "item/thaumaturges_robe",
    "item/robe_leggings": "item/thaumaturges_leggings",
    "entity/equipment/humanoid/robe": "entity/equipment/humanoid/robes",
    "entity/equipment/humanoid_leggings/robe": "entity/equipment/humanoid_leggings/robes",
    **{f"block/obsidian_totem_face_{i}": f"block/obsidian_totem_carving_{i}" for i in range(4)},
}
FOLIAGE = 0x48B518
INFUSED = {"air": 0xFFFF7E, "fire": 0xFF3C01, "water": 0x0090FF, "earth": 0x00A000}
CANDLES = {
    "white": 0xF0F0F0, "orange": 0xEB8844, "magenta": 0xC354CD, "light_blue": 0x6689D3, "yellow": 0xDECF2A,
    "lime": 0x41CD34, "pink": 0xD88198, "gray": 0x434343, "light_gray": 0xA0A0A0, "cyan": 0x287697,
    "purple": 0x7B2FBE, "blue": 0x253192, "brown": 0x51301A, "green": 0x3B511A, "red": 0xB3312C, "black": 0x1E1B1B,
}


def three(name):
    return Image.open(THREE / f"{name}.png").convert("RGBA")


def tinted(image, colour):
    bands = image.split()
    parts = [band.point([v * (colour >> shift & 255) // 255 for v in range(256)])
             for band, shift in zip(bands, (16, 8, 0))]
    return Image.merge("RGBA", (*parts, bands[3]))


def infused(colour):
    glow = tinted(three("block/infused_stone_overlay"), colour)
    stone, out = three("block/infused_stone"), Image.new("RGBA", glow.size)
    for y in range(0, glow.height, 16):
        out.paste(stone, (0, y))
    out.alpha_composite(glow)
    return out


def mirrored_limb(net):
    out = Image.new("RGBA", (16, 16))
    for source, x in (((4, 0, 8, 4), 4), ((8, 0, 12, 4), 8), ((0, 4, 4, 16), 8), ((4, 4, 8, 16), 4),
                      ((8, 4, 12, 16), 0), ((12, 4, 16, 16), 12)):
        out.paste(net.crop(source).transpose(Image.Transpose.FLIP_LEFT_RIGHT), (x, source[1]))
    return out


def brainy_zombie():
    out = three("entity/bzombie")
    out.alpha_composite(out.crop((32, 0, 64, 16)), (0, 0))
    out.paste((0, 0, 0, 0), (32, 0, 64, 16))
    out.paste(mirrored_limb(out.crop((40, 16, 56, 32))), (32, 48))
    out.paste(mirrored_limb(out.crop((0, 16, 16, 32))), (16, 48))
    return out


def goggles_and_boots():
    out = three("entity/equipment/humanoid/goggles")
    boots = three("entity/equipment/humanoid/bootstraveler")
    out.alpha_composite(boots.resize(out.size, Image.Resampling.NEAREST))
    return out


def glass():
    out = three("block/warded_glass")
    out.alpha_composite(three("block/warded_glass_frame"))
    return out


def charged(face):
    out = three(f"block/obsidian_totem_carving_{face}")
    dark = {(x, y) for x in range(16) for y in range(16) if sum(out.getpixel((x, y))[:3]) < 28}
    for x, y in dark:
        inside = sum(near in dark for near in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)))
        out.putpixel((x, y), ((0x2A, 0x5A, 0x78), (0x2A, 0x7A, 0xA0), (0x3A, 0xA0, 0xD0), (0x4F, 0xC3, 0xE8),
                              (0xA0, 0xF0, 0xFF))[inside] + (255,))
    return out


def main():
    made = {f"{kind}/{name}": f"{kind}/{name}" for kind, names in SAME.items() for name in names.split()}
    made.update(RENAMED)
    drawn = {name: three(source) for name, source in made.items()}
    drawn["block/greatwood_leaves"] = tinted(three("block/greatwood_leaves_all"), FOLIAGE)
    drawn["block/warded_glass"] = glass()
    drawn["block/candle_wick"] = three("block/tallow_candle_wick")
    drawn["entity/brainy_zombie"] = brainy_zombie()
    drawn["entity/equipment/humanoid/special"] = goggles_and_boots()
    for colour, value in CANDLES.items():
        drawn[f"block/candle_{colour}"] = tinted(three("block/tallow_candle").crop((0, 0, 16, 16)), value)
    for kind, value in INFUSED.items():
        drawn[f"block/{kind}_infused_stone"] = infused(value)
        made[f"block/{kind}_infused_stone"] = "block/infused_stone_overlay"
    for face in range(4):
        drawn[f"block/obsidian_totem_charged_face_{face}"] = charged(face)

    path = MOD / "asset-map.json"
    assets = json.loads(path.read_text(encoding="utf-8"))
    entries = {entry["out"]: entry for entry in assets["generated"]}
    for name, image in drawn.items():
        image.save(OURS / f"{name}.png", optimize=True)
        frames = THREE / f"{made.get(name, name)}.png.mcmeta"
        if name in made and frames.is_file():
            shutil.copyfile(frames, OURS / f"{name}.png.mcmeta")
        out = f"content/assets/thaumrust_4/textures/{name}.png"
        if out not in entries:
            raise SystemExit(f"{out} is not in asset-map.json")
        entries[out] = {"source": "art/from_thaumrust_3.py", "out": out, "origin": "generated",
                        "method": "the art of ThaumRust 3"}
    assets["generated"] = [entries[entry["out"]] for entry in assets["generated"]]
    path.write_text(json.dumps(assets, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(drawn)} textures from ThaumRust 3")


if __name__ == "__main__":
    main()
