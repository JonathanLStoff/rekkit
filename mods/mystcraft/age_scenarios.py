import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "mystcraft.contract"
PLOT = (1200, 64, 1200)
SURF = "-16 40 -16 15 71 15"
LOCAL = "~-16 ~-16 ~-16 ~15 ~15 ~15"
LOCAL_UNDER = "~-16 ~-24 ~-16 ~15 ~7 ~15"
BED_LOW = "-16 0 -16 15 4 15"
BOTTOM = "-16 0 -16 15 0 15"
LOW_BOX = "-16 0 -16 15 31 15"
BELOW10 = "-16 0 -16 15 9 15"
OBJ = "mystfill"
XS = [-80, -48, -16, 16, 48]
YS_FULL = [(0, 31), (32, 63), (64, 95), (96, 127)]
YS_SEA = [(0, 31), (32, 63)]
YS_LOW = [(0, 31)]
YS_CAVE = [(8, 39)]
PREP_SMALL = [
    {"ctl": ["command", "forceload add -32 -32 31 31"]},
    {"wait": 100},
    {"ctl": ["command", "execute if loaded -32 0 -32"], "expect": "Test passed"},
    {"ctl": ["command", "execute if loaded 31 0 31"], "expect": "Test passed"},
]
PREP_REGION = [
    {"ctl": ["command", "forceload add -80 -80 79 79"]},
    {"wait": 200},
    {"ctl": ["command", "execute if loaded -80 0 -80"], "expect": "Test passed"},
    {"ctl": ["command", "execute if loaded 79 0 79"], "expect": "Test passed"},
]


def home():
    return {"ctl": ["command", f"execute in minecraft:overworld run tp @s {PLOT[0]} {PLOT[1]} {PLOT[2]}"]}


def travel(pages):
    pages_text = json.dumps(pages, separators=(",", ":"))
    return [
        {"command": "clear @s"},
        {"command": f"give @s mystcraft:agebook[minecraft:custom_data={{mystcraft_pages:'{pages_text}'}}]"},
        {"wait": 5},
        {"command": "tick rate 20"},
        {"hold": "mystcraft:agebook"},
        {"wait": 40},
        {"use_item": 1},
        {"wait": 10},
        {"click_at": [196, 88], "size": [256, 180]},
        {"wait": 60},
        {"wait": 100},
        {"ctl": ["command", "execute unless entity @s[nbt={Dimension:\"minecraft:overworld\"}] unless entity @s[nbt={Dimension:\"minecraft:the_nether\"}] unless entity @s[nbt={Dimension:\"minecraft:the_end\"}]"], "expect": "Test passed"},
    ]


def check(cmd):
    return {"ctl": ["command", f"execute {cmd}"], "expect": "Test passed"}


def present(block, box):
    return {"ctl": ["command", f"fill {box} minecraft:gold_block replace {block}"], "expect": "filled [1-9][0-9]* block"}


def absent(block, box):
    return {"ctl": ["command", f"fill {box} minecraft:gold_block replace {block}"], "expect": "No blocks were filled"}


def exact(n, block, box):
    return {"ctl": ["command", f"fill {box} minecraft:gold_block replace {block}"], "expect": f"filled {n} block"}


def carved(box):
    return {"ctl": ["command", f"fill {box} minecraft:stone replace minecraft:air"], "expect": "filled [1-9][0-9]* block"}


def far_points(cond):
    steps = [
        {"command": "scoreboard objectives add biome_native dummy"},
        {"command": "scoreboard players set #far biome_native 0"},
    ]
    for x, z in [(2000, 2000), (-2000, -2000), (2000, -2000), (-2000, 2000)]:
        steps.append({"command": f"tp @s {x} 80 {z}"})
        steps.append({"wait": 60})
        steps.append({"ctl": ["command", "execute at @s unless biome ~ ~ ~ minecraft:desert run scoreboard players add #far biome_native 1"]})
    steps.append({"ctl": ["command", f"execute if score #far biome_native matches {cond}"], "expect": "Test passed"})
    return steps


def locate(structure, expect):
    return {"ctl": ["command", f"locate structure {structure}"], "expect": expect}


def grid(ys):
    return [f"{x} {y0} {z} {x + 31} {y1} {z + 31}" for x in XS for z in XS for y0, y1 in ys]


def grid_steps(ys, fill_args):
    steps = [
        {"ctl": ["command", f"scoreboard objectives add {OBJ} dummy"]},
        {"ctl": ["command", f"scoreboard players set #hit {OBJ} 0"]},
    ]
    for box in grid(ys):
        steps.append({"ctl": ["command", f"execute store result score #t {OBJ} run fill {box} {fill_args}"]})
        steps.append({"ctl": ["command", f"scoreboard players operation #hit {OBJ} += #t {OBJ}"]})
    steps.append({"ctl": ["command", f"execute if score #hit {OBJ} matches 1.."], "expect": "Test passed"})
    return steps


def grid_present(block, ys):
    return grid_steps(ys, f"minecraft:gold_block replace {block}")


def grid_carved(ys):
    return grid_steps(ys, "minecraft:stone replace minecraft:air")


def region_steps(square, ys, fill_args, cx, cz, span=240):
    sx, sz = square
    end = f"{sx + span - 1} {sz + span - 1}"
    steps = [
        {"ctl": ["command", f"forceload add {sx} {sz} {end}"]},
        {"wait": 200},
    ]
    for x in range(sx, sx + span, cx):
        for z in range(sz, sz + span, cz):
            box = f"{x} {ys[0]} {z} {x + cx - 1} {ys[1]} {z + cz - 1}"
            steps.append({"ctl": ["command", f"execute store result score #t {OBJ} run fill {box} {fill_args}"]})
            steps.append({"ctl": ["command", f"scoreboard players operation #hit {OBJ} += #t {OBJ}"]})
    steps.append({"ctl": ["command", f"forceload remove {sx} {sz} {end}"]})
    return steps


def counted(parts, fill_args, cond):
    steps = [
        {"ctl": ["command", f"scoreboard objectives add {OBJ} dummy"]},
        {"ctl": ["command", f"scoreboard players set #hit {OBJ} 0"]},
    ]
    for square, ys, cx, cz in parts:
        steps += region_steps(square, ys, fill_args, cx, cz)
    steps.append({"ctl": ["command", f"execute if score #hit {OBJ} matches {cond}"], "expect": "Test passed"})
    return steps


OBSIDIAN_FILL = "minecraft:gold_block replace minecraft:obsidian"
OBELISK_SQUARES = [(-128, -128), (112, -128), (-128, 112), (112, 112)]


def library_extra():
    placed = {"ctl": ["command", "place structure mystcraft:small_library ~ ~ ~"], "expect": "[Pp]laced"}
    return [
        scenario("small_library: placed by command builds bookshelves and a chest", "small_library",
            ["terrain_gen_normal"],
            PREP_REGION + [placed, {"wait": 40},
                present("minecraft:bookshelf", "~-5 ~ ~-5 ~6 ~9 ~6"), present("minecraft:chest", "~-5 ~ ~-5 ~6 ~9 ~6")],
            ["builds the library structure: bookshelves and a chest"],
            partial="loot inside the chest is not checked: only that the chest block is there"),
        scenario("small_library: the library symbol makes the library generate by itself", "small_library",
            ["terrain_gen_normal", "small_library"],
            [{"wait": 160}, locate("mystcraft:small_library", "The nearest")],
            ["the library generates in an age with the library symbol"],
            partial="located with the vanilla locate command, which searches structure starts beyond the loaded chunks"),
        scenario("small_library: an age without the library symbol has no library", "small_library",
            ["terrain_gen_normal"],
            [{"wait": 160}, locate("mystcraft:small_library", "Could not find")],
            ["the library does not generate without its symbol"],
            partial="control for small_library: vanilla locate searches structure starts beyond the loaded chunks"),
    ]


def scenario(name, file_id, pages, checks, covers, partial=None, level=4):
    s = {"name": name, "level": level, "for": [file_id], "covers": covers,
         "steps": travel(pages) + checks + [home()]}
    if partial:
        s["partial"] = partial
    return s


def feature(file_id, name, pages, checks, covers, partial=None):
    return scenario(f"{file_id}: {name}", file_id, pages, PREP_REGION + checks, covers, partial)


def block_tests():
    return {
        "terrain_gen_normal": [scenario("terrain_gen_normal: stone fill and bedrock band of 0 to 4 random layers with a taper above", "terrain_gen_normal",
            ["terrain_gen_normal"],
            PREP_SMALL + [present("minecraft:stone", LOCAL), present("minecraft:bedrock", BED_LOW)],
            ["stone fill below the surface", "bedrock band from y 0 up to 4 layers, with a taper"],
            partial="the bedrock check fails only if no column in y 0 to 4 has bedrock: the code makes a random 0 to 4 layer band at the age's bottom y 0 plus a 3 layer taper above it"),
            scenario("terrain_gen_normal: solid ground at y 1 to 40 and nothing built above y 127", "terrain_gen_normal",
            ["terrain_gen_normal"],
            PREP_SMALL + [
                {"ctl": ["command", "fill ~-8 1 ~-8 ~7 40 ~7 minecraft:air replace #minecraft:base_stone_overworld"], "expect": "filled [1-9][0-9]* block"},
                {"ctl": ["command", "fill ~-8 128 ~-8 ~7 255 ~7 minecraft:stone replace minecraft:stone"], "expect": "No blocks were filled"},
            ],
            ["solid ground at y 1 to 40", "nothing above y 127"])],
        "terrain_gen_flat": scenario("terrain_gen_flat: same top block over several columns and bedrock layer 0", "terrain_gen_flat",
            ["terrain_gen_flat"],
            PREP_SMALL + [check("if block ~ ~-3 ~ minecraft:stone"), check("if block ~8 ~-3 ~ minecraft:stone"),
             check("if block ~-8 ~-3 ~8 minecraft:stone"), check("if block ~6 ~-3 ~-6 minecraft:stone"),
             exact(1024, "minecraft:bedrock", BOTTOM)],
            ["same top block over several columns", "layer 0 bedrock across the whole layer"]),
        "terrain_gen_nether": scenario("terrain_gen_nether: netherrack below, bedrock layer", "terrain_gen_nether",
            ["terrain_gen_nether", "block_lava"],
            PREP_SMALL + [present("minecraft:bedrock", BED_LOW), present("minecraft:netherrack", "-16 5 -16 15 10 15"), present("minecraft:lava", LOW_BOX)],
            ["bedrock on the bottom layers", "netherrack fills the ground", "lava sea up to sea level 32 when the lava block symbol is in the age"],
            partial="the lava check needs the block_lava symbol: without it the nether sea is air"),
        "terrain_gen_end": scenario("terrain_gen_end: end stone below and no bedrock", "terrain_gen_end",
            ["terrain_gen_end"],
            PREP_SMALL + [present("minecraft:end_stone", "-16 5 -16 15 40 15"), absent("minecraft:bedrock", BED_LOW)],
            ["end stone terrain", "bedrock off"],
            partial="the end-stone check fails: the code fills end ages with stone (terrain.rs DEFAULT_FILL)"),
        "terrain_gen_void": scenario("terrain_gen_void: air to the bottom beside the platform", "terrain_gen_void",
            ["terrain_gen_void"],
            PREP_SMALL + [{"ctl": ["command", "fill -16 0 -16 15 31 15 minecraft:stone replace minecraft:air"], "expect": "filled 32768 block"}],
            ["no terrain: every block in the box is air"],
            partial="the fill replaces air with stone: 32768 replaced means the whole 32x32x32 box was air"),
        "no_sea": scenario("no_sea: no water at sea level", "no_sea",
            ["no_sea", "terrain_gen_normal"],
            PREP_SMALL + [absent("minecraft:water", LOW_BOX), absent("minecraft:water", "-16 32 -16 15 63 15"), absent("minecraft:water", SURF)],
            ["the age has no sea: no water at or below sea level 63"]),
        "skylands": scenario("skylands: solid below the cut and air at or above it", "skylands",
            ["skylands"],
            PREP_SMALL + [present("minecraft:stone", SURF), present("minecraft:stone", "-16 72 -16 15 75 15"), absent("minecraft:stone", "-16 76 -16 15 107 15"), absent("minecraft:stone", "-16 108 -16 15 111 15")],
            ["blocks at or above the cut are air"]),
        "tendrils": scenario("tendrils: tunnels carved through stone", "tendrils", ["terrain_gen_normal", "tendrils"],
            counted([((-128, -128), YS_CAVE[0], 30, 30)], "minecraft:stone replace minecraft:air", "1.."),
            ["cave tunnels in the stone"],
            partial="a rare feature: 1 in 15 chunks starts a tunnel; the 15x15 chunk forceload misses it with chance under 1 in a million"),
        "caves": feature("caves", "tunnels and large caves through stone", ["terrain_gen_normal", "caves"],
            grid_carved(YS_CAVE), ["carves tunnels and large caves through stone"]),
        "ravines": feature("ravines", "long ravines and lava below y 10", ["terrain_gen_normal", "ravines"],
            [carved("-16 40 -16 15 71 15"), carved("-16 36 -16 15 39 15")],
            ["carves long ravines", "ravine floor sits 24 below the highest column cap; ravine air below y 10 is lava"],
            partial="ravines are rare; the floor is the highest column cap (column top - 4) minus 24, and ravine cells below y 10 are lava; the carved boxes are not re-measured in game"),
        "lakes": feature("lakes", "water lakes in the age with no sea", ["no_sea", "terrain_gen_normal", "lakes"],
            grid_present("minecraft:water", YS_SEA), ["a populator places lakes"]),
        "lava_lakes": feature("lava_lakes", "lava lakes below sea level", ["no_sea", "terrain_gen_normal", "lava_lakes"],
            grid_present("minecraft:lava", YS_SEA), ["a populator places lava lakes"]),
        "crystals": feature("crystals", "crystal spokes", ["terrain_gen_normal", "cry_form_cry"],
            grid_present("mystcraft:crystal", YS_FULL), ["grows crystal spokes from the ground"],
            partial="1 in 8 chunks"),
        "glowstone_crystals": feature("glowstone_crystals", "glowstone spokes", ["terrain_gen_normal", "cry_form_glow"],
            grid_present("minecraft:glowstone", YS_FULL), ["same formation built from glowstone"]),
        "star_fissure": feature("star_fissure", "fissure in the spawn chunk", ["terrain_gen_normal", "star_fissure"],
            [carved("-8 40 -8 7 60 7"), present("mystcraft:starfissure", "-8 36 -8 23 67 23"), present("mystcraft:starfissure", "-8 68 -8 23 96 23")], ["cuts a fissure in the spawn chunk"]),
        "huge_trees": feature("huge_trees", "huge oak trees", ["terrain_gen_normal", "huge_trees"],
            grid_present("minecraft:oak_log", YS_FULL), ["grows one huge tree in 1 in 8 chunks"],
            partial="a rare feature: one attempt per populated chunk, about 1 in 8 chunks"),
        "dense_ores": feature("dense_ores", "extra ore veins", ["terrain_gen_normal", "dense_ores"],
            grid_present("minecraft:diamond_ore", YS_LOW) + grid_present("minecraft:iron_ore", YS_LOW),
            ["adds extra ore veins to every chunk"],
            partial="the plain terrain has no ores, so any ore here comes from the symbol"),
        "mineshafts": scenario("mineshafts: mineshafts", "mineshafts",
            ["terrain_gen_normal", "mineshafts"],
            PREP_REGION + [present("minecraft:rail", LOCAL_UNDER), locate("minecraft:mineshaft", "The nearest minecraft:mineshaft is at")],
            ["vanilla mineshaft generator"],
            partial="located with the vanilla locate command, which searches structure starts beyond the loaded chunks"),
        "strongholds": scenario("strongholds: strongholds", "strongholds",
            ["terrain_gen_normal", "strongholds"],
            PREP_REGION + [present("minecraft:stone_bricks", LOCAL_UNDER), locate("minecraft:stronghold", "The nearest minecraft:stronghold is at")],
            ["vanilla stronghold generator"],
            partial="located with the vanilla locate command, which searches structure starts beyond the loaded chunks"),
        "nether_fort": scenario("nether_fort: nether fortress", "nether_fort",
            ["terrain_gen_nether", "nether_fort"],
            PREP_REGION + [present("minecraft:nether_bricks", LOCAL), locate("minecraft:fortress", "The nearest minecraft:fortress is at")],
            ["vanilla nether fortress generator"],
            partial="located with the vanilla locate command, which searches structure starts beyond the loaded chunks"),
        "villages_symbol": [scenario("villages_symbol: village generation", "villages_symbol",
            ["terrain_gen_normal", "villages"],
            PREP_SMALL + [present("minecraft:oak_planks", LOCAL)],
            ["turns on village generation for the age"],
            partial="the planks count is a weak proxy; no village generator file exists under mods/mystcraft/hooks/src/worldgen"),
            scenario("villages_symbol: an age with only this symbol has no mineshafts", "villages_symbol",
            ["terrain_gen_normal", "villages"],
            [{"wait": 160}, locate("minecraft:village_plains", "The nearest"), locate("minecraft:mineshaft", "Could not find")],
            ["villages are placed in an age that has the village symbol", "mineshafts are not placed in an age that lacks the mineshaft symbol"])],
        "obelisks": [scenario("obelisks: obsidian obelisks in a flat age with the obelisks symbol", "obelisks",
            ["terrain_gen_flat", "obelisks"],
            counted([(sq, (64, 76), 240, 10) for sq in OBELISK_SQUARES], OBSIDIAN_FILL, "64.."),
            ["places obelisks: at least one 64-block obelisk in 900 chunks"],
            partial="1 in 128 chunks, 900 loaded chunks in four 15x15 forceloads; obelisk base at the ground level 64, column to y 76"),
            scenario("obelisks: a flat age without the obelisks symbol has no obsidian", "obelisks",
            ["terrain_gen_flat"],
            counted([(sq, (64, 76), 240, 10) for sq in OBELISK_SQUARES], OBSIDIAN_FILL, "0"),
            ["places obelisks only when the symbol is in the age"],
            partial="control for obelisks: the same loaded area with the symbol absent")],
        "small_library": [feature("small_library", "scattered library", ["terrain_gen_normal"],
            grid_present("minecraft:bookshelf", YS_FULL) + [locate("#minecraft:village", "Could not find")],
            ["generates a 10x10x10 library in every overworld age", "an age without the villages symbol has no village"],
            partial="the library is one 10x10x10 cell per 4x4 chunks; the village check fails if vanilla villages run in a plain age")] + library_extra(),
        "biome_controller_single": scenario("biome_controller_single: one biome everywhere", "biome_controller_single",
            ["biome_desert", "biocon_single"],
            [check("if biome ~ ~ ~ minecraft:desert if biome ~40 ~ ~ minecraft:desert"),
             check("if biome ~200 ~ ~200 minecraft:desert")],
            ["the whole age is one biome"]),
        "biome_controller_tiled": scenario("biome_controller_tiled: two biomes in 16-block squares", "biome_controller_tiled",
            ["biome_desert", "biome_plains", "biocon_tiled"],
            [check("positioned 8 64 8 if biome ~ ~ ~ minecraft:desert"),
             check("positioned 24 64 8 if biome ~ ~ ~ minecraft:plains"),
             check("positioned 40 64 8 if biome ~ ~ ~ minecraft:desert"),
             check("positioned 8 64 24 if biome ~ ~ ~ minecraft:plains")],
            ["two biomes alternate in 16-block squares"],
            partial="tests the centres of the 16-block squares at absolute places; the check fails if the phase is the other way"),
        "biome_controller_native": [scenario("biome_controller_native: the world type's own layout", "biome_controller_native",
            ["biocon_native"],
            [check("if biome ~ ~ ~ #minecraft:is_overworld")],
            ["uses the world type's own biome layout"],
            partial="weak: only proves an overworld biome"),
            scenario("biome_controller_native: the world type's own layout gives a biome that is not desert", "biome_controller_native",
            ["terrain_gen_normal", "biocon_native"], far_points("1.."),
            ["uses the world type's own biome layout"],
            partial="Changed, not seen in game. The control scenario below is the same measurement in a single-desert age; a native layout that reads desert at all four far points fails here too, which the vanilla layout makes unlikely."),
            scenario("biome_controller_native control: a single desert age has no non-desert biome at the far points", "biome_controller_native",
            ["terrain_gen_normal", "biome_desert", "biocon_single"], far_points("0"),
            ["uses the world type's own biome layout"],
            partial="Changed, not seen in game. Control for biome_controller_native."),
            scenario("biome_controller_native: a chosen desert biome symbol is ignored, the world type's layout still gives non-desert far points", "biome_controller_native",
            ["terrain_gen_normal", "biome_desert", "biocon_native"], far_points("2.."),
            ["uses the world type's own biome layout"],
            partial="Changed, not seen in game. The desert symbol is in the outline but the native controller takes no biome symbols, so a controller that used the chosen list would read desert at the far points and fail. Threshold 2 of 4 far points, not 4 of 4, to leave room for the native layout's own desert patches.", level=5)],
        "biome_controller_sized": scenario("biome_controller_sized: chosen biomes in patches, min 3", "biome_controller_sized",
            ["biome_desert", "biome_plains", "biome_forest", "biocon_huge"],
            [{"command": "scoreboard objectives add mystd dummy"}] + [{"command": f"execute positioned {128 + 256 * i} 64 {128 + 256 * j} if biome ~ ~ ~ minecraft:{b} run scoreboard players add {b} mystd 1"} for b in ("desert", "plains") for i in range(5) for j in range(5)] + [{"command": f"execute positioned 128 64 128 if biome ~ ~ ~ minecraft:{b} if biome ~-100 ~ ~-100 minecraft:{b} if biome ~100 ~ ~-100 minecraft:{b} if biome ~-100 ~ ~100 minecraft:{b} if biome ~100 ~ ~100 minecraft:{b} run scoreboard players add uni mystd 1"} for b in ("desert", "plains", "forest")] + [check("if score desert mystd matches 1.. if score plains mystd matches 1.. if score uni mystd matches 1..")],
            ["lays out chosen biomes in patches"],
            partial="the 2-biome minimum is not tested: it would need a second age"),
    }


TOUCHED = [
    "terrain_gen_normal", "terrain_gen_flat", "terrain_gen_nether", "terrain_gen_end", "terrain_gen_void",
    "no_sea", "skylands", "tendrils", "caves", "ravines", "lakes", "lava_lakes", "crystals",
    "glowstone_crystals", "star_fissure", "huge_trees", "dense_ores", "mineshafts", "strongholds",
    "nether_fort", "villages_symbol", "small_library", "biome_controller_single", "biome_controller_tiled",
    "biome_controller_native", "biome_controller_sized",
]


OUT_B = ROOT / "planning" / "mods" / "mystcraft.contract_b"
MINE = ["obelisks", "ravines", "star_fissure", "tendrils", "small_library"]


def main():
    tests = block_tests()
    for folder in (OUT, OUT_B):
        for file_id in MINE:
            body = tests[file_id]
            doc = {
                "id": file_id,
                "name": file_id.replace("_", " "),
                "java": "see planning/mods/mystcraft.features.json",
                "version": "0.10.1.00",
                "scenarios": body if isinstance(body, list) else [body],
            }
            (folder / f"{file_id}.json").write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    print(len(MINE) * 2, "contract files written")


if __name__ == "__main__":
    sys.exit(main())
