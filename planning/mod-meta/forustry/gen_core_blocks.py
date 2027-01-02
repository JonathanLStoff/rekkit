"""Soils, ores, storage blocks, the liquids and their containers (BlockSoil, BlockResourceOre, BlockResourceStorage,
BlockForustryFluid, ItemLiquidContainer). Run with `python mods/forustry/gen_core_blocks.py`."""

import json

from gen_lib import (ASSETS, CONTENT, DATA, MOD, ROOT, art, block, blockstate, contract as write_contract, cube, held, in_tab, item,
                     named, recipe, shapeless, tag, write)
from gen_steps import became, holds, put, scoop, test, use, wait

OUTLINE = json.loads((ROOT / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))
ATTRIBUTES = {e["id"]: e["attributes"] for kind in ("blocks", "items") for e in OUTLINE[kind]}

# name: (title, colour, original still sprite, container types)
ALL = ("bucket", "can", "wax_capsule", "refractory")
FLUIDS = {
    "ethanol": ("Ethanol", (255, 111, 0), "bioethanol", ALL),
    "biomass": ("Biomass", (100, 132, 41), "biomass", ALL),
    "glass": ("Liquid Glass", (164, 164, 164), "glass", ("bucket",)),
    "honey": ("Honey", (255, 196, 35), "for.honey", ALL),
    "ice": ("Crushed Ice", (175, 242, 255), "ice", ALL),
    "juice": ("Fruit Juice", (168, 201, 114), "juice", ALL),
    "milk": ("Milk", (255, 255, 255), "milk", ()),
    "seed_oil": ("Seed Oil", (255, 255, 168), "seedoil", ALL),
    "short_mead": ("Short Mead", (239, 154, 56), "short.mead", ALL),
    "mead": ("Mead", (202, 102, 0), "mead", ALL),
}
# 1.4.7 only: no colour in the 1.7.10 Fluids table, the game's own liquids' is used.
OLD_FLUIDS = {"water": ("Water", (63, 118, 228), ("can", "wax_capsule", "refractory")),
              "lava": ("Lava", (255, 106, 0), ("can", "refractory"))}
CONTAINERS = {"can": ("Can", "can"), "wax_capsule": ("Capsule", "capsule"), "refractory": ("Capsule", "refractory"),
              "bucket": ("Bucket", "bucket")}
DRINK = {"minecraft:food": {"nutrition": 2, "saturation": 0.8},
         "minecraft:consumable": {"animation": "drink", "sound": "minecraft:entity.generic.drink",
                                  "has_consume_particles": False}}


def attribute(name, index):
    level, text = ATTRIBUTES[name][index].split(": ", 1)
    return int(level[1:]), text


def proves(title, pairs, *steps):
    """A scenario for [(block or item, index of its attribute)], all of one level."""
    levels = {}
    for pair in pairs:
        level, text = attribute(*pair)
        levels.setdefault(level, set()).add(text)
    first, *rest = sorted(levels)
    made = test(title, first, sorted(levels[first]), *steps)
    more = [(level, sorted(levels[level])) for level in rest]  # the same steps again for each other level
    return {**made, "for": sorted({name for name, _ in pairs}), **({"more": more} if more else {})}


def contract(name, scenarios, **facts):
    """gen_lib's, with a scenario of each level the steps prove."""
    out = []
    for scenario in scenarios:
        scenario = dict(scenario)
        more = scenario.pop("more", [])
        title = scenario["name"].rsplit(" (", 1)[0]
        out += [scenario, *({**scenario, "name": f"{title} ({level})", "level": level, "covers": covers} for level, covers in more)]
    write_contract(name, out, **facts)


def storage_and_ores():
    stone = {"tool": "pickaxe"}
    full_cube = lambda name: proves(f"{name} is a full block", [(name, 0)], put(0, 0, 0, name), put(0, 1, 0, "minecraft:torch"),
                                    wait(5), became(0, 1, 0, "minecraft:torch"))
    for name, title, source in (("ore_apatite", "Apatite Ore", "ores/apatite"), ("ore_tin", "Tin Ore", "ores/tin"),
                                ("block_apatite", "Block of Apatite", "storage/apatite"),
                                ("block_tin", "Block of Tin", "storage/tin"),
                                ("block_bronze", "Block of Bronze", "storage/bronze")):
        sheet = art(source, name)
        ore = name.startswith("ore_")
        block(name, title, 3.0, resistance=5.0, drops=False if name == "ore_apatite" else None, **stone)
        cube(name, {"all": name})
        held(name, f"block/{name}")
        blockstate(name, {"": (name, {})})
        metal = name.split("_", 1)[1]
        group = "ores" if ore else "storage_blocks"
        for kind in ("block", "item"):
            tag(f"c/tags/{kind}/{group}/{metal}", name)
        if ore:
            tag("minecraft/tags/block/needs_stone_tool", name)

        scenarios = []
        if name == "ore_apatite":
            points = lambda regex: [{"tp": [0, 0, -1]}, wait(40), {"command": "experience query @s points"}, {"expect_message": regex}]
            scenarios = [
                test("a mined ore gives 1 to 4 experience", 3, "gives 1 to 4 experience when broken",
                     {"command": "experience set @s 0 points"}, {"command": "experience set @s 0 levels"}, put(0, 0, -1, name),
                     {"command": "gamemode survival"}, {"hold": "minecraft:iron_pickaxe"}, wait(5), {"tp": [0, 0, 1]},
                     {"break": [0, 0, -1]}, wait(20), points("has [1-4] experience points"), {"command": "gamemode creative"}),
                proves("a mined ore gives apatite", [(name, 1)], put(0, 0, -1, name), wait(2),
                       {"command": "gamemode survival"}, {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, -1]},
                       wait(40), {"expect_item": [f"{MOD}:apatite", ">=2"]}, {"expect_item": [f"{MOD}:apatite", "<=6"]},
                       {"command": "gamemode creative"}),
                proves("apatite ore generates in stone", [(name, 2)],
                       {"command": "fill ~ ~ ~2 ~12 ~8 ~14 minecraft:stone"},
                       *[{"place": "feature", "id": f"{MOD}:{name}", "at": [6, 4, 8]}] * 3,
                       {"expect_blocks": [0, 0, 2, 12, 8, 14, f"{MOD}:{name}", ">=1"]}),
            ]
        elif name == "ore_tin":
            scenarios = [
                proves("a mined ore gives itself", [(name, 1)], put(0, 0, -1, name), wait(2),
                       {"command": "gamemode survival"}, {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, -1]},
                       wait(40), {"expect_item": [f"{MOD}:{name}", "==1"]}, {"command": "gamemode creative"}),
                proves("tin ore generates in stone", [(name, 2)], {"command": "fill ~ ~ ~2 ~8 ~6 ~10 minecraft:stone"},
                       *[{"place": "feature", "id": f"{MOD}:{name}", "at": [4, 3, 6]}] * 3,
                       {"expect_blocks": [0, 0, 2, 8, 6, 10, f"{MOD}:{name}", ">=1"]}),
            ]
        else:
            nine = {"apatite": "apatite", "tin": "ingot_tin", "bronze": "ingot_bronze"}[metal]
            gem = f"#c:{'gems' if metal == 'apatite' else 'ingots'}/{metal}"
            tag(f"c/tags/item/{'gems' if metal == 'apatite' else 'ingots'}/{metal}", nine)
            recipe(name, ["###", "###", "###"], {"#": gem})
            shapeless(f"{nine}_from_block", [f"{MOD}:{name}"], count=9, result=nine)
            scenarios = [
                proves("drops itself", [(name, 1)], put(0, 0, -1, name), wait(2), {"command": "gamemode survival"},
                       {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, -1]}, wait(20),
                       {"command": "tp @e[type=item,distance=..16] @p"}, wait(30),
                       {"expect_item": [f"{MOD}:{name}", "==1"]}, {"command": "gamemode creative"}),
                proves("is in the c tag", [(name, 2)], put(0, 0, 0, name),
                       {"ctl": ["command", f"execute if block {{x}} {{y}} {{z}} #c:storage_blocks/{metal}"],
                        "at": [0, 0, 0], "expect": "Test passed"}),
            ]
        contract(name, [full_cube(name), *scenarios], shape="full", facing="none", faces={"all": sheet}, gui=None)

    for ore, result, experience in (("ore_apatite", "apatite", 0.5), ("ore_tin", "ingot_tin", 0.5)):
        for kind, time in (("smelting", 200), ("blasting", 100)):
            write(DATA / f"recipe/{result}_from_{kind}_{ore}.json", {
                "type": f"minecraft:{kind}", "ingredient": f"{MOD}:{ore}", "result": {"id": f"{MOD}:{result}"},
                "experience": experience, "cookingtime": time})

    fortune = {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune", "formula": "minecraft:ore_drops"}
    write(DATA / "loot_table/blocks/ore_apatite.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{
        "type": "minecraft:alternatives", "children": [
            {"type": "minecraft:item", "condition": "minecraft:tool/can_silk_touch", "name": f"{MOD}:ore_apatite"},
            {"type": "minecraft:item", "name": f"{MOD}:apatite", "modifier": [
                {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 2, "max": 6}},
                fortune, {"type": "minecraft:explosion_decay"}]}]}]}],
        "random_sequence": f"{MOD}:blocks/ore_apatite"})

    weighted = {"type": "minecraft:weighted_list", "distribution": [{"data": 1, "weight": 4}, {"data": 0, "weight": 1}]}
    for name, size, count, low, high in (("ore_apatite", 36, weighted, 56, 239), ("ore_tin", 6, 18, 16, 91)):
        write(DATA / f"worldgen/feature/{name}.json", {
            "type": "minecraft:ore", "size": size, "discard_chance_on_air_exposure": 0.0,
            "targets": [{"target": {"predicate_type": "minecraft:block_match", "block": "minecraft:stone"},
                         "state": f"{MOD}:{name}"}]})
        write(DATA / f"worldgen/placed_feature/{name}.json", {"feature": f"{MOD}:{name}", "placement": [
            {"type": "minecraft:count", "count": count}, {"type": "minecraft:in_square"},
            {"type": "minecraft:height_range", "height": {"type": "minecraft:uniform", "min_inclusive": {"absolute": low},
                                                         "max_inclusive": {"absolute": high}}},
            {"type": "minecraft:biome"}]})
    write(DATA / "neoforge/biome_modifier/ores.json", {
        "type": "neoforge:add_features", "biomes": "#minecraft:is_overworld",
        "features": [f"{MOD}:ore_apatite", f"{MOD}:ore_tin"], "step": "underground_ores"})


def soils():
    humus, bog, peat = art("soil/humus", "soil_humus"), art("soil/bog", "soil_bog_earth"), art("soil/peat", "soil_peat")
    ticking = lambda key: {"property": key, "values": ["0", "1", "2", "3"]}
    for name, title, prop, tool in (("soil_humus", "Humus", "grade", "shovel"),
                                    ("soil_bog_earth", "Bog Earth", "maturity", "shovel"), ("soil_peat", "Peat", None, None)):
        more = {"states": {prop: {"type": "enum", "values": ["0", "1", "2", "3"]}}, "default": {prop: "0"},
                "random_ticks": ticking(prop)} if prop else {}
        block(name, title, 0.5, tool=tool, sounds="minecraft:grass_block", template="minecraft:dirt", drops=False, **more)
        cube(name, {"all": name})
        held(name, f"block/{name}")
    cube("soil_bog_earth_ripe", {"all": "soil_peat"})
    blockstate("soil_humus", {"": ("soil_humus", {})})
    blockstate("soil_peat", {"": ("soil_peat", {})})
    blockstate("soil_bog_earth", {f"maturity={n}": ("soil_bog_earth_ripe" if n == 3 else "soil_bog_earth", {})
                                  for n in range(4)})

    survives = {"type": "minecraft:survives_explosion"}
    ripe = {"type": "minecraft:block_state_property", "block": f"{MOD}:soil_bog_earth", "properties": {"maturity": "3"}}
    drop = lambda name, **more: {"type": "minecraft:item", "name": name, **more}
    pool = lambda entry, **more: {"rolls": 1, "condition": survives, "entries": [entry], **more}
    for name, pools in (
            ("soil_humus", [pool(drop("minecraft:dirt"))]),
            ("soil_peat", [pool(drop(f"{MOD}:peat")), pool(drop("minecraft:dirt"))]),
            ("soil_bog_earth", [
                pool({"type": "minecraft:alternatives", "children": [
                    drop(f"{MOD}:peat", condition=ripe), drop(f"{MOD}:soil_bog_earth")]}),
                pool(drop("minecraft:dirt", condition=ripe))])):
        write(DATA / f"loot_table/blocks/{name}.json",
              {"type": "minecraft:block", "pools": pools, "random_sequence": f"{MOD}:blocks/{name}"})

    dirt, sand = "minecraft:dirt", "#c:sands"
    for suffix, core, count in (("compost", f"{MOD}:fertilizer_bio", 8), ("fertilizer", f"{MOD}:fertilizer_compound", 8)):
        recipe(f"soil_humus_from_{suffix}", ["###", "#X#", "###"], {"#": dirt, "X": core}, count=count, result="soil_humus")
    for suffix, core, count in (("bucket", "minecraft:water_bucket", 4), ("can", f"{MOD}:can_water", 6),
                                ("capsule", f"{MOD}:wax_capsule_water", 6), ("refractory", f"{MOD}:refractory_water", 6)):
        recipe(f"soil_bog_earth_from_{suffix}", ["#Y#", "YXY", "#Y#"], {"#": dirt, "Y": sand, "X": core},
               count=count, result="soil_bog_earth")

    mine = lambda name: [put(0, 0, -1, name), wait(2), {"command": "gamemode survival"},
                         {"ctl": ["command", "setblock {x} {y} {z} minecraft:air destroy"], "at": [0, 0, -1]}, wait(40)]
    creative = {"command": "gamemode creative"}
    speed = lambda n: {"command": f"gamerule random_tick_speed {n}"}
    contract("soil_humus", [
        proves("breaking gives dirt", [("soil_humus", 2)], *mine("soil_humus"), {"expect_item": ["minecraft:dirt", "==1"]}, creative),
        proves("roots wear it to sand", [("soil_humus", 1)], put(0, 0, 0, "soil_humus[grade=2]"),
               put(1, 1, 0, "minecraft:oak_log"), speed(4096), wait(1500), speed(3), became(0, 0, 0, "minecraft:sand")),
        proves("keeps its grade", [("soil_humus", 3)], put(0, 0, 0, "soil_humus[grade=2]"), {"reload_chunk": True},
               {"expect_block": [0, 0, 0, f"{MOD}:soil_humus.*grade[^0-9]+2"]}),
        proves("is a full block", [("soil_humus", 0)], put(0, 0, 0, "soil_humus"),
               put(0, 1, 0, "minecraft:torch"), wait(5), became(0, 1, 0, "minecraft:torch")),
        proves("a sapling stands on it", [("soil_humus", 4)], put(0, 0, 0, "soil_humus"),
               put(0, 1, 0, "minecraft:oak_sapling"), wait(10), became(0, 1, 0, "minecraft:oak_sapling")),
    ], shape="full", facing="none", faces={"all": humus}, gui=None)
    contract("soil_bog_earth", [
        proves("water ripens it", [("soil_bog_earth", 1)], put(0, 0, 0, "soil_bog_earth"), put(2, 0, 0, "minecraft:water"),
               speed(4096), wait(800), speed(3), {"expect_block": [0, 0, 0, f"{MOD}:soil_bog_earth.*maturity[^0-9]+3"]}),
        proves("breaking gives it back", [("soil_bog_earth", 2)], *mine("soil_bog_earth"),
               {"expect_item": [f"{MOD}:soil_bog_earth", "==1"]}, creative),
        proves("keeps its stage", [("soil_bog_earth", 3)], put(0, 0, 0, "soil_bog_earth[maturity=2]"), {"reload_chunk": True},
               {"expect_block": [0, 0, 0, f"{MOD}:soil_bog_earth.*maturity[^0-9]+2"]}),
        proves("is a full block", [("soil_bog_earth", 0)], put(0, 0, 0, "soil_bog_earth"),
               put(0, 1, 0, "minecraft:torch"), wait(5), became(0, 1, 0, "minecraft:torch")),
    ], shape="full", facing="none", faces={"all": bog}, gui=None)
    contract("soil_peat", [
        proves("breaking gives peat and dirt", [("soil_peat", 2)], *mine("soil_peat"),
               {"expect_item": [f"{MOD}:peat", "==1"]}, {"expect_item": ["minecraft:dirt", "==1"]}, creative),
        proves("does not ripen or wear", [("soil_peat", 1)], put(0, 0, 0, "soil_peat"), put(1, 1, 0, "minecraft:oak_log"),
               {"command": "gamerule random_tick_speed 4096"}, wait(400), {"command": "gamerule random_tick_speed 3"},
               became(0, 0, 0, f"{MOD}:soil_peat")),
        proves("is a full block", [("soil_peat", 0)], put(0, 0, 0, "soil_peat"), put(0, 1, 0, "minecraft:torch"), wait(5),
               became(0, 1, 0, "minecraft:torch")),
    ], shape="full", facing="none", faces={"all": peat}, gui=None)


def container(kind, fluid, title, colour):
    """A can, capsule or refractory capsule (two layers, the contents tinted) or a bucket (the engine makes the item)."""
    name = f"{kind}_{fluid or 'empty'}"
    word, sheet = CONTAINERS[kind]
    bottle = f"liquids/{sheet}.bottle"
    reference = art(bottle, bottle, kind="item")
    layers, tints = {"layer0": f"{MOD}:item/{bottle}"}, None
    if fluid:
        contents = f"liquids/{sheet}.contents"
        art(contents, contents, kind="item")
        layers["layer1"] = f"{MOD}:item/{contents}"
        tints = [{"type": "minecraft:constant", "value": v}
                 for v in (16777215, colour[0] << 16 | colour[1] << 8 | colour[2])]
    title = f"{title} {word}" if fluid else {"can": "Can", "wax_capsule": "Wax Capsule", "refractory": "Refractory Capsule"}[kind]
    if kind == "bucket":
        named("item", name, title)
        in_tab(name)
    else:
        item(name, title, bottle, components=DRINK) if fluid in ("honey", "juice") else item(name, title, bottle)
    write(ASSETS / f"models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": layers})
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}",
                                                   **({"tints": tints} if tints else {})}})
    return name, reference


def liquids():
    made = {}  # item name: reference
    for kind in ("can", "wax_capsule", "refractory"):
        name, reference = container(kind, None, "", None)
        made[name] = reference
    for fluid, (title, colour, still, kinds) in FLUIDS.items():
        sheet = art(f"liquid/{still}_still", f"fluid_{fluid}_still")
        write(DATA / f"horizon/fluid/fluid_{fluid}.json", {
            "sprite": f"{MOD}:block/fluid_{fluid}_still",
            "bucket_item": f"{MOD}:bucket_{fluid}" if kinds else "minecraft:milk_bucket",
            "world": {} if kinds else {"bucket": False}})
        for kind in ("fluid", "fluid_type", "block"):
            named(kind, f"fluid_{fluid}", title)
        tag("minecraft/tags/block/washed_away_by_fluids", f"fluid_{fluid}")
        for kind in kinds:
            name, reference = container(kind, fluid, title, colour)
            made[name] = reference
    for fluid, (title, colour, kinds) in OLD_FLUIDS.items():
        for kind in kinds:
            name, reference = container(kind, fluid, title, colour)
            made[name] = reference

    scenarios = {}  # the contract file a scenario shared by several is kept in
    keep = lambda name, *more: scenarios.setdefault(name, []).extend(more)
    poured = [(fluid, n * 4) for n, fluid in enumerate(f for f, v in FLUIDS.items() if v[3])]
    pour = [[put(x, 0, 0, "minecraft:stone"), {"tp": [x, 0, -1]}, {"use": f"{MOD}:bucket_{fluid}", "on": [x, 0, 0]}, wait(5),
             {"expect_blocks": [x - 1, 0, -1, x + 1, 1, 1, f"{MOD}:fluid_{fluid}", ">=1"]}] for fluid, x in poured]
    keep("fluid_ethanol", {**proves("every fluid is placed from its bucket", [(f"fluid_{f}", 0) for f, _ in poured], *pour),
                           "area": [36, 4]})
    keep("bucket_ethanol", {**proves("a bucket places its fluid", [(f"bucket_{f}", 1) for f, _ in poured], *pour),
                            "area": [36, 4]})
    keep("fluid_milk", proves("milk is a liquid block", [("fluid_milk", 0)], put(0, 0, 0, "fluid_milk"), wait(5),
                              {"expect_blocks": [-1, 0, -1, 1, 0, 1, f"{MOD}:fluid_milk", ">=1"]}))
    filled = [(kind, fluid) for fluid, v in FLUIDS.items() for kind in v[3] if kind != "bucket"]
    take = [[put(0, 0, 0, f"fluid_{fluid}"), scoop(f"{MOD}:{kind}_empty", 0),
             {"expect_item": [f"{MOD}:{kind}_{fluid}", "==1"]}] for kind, fluid in filled]
    taken = sorted({fluid for _, fluid in filled})
    keep("fluid_biomass", proves("containers take every fluid", [(f"fluid_{f}", i) for f in taken for i in (2, 3)], *take))
    keep("can_ethanol", proves("containers are filled from fluid blocks", [(f"{k}_{f}", 1) for k, f in filled], *take))
    # A bottler shows what a container holds.
    holding = [f"{kind}_{fluid}" for fluid, v in FLUIDS.items() for kind in v[3]]
    steps = []
    for n, name in enumerate(holding):
        fluid = next(f for f in FLUIDS if name.endswith(f"_{f}") and name[:-len(f) - 1] in ALL)
        steps += [put(n % 8 * 2, 0, n // 8 * 2, "bottler", Items=f'[{{Slot:2b,id:"{MOD}:{name}",count:1}}]'), wait(30),
                  {"expect_data": [n % 8 * 2, 0, n // 8 * 2,
                                   f"(fluid_{fluid}\\W+Amount\\W+1000|Amount\\W+1000\\W+Fluid\\W+{MOD}:fluid_{fluid})"]}]
    keep("can_biomass", {**proves("every container holds 1000 mb", [(name, 0) for name in holding], *steps), "area": [18, 12]})
    old = [f"{kind}_{fluid}" for fluid, (_, _, kinds) in OLD_FLUIDS.items() for kind in kinds]
    steps = []
    for n, name in enumerate(old):
        fluid = "lava" if name.endswith("lava") else "water"
        steps += [put(n * 2, 0, 0, "bottler", Items=f'[{{Slot:2b,id:"{MOD}:{name}",count:1}}]'), wait(30),
                  {"expect_data": [n * 2, 0, 0, f"(minecraft:{fluid}\\W+Amount\\W+1000|Amount\\W+1000\\W+Fluid\\W+minecraft:{fluid})"]}]
    keep(old[0], proves("water and lava containers hold 1000 mb", [(name, 0) for name in old], *steps),
         proves("water and lava containers fill from the world", [(name, 1) for name in old],
                *[[put(0, 0, 0, "minecraft:lava" if name.endswith("lava") else "minecraft:water"),
                   scoop(f"{MOD}:{name.rsplit('_', 1)[0]}_empty", 0),
                   {"expect_item": [f"{MOD}:{name}", "==1"]}] for name in old]))
    empties = [f"{kind}_empty" for kind in ("can", "wax_capsule", "refractory")]
    keep(empties[0], proves("an empty container fills from a fluid", [(name, 0) for name in empties],
                            *[[put(0, 0, 0, "fluid_juice"), scoop(f"{MOD}:{name}", 0),
                               {"expect_item": [f"{MOD}:{name[:-6]}_juice", "==1"]}] for name in empties]))

    # What stacks to 64 (or 1), by the attribute that says so.
    for index_of, title, count, names in (
            (lambda name: next(i for i, a in enumerate(ATTRIBUTES[name]) if a.startswith("L5: stack")), "containers stack to 64", 64,
             [n for n in made if not n.startswith("bucket_")]),
            (lambda name: 2, "buckets do not stack", 1, [n for n in made if n.startswith("bucket_")])):
        steps = [[{"command": "clear @s"}, {"give": f"{MOD}:{name}", "count": 64}, wait(2),
                  {"expect_slot": [0, f"{MOD}:{name}", f"=={count}"]}] for name in names]
        keep(names[0], proves(title, [(name, index_of(name)) for name in names], *steps))
    drinks = [f"{kind}_{fluid}" for kind in ("can", "wax_capsule", "refractory") for fluid in ("honey", "juice")]
    keep(drinks[0], proves("honey and juice containers are drunk", [(name, 3) for name in drinks],
                           {"command": "gamemode survival"}, {"command": "difficulty easy"},
                           {"command": "effect give @s minecraft:hunger 20 255"}, wait(100),
                           {"command": "effect clear @s"},
                           *[[{"command": "clear @s"}, {"give": f"{MOD}:{name}", "count": 2}, {"hold": f"{MOD}:{name}"},
                              {"use_item": 2.5}, {"expect_item": [f"{MOD}:{name}", "<=1"]}] for name in drinks[:2]],
                           {"command": "gamemode creative"}))

    # What a fire beside it does, and what a bucket takes of the two without a filled container.
    for fluid in FLUIDS:
        name = f"fluid_{fluid}"
        blast = fluid in ("ethanol", "biomass")
        beside = [put(0, -1, 0, "minecraft:netherrack"), put(1, -1, 0, "minecraft:netherrack"), put(0, 0, 0, name),
                  put(1, 0, 0, "minecraft:fire"), wait(100)]
        keep(name, proves(f"{fluid} blows up beside fire" if blast else f"{fluid} does not blow up beside fire", [(name, 1)],
                          *beside, {"expect_blocks": [0, 0, 0, 0, 0, 0, f"{MOD}:{name}", "==0" if blast else "==1"]}))
        if fluid == "glass":
            # On a pig: a player in it dies, and the game heals one on peaceful.
            pig = "@e[tag=burnt,limit=1]"
            keep(name, proves("molten glass burns who stands in it", [(name, 1)], put(0, 0, 0, name),
                              {"ctl": ["command", "execute positioned {x} {y} {z} run summon minecraft:pig ~0.5 ~ ~0.5 "
                                       '{NoAI:1b,Health:500f,Tags:["burnt"],attributes:[{id:"minecraft:max_health",base:500}]}'],
                               "at": [0, 0, 0], "expect": "Summoned"}, wait(20),
                              *[{"data": {"entity": pig, "path": path}, "save": path.lower()} for path in ("Fire", "Health")],
                              {"command": "kill @e[tag=burnt]"},
                              {"expect_value": "$fire > 200"}, {"expect_value": "$health < 500"}))
    for fluid, result in (("glass", f"{MOD}:bucket_glass"), ("milk", "minecraft:milk_bucket")):
        name = f"fluid_{fluid}"
        keep(name, proves(f"a bucket takes {fluid}", [(name, 2), (name, 3)], put(0, 0, 0, name),
                          scoop("minecraft:bucket", 0), {"expect_item": [result, "==1"]}))
    for fluid, (title, colour, still, kinds) in FLUIDS.items():
        contract(f"fluid_{fluid}", scenarios.get(f"fluid_{fluid}", []), shape="full", facing="none",
                 faces={"all": f"forustry/textures/blocks/liquid/{still}_still.png"}, gui=None)
    for name, reference in made.items():
        contract(name, scenarios.get(name, []), type="item", sprite=reference,
                 max_stack=1 if name.startswith("bucket_") else 64, durability=None)


def main():
    storage_and_ores()
    soils()
    liquids()


if __name__ == "__main__":
    main()
