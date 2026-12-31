import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_lib import *

ELEMENTS = ("air", "fire", "water", "earth", "order", "entropy")
ORE_STONES = [f"{e}_infused_stone" for e in ELEMENTS]
CLUSTERS = [f"{e}_crystal_cluster" for e in ELEMENTS] + ["mixed_crystal_cluster"]
WOODS = ("greatwood", "silverwood")
PLANTS = ["shimmerleaf", "cinderpearl", "ethereal_bloom", "vishroom"]
COLOURS = ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
           "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black")
CANDLES = [f"{c}_tallow_candle" for c in COLOURS]
FACINGS = {"up": {}, "down": {"x": 180}, "north": {"x": 90}, "south": {"x": 270},
           "west": {"x": 90, "y": 90}, "east": {"x": 90, "y": 270}}
TIER = {
    "diamond": ["obsidian_tile", "obsidian_totem", "paving_stone_of_travel", "paving_stone_of_warding"],
    "iron": ["thaumium_block"],
    "stone": ["arcane_stone_block", "arcane_stone_bricks", "ancient_stone", "ancient_rock", "crusted_stone",
              "ancient_stone_pedestal", "golem_fetter", "arcane_stone_stairs", "ancient_stone_stairs",
              "arcane_stone_slab", "ancient_stone_slab", "amber_block", "amber_bricks"],
}
ORE_TIER = ["cinnabar_ore", *ORE_STONES, "amber_bearing_stone"]
STONE_SOUNDS = STONE
GLASS = "minecraft:glass"


def fortune_drop(item, low, high):
    return {"type": "minecraft:item", "name": full(item), "modifier": [
        {"type": "minecraft:set_count", "count": {"min": low, "max": high}},
        {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune", "formula": "minecraft:ore_drops"}]}


def ores():
    for name in ORE_TIER:
        cube(name, "stone", 1.5, 5.0, STONE_SOUNDS, tool="pickaxe")
        tag("minecraft/tags/block/needs_iron_tool", name)
    for e in ELEMENTS:
        name = f"{e}_infused_stone"
        loot(name, pool(drop(name), condition=SILK), pool(fortune_drop(f"{e}_shard", 1, 3), condition=neg(SILK)))
    loot("amber_bearing_stone", pool(drop("amber_bearing_stone"), condition=SILK),
         pool(fortune_drop("amber", 1, 2), condition=neg(SILK)))
    loot("cinnabar_ore", pool(drop("cinnabar_ore")))


def crystals():
    for name in CLUSTERS + ["strange_crystals"]:
        texture = "mixed_crystal_cluster" if name == "mixed_crystal_cluster" else f"crystal_{name.split('_')[0]}"
        block(name, "glass", 0.7, 1.0, sounds=GLASS, light=7)
        boxes(name, {"all": texture}, (5, 0, 5, 8, 8, 8), (8, 0, 7, 11, 11, 10), (6, 0, 10, 9, 6, 13),
              render="minecraft:cutout")
        blockstate(name, {f"facing={f}": (name, turn) for f, turn in FACINGS.items()})
        held(name, f"block/{name}")
    for e in ELEMENTS:
        loot(f"{e}_crystal_cluster", pool(drop(f"{e}_shard", 6)))
    loot("mixed_crystal_cluster", *[pool(drop(f"{e}_shard")) for e in ELEMENTS])
    loot("strange_crystals", pool(drop("balanced_shard")))


def woods():
    for w in WOODS:
        log(f"{w}_log", 2.5, 2.5)
        self_loot(f"{w}_log")
        leaves(f"{w}_leaves")
        sapling(f"{w}_sapling")
        planks(w)
        block(f"{w}_slab", "oak_slab", 2.0, 5.0, sounds=WOOD, tool="axe", fuel=150)
        slab_model(f"{w}_slab", {"all": f"{w}_planks"})
        block(f"{w}_stairs", "oak_stairs", 2.0, 5.0, sounds=WOOD, tool="axe")
        stairs_model(f"{w}_stairs", {"all": f"{w}_planks"})
    log("silverwood_knot", 2.5, 2.5, side="silverwood_knot", item=False, end="silverwood_knot")
    loot("silverwood_knot")
    for reg in ("block", "item"):
        tag(f"minecraft/tags/{reg}/logs", "greatwood_log", "silverwood_log")
        tag(f"minecraft/tags/{reg}/logs_that_burn", "greatwood_log", "silverwood_log")
        tag(f"minecraft/tags/{reg}/leaves", "greatwood_leaves", "silverwood_leaves")
        tag(f"minecraft/tags/{reg}/planks", "greatwood_planks", "silverwood_planks")
        tag(f"minecraft/tags/{reg}/saplings", "greatwood_sapling", "silverwood_sapling")
        tag(f"minecraft/tags/{reg}/wooden_slabs", "greatwood_slab", "silverwood_slab")
        tag(f"minecraft/tags/{reg}/wooden_stairs", "greatwood_stairs", "silverwood_stairs")


def plants():
    for name in PLANTS:
        flower(name, "dandelion")


def totem_models(prefix, faces, top):
    for i in range(4):
        model(f"{prefix}_{i}", "cube", up=top, down=top, north=f"{faces}_{i}", east=f"{faces}_{(i + 1) % 4}",
              south=f"{faces}_{(i + 2) % 4}", west=f"{faces}_{(i + 3) % 4}")


def stones():
    for name in ("obsidian_tile", "paving_stone_of_travel", "paving_stone_of_warding", "thaumium_block",
                 "tallow_block", "arcane_stone_block", "arcane_stone_bricks", "ancient_rock",
                 "crusted_stone", "ancient_stone_pedestal"):
        cube(name, "stone", 2.0, 10.0, STONE_SOUNDS, tool="pickaxe")
    cube("amber_block", "stone", 1.5, 5.0, STONE_SOUNDS, tool="pickaxe")
    cube("amber_bricks", "stone", 1.5, 5.0, STONE_SOUNDS, tool="pickaxe")
    cube("warded_glass", "glass", 1.5, 5.0, GLASS, render="minecraft:translucent")
    block("obsidian_totem", "stone", 2.0, 10.0, sounds=STONE_SOUNDS, tool="pickaxe")
    totem_models("obsidian_totem", "obsidian_totem_face", "obsidian_totem_top")
    totem_models("obsidian_totem_charged", "obsidian_totem_charged_face", "obsidian_totem_top")
    blockstate_random("obsidian_totem", {"charged=false": [f"obsidian_totem_{i}" for i in range(4)],
                                         "charged=true": [f"obsidian_totem_charged_{i}" for i in range(4)]})
    held("obsidian_totem", "block/obsidian_totem_0")
    self_loot("obsidian_totem")
    block("golem_fetter", "stone", 2.0, 10.0, sounds=STONE_SOUNDS, tool="pickaxe")
    model("golem_fetter", "cube_all", all="golem_fetter")
    model("golem_fetter_active", "cube_all", all="golem_fetter_active")
    blockstate("golem_fetter", {"active=false": ("golem_fetter", {}), "active=true": ("golem_fetter_active", {})})
    held("golem_fetter", "block/golem_fetter")
    self_loot("golem_fetter")
    block("ancient_stone", "stone", 2.0, 10.0, sounds=STONE_SOUNDS, tool="pickaxe")
    blockstate_random("ancient_stone", {"": [f"ancient_stone_{i}" for i in (1, 2, 3)]})
    for i in (1, 2, 3):
        model(f"ancient_stone_{i}", "cube_all", all=f"ancient_stone_{i}")
    held("ancient_stone", "block/ancient_stone_1")
    self_loot("ancient_stone")
    for name, tex in (("arcane_stone", "arcane_stone_block"), ("ancient_stone", "ancient_stone_1")):
        block(f"{name}_stairs", "stone_stairs", 2.0, 10.0, sounds=STONE_SOUNDS, tool="pickaxe")
        stairs_model(f"{name}_stairs", {"all": tex})
        block(f"{name}_slab", "stone_slab", 2.0, 10.0, sounds=STONE_SOUNDS, tool="pickaxe")
        slab_model(f"{name}_slab", {"all": tex})
    for name in TIER["diamond"]:
        tag("minecraft/tags/block/needs_diamond_tool", name)
    for name in TIER["iron"]:
        tag("minecraft/tags/block/needs_iron_tool", name)
    for name in TIER["stone"]:
        tag("minecraft/tags/block/needs_stone_tool", name)


def candles():
    for name in CANDLES:
        colour = name[:-len("_tallow_candle")]
        block(name, "snow", 0.1, sounds="minecraft:white_wool", light=14)
        put_model(name, {"textures": {"body": tx(f"candle_{colour}"), "wick": tx("candle_wick"),
                                      "particle": tx(f"candle_{colour}")},
                         "display": DISPLAY, "render_type": "minecraft:cutout", "elements": [
                             {"from": [6, 0, 6], "to": [10, 8, 10],
                              "faces": {s: {"texture": "#body", **({"cullface": s} if s == "down" else {})} for s in SIDES}},
                             {"from": [7.5, 8, 7.5], "to": [8.5, 10, 8.5],
                              "faces": {s: {"texture": "#wick"} for s in SIDES}}]})
        blockstate(name, {"": (name, {})})
        held(name, f"block/{name}")
        self_loot(name)


def nitor_and_flesh():
    block("nitor", "glass", 0.0, 0.0, sounds="minecraft:white_wool", light=15, item=False)
    model("nitor", "cube_all", render="minecraft:translucent", all="nitor")
    blockstate("nitor", {"": ("nitor", {})})
    loot("nitor")
    cube("block_of_flesh", "stone", 2.0, 10.0, "minecraft:slime_block", title="Block of Flesh")


def main():
    ores()
    crystals()
    woods()
    plants()
    stones()
    candles()
    nitor_and_flesh()
    write_tags()
    write(CONTENT.parent / "lang/blocks.part.json", dict(sorted(LANG.items())))
    names = sorted(k.split(".")[-1] for k in LANG if k.startswith(f"block.{MOD}."))
    assert len(names) == 71, f"expected 71 blocks, got {len(names)}"
    art = ROOT / "mods" / MOD / "art"
    art.mkdir(parents=True, exist_ok=True)
    lines = sorted(f"assets/{MOD}/textures/block/{t}.png" for t in TEXTURES)
    (art / "needed_blocks.txt").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"blocks {len(names)}, textures {len(TEXTURES)}")


if __name__ == "__main__":
    main()
