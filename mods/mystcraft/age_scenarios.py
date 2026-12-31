import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "mystcraft.contract"
PLOT = (1200, 64, 1200)
SURF = "-16 40 -16 15 71 15"
DEEP = "-16 -64 -16 15 -33 15"
MID = "-16 0 -16 15 31 15"
LOW = "-16 -64 -16 15 -33 15"
CAVE = "-16 8 -16 15 39 15"
BELOW10 = "-16 -20 -16 15 9 15"
LOCAL = "~-16 ~-16 ~-16 ~15 ~15 ~15"
LOCAL_UNDER = "~-16 ~-24 ~-16 ~15 ~7 ~15"
BOTTOM = "-16 -64 -16 15 -64 15"
FORCE = {"ctl": ["command", "forceload add -32 -32 31 31"]}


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
    return {"ctl": ["command", f"execute at @s {cmd}"], "expect": "Test passed"}


def present(block, box):
    return {"ctl": ["command", f"fill {box} {block} replace {block}"], "expect": "[1-9][0-9]* blocks filled"}


def absent(block, box):
    return {"ctl": ["command", f"fill {box} {block} replace {block}"], "expect": "No blocks were filled"}


def exact(n, block, box):
    return {"ctl": ["command", f"fill {box} {block} replace {block}"], "expect": f"^{n} blocks filled"}


def carved(box):
    return {"ctl": ["command", f"fill {box} minecraft:stone replace minecraft:air"], "expect": "[1-9][0-9]* blocks filled"}


def scenario(name, file_id, pages, checks, covers, partial=None, level=4):
    s = {"name": name, "level": level, "for": [file_id], "covers": covers,
         "steps": travel(pages) + checks + [home()]}
    if partial:
        s["partial"] = partial
    return s


def feature(file_id, name, pages, checks, covers, partial=None):
    return scenario(f"{file_id}: {name}", file_id, pages, [FORCE] + checks, covers, partial)


def block_tests():
    return {
        "terrain_gen_normal": scenario("terrain_gen_normal: stone fill and bedrock band of 0 to 4 random layers with a taper above", "terrain_gen_normal",
            ["terrain_gen_normal"],
            [present("minecraft:stone", LOCAL), present("minecraft:bedrock", "~-16 -63 ~-16 ~15 -60 ~15")],
            ["stone fill below the surface", "bedrock band deeper than one layer, with a taper"],
            partial="the last check fails when every column has at most one bedrock layer: the code makes a random 0 to 4 layer band plus a 3 layer taper above it"),
        "terrain_gen_flat": scenario("terrain_gen_flat: same top block over several columns and bedrock layer 0", "terrain_gen_flat",
            ["terrain_gen_flat"],
            [check("if block ~ ~-3 ~ minecraft:stone if block ~8 ~-3 ~ minecraft:stone if block ~-8 ~-3 ~8 minecraft:stone if block ~6 ~-3 ~-6 minecraft:stone"),
             exact(1024, "minecraft:bedrock", BOTTOM)],
            ["same top block over several columns", "layer 0 bedrock across the whole layer"]),
        "terrain_gen_nether": scenario("terrain_gen_nether: netherrack below, bedrock layer", "terrain_gen_nether",
            ["terrain_gen_nether"],
            [present("minecraft:bedrock", "~-16 -64 ~-16 ~15 -64 ~15"), present("minecraft:netherrack", LOCAL), present("minecraft:lava", "~-16 -40 ~-16 ~15 -34 ~15")],
            ["bedrock on", "netherrack fills the ground", "lava sea up to sea level 32"],
            partial="the netherrack check fails if nether ages fill with stone; the lava check fails if the sea is not lava up to sea level 32 (terrain.rs NETHER_FILL, NETHER_SEA)"),
        "terrain_gen_end": scenario("terrain_gen_end: end stone below and no bedrock", "terrain_gen_end",
            ["terrain_gen_end"],
            [present("minecraft:end_stone", LOCAL), absent("minecraft:bedrock", "~-16 -64 ~-16 ~15 -64 ~15")],
            ["end stone terrain", "bedrock off"],
            partial="the end-stone check fails: the code fills end ages with stone (terrain.rs DEFAULT_FILL)"),
        "terrain_gen_void": scenario("terrain_gen_void: air to the bottom beside the platform", "terrain_gen_void",
            ["terrain_gen_void"],
            [{"ctl": ["command", "fill ~40 -64 ~-16 ~71 -33 ~15 minecraft:stone replace minecraft:air"], "expect": "^32768 blocks filled"}],
            ["no terrain: every block in the layer block is air"],
            partial="the fill replaces air with stone: 32768 replaced means the whole 32x32x32 box was air"),
        "no_sea": scenario("no_sea: no water at sea level", "no_sea",
            ["no_sea", "terrain_gen_normal"],
            [absent("minecraft:water", SURF)],
            ["the age has no sea: no water in the sea band"]),
        "skylands": scenario("skylands: solid below the cut and air at or above it", "skylands",
            ["skylands"],
            [present("minecraft:stone", "-16 40 -16 15 75 15"), absent("minecraft:stone", "-16 76 -16 15 111 15")],
            ["blocks at or above the cut are air"]),
        "tendrils": scenario("tendrils: tunnels carved through stone", "tendrils",
            ["terrain_gen_normal", "tendrils"],
            [FORCE, carved(CAVE)],
            ["cave tunnels in the stone"],
            partial="a rare feature: 1 in 15 chunks starts a tunnel; the box is 2x2 chunks"),
        "caves": scenario("caves: tunnels and large caves through stone", "caves",
            ["terrain_gen_normal", "caves"],
            [FORCE, carved(CAVE)],
            ["carves tunnels and large caves through stone"]),
        "ravines": scenario("ravines: long ravines and lava below y 10", "ravines",
            ["terrain_gen_normal", "ravines"],
            [FORCE, carved("-16 40 -16 15 71 15"), present("minecraft:lava", BELOW10)],
            ["carves long ravines", "lava-filled below y 10"],
            partial="ravines are rare; the lava box needs a ravine reaching below y 10"),
        "lakes": scenario("lakes: water lakes in the age with no sea", "lakes",
            ["no_sea", "terrain_gen_normal", "lakes"],
            [FORCE, present("minecraft:water", SURF)],
            ["a populator places lakes"]),
        "lava_lakes": scenario("lava_lakes: lava lakes below sea level", "lava_lakes",
            ["no_sea", "terrain_gen_normal", "lava_lakes"],
            [FORCE, present("minecraft:lava", LOW)],
            ["a populator places lava lakes"]),
        "obelisks": feature("obelisks", "obsidian obelisks", ["terrain_gen_normal", "obelisks"],
            [present("minecraft:obsidian", LOCAL)], ["places obelisks"],
            partial="1 in 128 chunks: a 32x32 area may miss them"),
        "crystals": feature("crystals", "crystal spokes", ["terrain_gen_normal", "cry_form_cry"],
            [present("mystcraft:crystal", LOCAL)], ["grows crystal spokes from the ground"],
            partial="1 in 8 chunks"),
        "glowstone_crystals": feature("glowstone_crystals", "glowstone spokes", ["terrain_gen_normal", "cry_form_glow"],
            [present("minecraft:glowstone", LOCAL)], ["same formation built from glowstone"]),
        "star_fissure": feature("star_fissure", "fissure in the spawn chunk", ["terrain_gen_normal", "star_fissure"],
            [carved("-8 40 -8 7 60 7")], ["cuts a fissure in the spawn chunk"]),
        "huge_trees": feature("huge_trees", "huge oak trees", ["terrain_gen_normal", "huge_trees"],
            [present("minecraft:oak_log", LOCAL)], ["grows one huge tree in 1 in 8 chunks"],
            partial="a rare feature: one attempt per populated chunk, about 1 in 8 chunks"),
        "dense_ores": feature("dense_ores", "extra ore veins", ["terrain_gen_normal", "dense_ores"],
            [present("minecraft:diamond_ore", "-16 0 -16 15 20 15"), present("minecraft:iron_ore", MID)],
            ["adds extra ore veins to every chunk"],
            partial="the plain terrain has no ores, so any ore here comes from the symbol"),
        "mineshafts": feature("mineshafts", "mineshafts", ["terrain_gen_normal", "mineshafts"],
            [present("minecraft:rail", LOCAL_UNDER)], ["vanilla mineshaft generator"],
            partial="rare; 32x32x32 box may miss the shafts"),
        "strongholds": feature("strongholds", "strongholds", ["terrain_gen_normal", "strongholds"],
            [present("minecraft:stone_bricks", LOCAL_UNDER)], ["vanilla stronghold generator"],
            partial="rare; a 32x32x32 box may miss the strongholds"),
        "nether_fort": feature("nether_fort", "nether fortress", ["terrain_gen_nether", "nether_fort"],
            [present("minecraft:nether_bricks", LOCAL)], ["vanilla nether fortress generator"],
            partial="rare; a 32x32x32 box may miss the fortresses"),
        "villages_symbol": feature("villages_symbol", "village generation", ["terrain_gen_normal", "villages"],
            [present("minecraft:oak_planks", LOCAL)], ["turns on village generation for the age"],
            partial="the planks count is a weak proxy; no village generator file exists under mods/mystcraft/hooks/src/worldgen"),
        "small_library": feature("small_library", "scattered library", ["terrain_gen_normal"],
            [present("minecraft:bookshelf", LOCAL), {"ctl": ["command", "locate structure #minecraft:village"], "expect": "Could not find"}], ["generates a 10x10x10 library in every overworld age", "an age without the villages symbol has no village"],
            partial="the library is one 10x10x10 cell per 4x4 chunks: a 32x32x32 box may miss it; the village check fails if vanilla villages run in a plain age"),
        "biome_controller_single": scenario("biome_controller_single: one biome everywhere", "biome_controller_single",
            ["biome_desert", "biocon_single"],
            [check("if biome ~ ~ ~ minecraft:desert if biome ~40 ~ ~ minecraft:desert"),
             check("if biome ~200 ~ ~200 minecraft:desert")],
            ["the whole age is one biome"]),
        "biome_controller_tiled": scenario("biome_controller_tiled: two biomes in 16-block squares", "biome_controller_tiled",
            ["biome_desert", "biome_plains", "biocon_tiled"],
            [check("if biome ~ ~ ~ minecraft:desert if biome ~16 ~ ~ minecraft:plains"),
             check("if biome ~32 ~ ~ minecraft:desert")],
            ["two biomes alternate in 16-block squares"],
            partial="assumes desert at the origin square; the check fails if the phase is the other way"),
        "biome_controller_native": scenario("biome_controller_native: the world type's own layout", "biome_controller_native",
            ["biocon_native"],
            [check("if biome ~ ~ ~ #minecraft:is_overworld")],
            ["uses the world type's own biome layout"],
            partial="weak: only proves an overworld biome"),
        "biome_controller_sized": scenario("biome_controller_sized: chosen biomes in patches, min 3", "biome_controller_sized",
            ["biome_desert", "biome_plains", "biome_forest", "biocon_huge"],
            [check("if biome ~ ~ ~ minecraft:desert unless biome ~128 ~ ~ minecraft:desert")],
            ["lays out chosen biomes in patches"],
            partial="the 2-biome minimum is not tested: it would need a second age"),
        "age_chunk_generation": scenario("age_chunk_generation: terrain and populate exist in the age", "age_chunk_generation",
            ["terrain_gen_normal"],
            [present("minecraft:stone", LOCAL)],
            ["terrain is generated per chunk"],
            partial="determinism of the same chunk coordinates is not provable in one world session"),
        "age_creation_from_book": scenario("age_creation_from_book: first travel creates the age", "age_creation_from_book",
            ["terrain_gen_void"],
            [check("unless entity @s[nbt={Dimension:\"minecraft:overworld\"}] if items entity @s weapon.mainhand mystcraft:agebook[minecraft:custom_data~{mystcraft_pages:'[\"terrain_gen_void\"]'}]")],
            ["first use of a dimension id creates the age"]),
        "age_spawn_point": scenario("age_spawn_point: spawn on a platform", "age_spawn_point",
            ["biome_desert", "terrain_gen_normal"],
            [check("if block ~ ~-1 ~ minecraft:stone")],
            ["spawn platform block under the spawn point"]),
        "age_dimension_provider": scenario("age_dimension_provider: each age has its own dimension and time", "age_dimension_provider",
            ["terrain_gen_normal"],
            [{"ctl": ["command", "time query daytime"], "expect": "The time is \\d+"}],
            ["each age is its own dimension"],
            partial="weak: sunrise skip and spawn persistence are not provable in one session"),
        "age_saved_data": scenario("age_saved_data: book keeps its pages", "age_saved_data",
            ["terrain_gen_void", "caves"],
            [check("if items entity @s weapon.mainhand mystcraft:agebook[minecraft:custom_data~{mystcraft_pages:'[\"terrain_gen_void\",\"caves\"]'}]")],
            ["keeps the book's pages"],
            partial="reload of the world is not run here; this checks the page list only"),
    }


def main():
    tests = block_tests()
    for file_id, body in tests.items():
        doc = {
            "id": file_id,
            "name": file_id.replace("_", " "),
            "java": "see planning/mods/mystcraft.features.json",
            "version": "0.10.1.00",
            "scenarios": [body],
        }
        (OUT / f"{file_id}.json").write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    print(len(tests), "contract files written")


if __name__ == "__main__":
    sys.exit(main())
