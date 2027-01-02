import shutil

from gen_lib import DATA, MOD, write

CRUCIBLE = DATA / "thaumcraft" / "crucible"
SHARDS = {0: "air", 1: "fire", 2: "water", 3: "earth", 4: "order", 5: "entropy"}
SHARD_ASPECTS = {"air": "aer", "fire": "ignis", "water": "aqua", "earth": "terra", "order": "ordo",
                 "entropy": "perditio"}
GOLEM_AT = {"straw": ("minecraft:hay_block", 4), "wood": ("greatwood_log", 4), "tallow": ("tallow_block", 8),
            "clay": ("minecraft:clay", 4), "flesh": ("block_of_flesh", 8), "stone": ("minecraft:stone_bricks", 4),
            "iron": ("minecraft:iron_block", 4), "thaumium": ("thaumium_block", 8)}


def f(v):
    return v if (":" in v or v.startswith("#")) else f"{MOD}:{v}"


def A(s):
    return {k: int(n) for k, n in (p.split(":") for p in s.split())}


ROWS = []
for idx, src in SHARDS.items():
    others = " ".join(f"{SHARD_ASPECTS[s]}:2" for i, s in SHARDS.items() if i != idx)
    ROWS.append((f"balanced_shard_from_{src}", "crucible", f"{src}_shard", others, "balanced_shard", 1))
ROWS += [
    ("alumentum", "alumentum", "minecraft:coal", "potentia:3 ignis:3 perditio:3", "alumentum", 1),
    ("nitor", "nitor", "#c:dusts/glowstone", "potentia:3 ignis:3 lux:3", "nitor", 1),
    ("thaumium_ingot", "thaumium", "minecraft:iron_ingot", "praecantatio:4", "thaumium_ingot", 1),
    ("void_metal_ingot", "voidmetal", "void_seed", "metallum:8", "void_metal_ingot", 1),
    ("void_seed", "voidmetal", "minecraft:wheat_seeds", "tenebrae:8 vacuos:8 alienis:2", "void_seed", 1),
    ("magic_tallow", "tallow", "minecraft:rotten_flesh", "praecantatio:2", "magic_tallow", 1),
    ("gunpowder", "alchemicalduplication", "minecraft:gunpowder", "ignis:4 perditio:4", "minecraft:gunpowder", 2),
    ("slime_ball", "alchemicalduplication", "minecraft:slime_ball", "aqua:2 victus:2", "minecraft:slime_ball", 2),
    ("clay_ball", "alchemicalduplication", "minecraft:clay_ball", "aqua:1 terra:2", "minecraft:clay_ball", 2),
    ("glowstone_dust", "alchemicalduplication", "#c:dusts/glowstone", "lux:3 sensus:1", "minecraft:glowstone_dust", 2),
    ("ink_sac", "alchemicalduplication", "minecraft:ink_sac", "aqua:2 sensus:2", "minecraft:ink_sac", 2),
    ("cobweb", "alchemicalmanufacture", "minecraft:string", "vinculum:2 pannus:2", "minecraft:cobweb", 1),
    ("mossy_cobblestone", "alchemicalmanufacture", "minecraft:cobblestone", "herba:2 praecantatio:1",
     "minecraft:mossy_cobblestone", 1),
    ("ice", "alchemicalmanufacture", "minecraft:snow_block", "ordo:1 gelum:1", "minecraft:ice", 1),
    ("cracked_stone_bricks", "entropicprocessing", "minecraft:stone_bricks", "perditio:2",
     "minecraft:cracked_stone_bricks", 1),
    ("bone_meal", "entropicprocessing", "minecraft:bone", "perditio:1", "minecraft:bone_meal", 4),
    ("native_iron_cluster", "pureiron", "#c:ores/iron", "metallum:1 ordo:1", "native_iron_cluster", 1),
    ("native_gold_cluster", "puregold", "#c:ores/gold", "metallum:1 ordo:1", "native_gold_cluster", 1),
    ("native_copper_cluster", "purecopper", "#c:ores/copper", "metallum:1 ordo:1", "native_copper_cluster", 1),
    ("native_tin_cluster", "puretin", "#c:ores/tin", "metallum:1 ordo:1", "native_tin_cluster", 1),
    ("native_silver_cluster", "puresilver", "#c:ores/silver", "metallum:1 ordo:1", "native_silver_cluster", 1),
    ("native_lead_cluster", "purelead", "#c:ores/lead", "metallum:1 ordo:1", "native_lead_cluster", 1),
    ("iron_nugget", "transiron", "#c:nuggets/iron", "metallum:2", "minecraft:iron_nugget", 3),
    ("gold_nugget", "transgold", "minecraft:gold_nugget", "metallum:2 lucrum:1", "minecraft:gold_nugget", 3),
    ("copper_nugget", "transcopper", "#c:nuggets/copper", "metallum:2 permutatio:1", "minecraft:copper_nugget", 3),
    ("tin_nugget", "transtin", "#c:nuggets/tin", "metallum:2 vitreus:1", "tin_nugget", 3),
    ("silver_nugget", "transsilver", "#c:nuggets/silver", "metallum:2 lucrum:1", "silver_nugget", 3),
    ("lead_nugget", "translead", "#c:nuggets/lead", "metallum:2 ordo:1", "lead_nugget", 3),
    ("ethereal_bloom", "etherealbloom", "shimmerleaf", "praecantatio:16 herba:16 sano:16 vitium:8",
     "ethereal_bloom", 1),
    ("liquid_death_bucket", "liquiddeath", "minecraft:bucket", "mortuus:32 venenum:32 perditio:32",
     "liquid_death_bucket", 1),
    ("bottled_taint", "bottledtaint", "phial_of_essentia", "vitium:8 praecantatio:8", "bottled_taint", 1),
]
ROWS += [
    (f"{g}_golem", f"golem{g}", at, f"humanus:{n} motus:{n} spiritus:{n}", f"{g}_golem", 1)
    for g, (at, n) in GOLEM_AT.items()
]
ROWS += [
    ("golem_core_gather", "coregather", "golem_core_blank", "lucrum:5 terra:5", "golem_core_gather", 1),
    ("golem_core_fill", "corefill", "golem_core_blank", "fames:5 vacuos:5", "golem_core_fill", 1),
    ("golem_core_empty", "coreempty", "golem_core_blank", "lucrum:5 vacuos:5", "golem_core_empty", 1),
    ("golem_core_harvest", "coreharvest", "golem_core_blank", "messis:5 herba:5", "golem_core_harvest", 1),
    ("golem_core_guard", "coreguard", "golem_core_blank", "telum:5 vinculum:5", "golem_core_guard", 1),
    ("golem_core_butcher", "corebutcher", "golem_core_guard", "corpus:5 bestia:5", "golem_core_butcher", 1),
    ("golem_core_decanting", "coreliquid", "golem_core_blank", "aqua:5 vacuos:5", "golem_core_decanting", 1),
    ("purifying_bath_salts", "bathsalts", "salis_mundus", "cognitio:6 auram:6 ordo:6 sano:6",
     "purifying_bath_salts", 1),
    ("sanitizing_soap", "sanesoap", "tallow_block", "cognitio:16 alienis:16 ordo:16 sano:16", "sanitizing_soap", 1),
]


def main():
    if CRUCIBLE.exists():
        shutil.rmtree(CRUCIBLE)
    for name, research, catalyst, aspects, result, count in ROWS:
        write(CRUCIBLE / f"{name}.json", {"research": research, "catalyst": f(catalyst), "aspects": A(aspects),
                                          "result": {"id": f(result), "count": count}})
    print("crucible written:", len(ROWS))


if __name__ == "__main__":
    main()
