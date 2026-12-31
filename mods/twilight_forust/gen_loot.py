from gen_lib import DATA, write

TABLES = {
    "hill_1": (2, 4, [("minecraft:iron_nugget", 20), ("minecraft:bread", 15), ("minecraft:coal", 15), ("minecraft:string", 10)]),
    "hill_2": (3, 5, [("minecraft:gold_nugget", 15), ("minecraft:iron_ingot", 15), ("minecraft:redstone", 15), ("minecraft:glowstone_dust", 10)]),
    "hill_3": (3, 6, [("minecraft:diamond", 8), ("minecraft:gold_ingot", 12), ("minecraft:emerald", 10), ("minecraft:lapis_lazuli", 15)]),
    "hedge_maze": (2, 4, [("minecraft:apple", 15), ("minecraft:bone", 10), ("minecraft:oak_sapling", 10), ("minecraft:iron_nugget", 15)]),
    "labyrinth_room": (2, 4, [("minecraft:iron_ingot", 12), ("minecraft:redstone", 15), ("minecraft:paper", 10), ("minecraft:coal", 15), ("twilight_forust:maze_wafer", 12)]),
    "labyrinth_dead_end": (1, 3, [("minecraft:gold_ingot", 10), ("minecraft:emerald", 8), ("minecraft:ender_pearl", 8), ("minecraft:quartz", 12)]),
    "labyrinth_vault": (4, 7, [("minecraft:diamond", 10), ("minecraft:golden_apple", 4), ("minecraft:enchanted_book", 8), ("minecraft:emerald", 12)]),
    "tower_room": (2, 4, [("minecraft:bone", 12), ("minecraft:arrow", 15), ("minecraft:string", 12), ("minecraft:iron_nugget", 15)]),
    "tower_library": (2, 5, [("minecraft:book", 15), ("minecraft:paper", 15), ("minecraft:enchanted_book", 6), ("minecraft:ink_sac", 10)]),
    "basement": (3, 6, [("minecraft:gold_ingot", 12), ("minecraft:redstone", 15), ("minecraft:ender_pearl", 8), ("minecraft:glowstone_dust", 12)]),
    "dark_tower_cache": (4, 7, [("minecraft:diamond", 10), ("minecraft:emerald", 12), ("minecraft:gold_block", 4), ("minecraft:enchanted_book", 8)]),
    "dark_tower_key": (1, 2, [("minecraft:iron_ingot", 10), ("minecraft:gold_nugget", 12), ("minecraft:nether_star", 2)]),
    "dark_tower_boss": (5, 8, [("minecraft:diamond", 12), ("minecraft:golden_apple", 5), ("minecraft:experience_bottle", 15), ("minecraft:emerald", 12)]),
}
EMPTY = 30


def pool(low, high, items):
    entries = [{"type": "minecraft:empty", "weight": EMPTY}]
    entries += [{"type": "minecraft:item", "name": name, "weight": weight} for name, weight in items]
    return {"rolls": {"type": "minecraft:uniform", "min": low, "max": high}, "entries": entries}


SURE = {"dark_tower_key": "twilight_forust:tower_key"}


def sure(name):
    return {"rolls": {"type": "minecraft:constant", "value": 1}, "entries": [{"type": "minecraft:item", "name": name, "weight": 1}]}


for table, (low, high, items) in TABLES.items():
    pools = [pool(low, high, items)]
    if table in SURE:
        pools.append(sure(SURE[table]))
    write(DATA / "loot_table" / "chests" / f"{table}.json", {
        "type": "minecraft:chest",
        "pools": pools,
    })


def block_table(name, entry):
    write(DATA / "loot_table" / "blocks" / f"{name}.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": {"type": "minecraft:constant", "value": 1}, "entries": [entry]}],
        "random_sequence": f"twilight_forust:blocks/{name}",
    })


block_table("roots", {"type": "minecraft:item", "name": "minecraft:stick", "modifier": [{"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 3, "max": 4}}]})
block_table("liveroot_block", {"type": "minecraft:item", "name": "twilight_forust:liveroot"})
