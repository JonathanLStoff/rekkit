import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_lib import *

GORE = GRASS_SOUND
PLANT_BOX = (3, 0, 3, 13, 9.6, 13)
UNBREAKABLE = -1.0
UNLIMITED = 6000000.0
PORTAL_BLAST = 200000.0


def argb(hexcolour):
    return 0xFF000000 | int(hexcolour, 16)


def invisible(name, hardness=0.0, resistance=0.0, light=None):
    block(name, "stone", hardness, resistance, sounds=STONE, light=light, item=False)
    put_model(name, {"elements": []})
    blockstate(name, {"": (name, {})})
    loot(name)


def solid(name, hardness, resistance, *, light=None, tool="pickaxe", sounds=STONE, item=True):
    block(name, "stone", hardness, resistance, sounds=sounds, tool=tool, light=light, item=item)
    model(name, "cube_all", all=name)
    blockstate(name, {"": (name, {})})
    if item:
        held(name, f"block/{name}")
        self_loot(name)
    else:
        loot(name)


def shaped(name, hardness, resistance, parts, *, light=None, tool="pickaxe", sounds=STONE, item=True):
    block(name, "stone", hardness, resistance, sounds=sounds, tool=tool, light=light, item=item)
    boxes(name, {"all": name}, *parts)
    blockstate(name, {"": (name, {})})
    if item:
        held(name, f"block/{name}")
        self_loot(name)
    else:
        loot(name)


def fibre(name, sounds=GORE):
    block(name, "short_grass", 1.0, 5.0, sounds=sounds)
    boxes(name, {"all": name}, PLANT_BOX, render="minecraft:cutout")
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def flux_state(name):
    block(name, "water", -1.0, 100.0, sounds=GORE, item=False)
    put_model(name, {"elements": []})
    blockstate(name, {f"level={n}": (name, {}) for n in range(8)})


def fluid(name, sprite, tint, *, light=None, bucket=None):
    definition = {"sprite": tx(sprite), "tint": argb(tint), "world": {"tick_delay": 10, "bucket": False}}
    if light is not None:
        definition["light_level"] = light
    if bucket:
        definition["bucket_item"] = full(bucket)
    write(DATA / f"horizon/fluid/{name}.json", definition)


def dark():
    invisible("energized_aura_node")
    invisible("glimmer_of_light", light=15)
    invisible("warding_aura")
    invisible("static_field")
    invisible("sapping_field")
    invisible("impassable", UNBREAKABLE, UNLIMITED)
    invisible("eldritch_nothing", UNBREAKABLE, UNLIMITED, light=3)

    block("mana_pod", "dandelion", 0.5, 0.0, sounds=GRASS_SOUND, item=False)
    for age in range(8):
        cross(f"mana_pod_{age}")
    blockstate("mana_pod", {f"age={age}": (f"mana_pod_{age}", {}) for age in range(8)})
    loot("mana_pod")

    solid("infernal_furnace", 10.0, 500.0, light=3, item=False)
    blockstate("infernal_furnace", {f"cell={c}": ("infernal_furnace", {}) for c in range(27)})
    solid("warded_stone", 2.0, 10.0, item=False)
    solid("portable_hole", UNBREAKABLE, UNLIMITED, light=10, tool=None, item=False)

    solid("crusted_taint", 2.0, 10.0, sounds=GORE)
    solid("tainted_soil", 2.0, 10.0, sounds=GORE, tool="shovel")
    for name in ("fibrous_taint", "tainted_grass", "tainted_plant"):
        fibre(name)

    block("spore_stalk", "short_grass", 1.0, 5.0, sounds=GORE)
    for mature, tex in (("false", "spore_stalk"), ("true", "spore_stalk_mature")):
        boxes(f"spore_stalk_{mature}", {"all": tex}, PLANT_BOX, render="minecraft:cutout")
    blockstate("spore_stalk", {"mature=false": ("spore_stalk_false", {}), "mature=true": ("spore_stalk_true", {})})
    held("spore_stalk", "block/spore_stalk_false")
    self_loot("spore_stalk")

    shaped("eldritch_altar", 50.0, 20000.0, [(1, 0, 1, 15, 12, 15), (3, 12, 3, 13, 16, 13)], light=8, tool=None)
    blockstate("eldritch_altar", {f"eyes={e}": ("eldritch_altar", {}) for e in range(5)})
    shaped("eldritch_obelisk", 50.0, 20000.0, [(3, 0, 3, 13, 16, 13)], light=8, tool=None)
    shaped("eldritch_capstone", 50.0, 20000.0, [(3, 0, 3, 13, 12, 13), (2, 12, 2, 14, 16, 14)], light=8, tool=None)
    solid("glowing_crusted_stone", 2.0, 30.0, light=12)
    solid("glyphed_stone", 2.0, 30.0, light=12)
    loot("glyphed_stone", pool(drop("eldritch_eye")))
    solid("ancient_doorway", UNBREAKABLE, UNLIMITED, light=12, tool=None, item=False)
    solid("ancient_locking_mechanism", UNBREAKABLE, UNLIMITED, light=5, tool=None)
    solid("crusted_opening", 15.0, 30.0, light=4)
    solid("runed_stone", 15.0, 30.0, light=0)
    solid("eldritch_portal", UNBREAKABLE, PORTAL_BLAST, light=15, tool=None, item=False)

    flux_state("flux_goo")
    flux_state("flux_gas")
    fluid("purifying_fluid", "purifying_fluid_all", "d0f4ff", light=10, bucket="purifying_fluid_bucket")
    fluid("liquid_death", "liquid_death_all", "2a1a3a", light=8, bucket="liquid_death_bucket")


def main():
    dark()
    write_tags()
    write(CONTENT.parent / "lang/dark.part.json", dict(sorted(LANG.items())))
    print(f"dark blocks {sum(1 for k in LANG if k.startswith(f'block.{MOD}.'))}, textures {len(TEXTURES)}")


if __name__ == "__main__":
    main()
