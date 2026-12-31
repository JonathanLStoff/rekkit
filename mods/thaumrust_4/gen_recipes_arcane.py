import shutil
from pathlib import Path

from gen_lib import DATA, MOD, CONTENT, write

ARCANE = DATA / "thaumcraft" / "arcane"
OLD_ARCANE = DATA / "recipe" / "arcane"
PENDING = CONTENT.parent / "pending_recipes" / "recipe" / "arcane"
WOOLS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
         "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]
ELEMENTS = [("air", "aer"), ("fire", "ignis"), ("water", "aqua"), ("earth", "terra"),
            ("order", "ordo"), ("entropy", "perditio")]


def f(v):
    return v if (":" in v or v.startswith("#")) else f"{MOD}:{v}"


def vis(**kw):
    return {k: v for k, v in kw.items() if v}


def shaped(res, n, research, v, pattern, key):
    return {"type": f"{MOD}:arcane_shaped", "research": research, "vis": v, "pattern": pattern,
            "key": {k: f(x) for k, x in key.items()}, "result": {"id": f(res), "count": n}}


def shapeless(res, n, research, v, ingredients):
    return {"type": f"{MOD}:arcane_shapeless", "research": research, "vis": v,
            "ingredients": [f(x) for x in ingredients], "result": {"id": f(res), "count": n}}


RECIPES = []
for c in WOOLS:
    RECIPES.append(shaped(f"{c}_thaumic_banner", 1, "banners", vis(aqua=5, terra=5),
                          ["WS", "WS", "WB"],
                          {"W": f"minecraft:{c}_wool", "S": "minecraft:stick", "B": "#minecraft:wooden_slabs"}))
RECIPES += [
    shaped("primal_charm", 1, "basicartiface", vis(aer=25, ignis=25, aqua=25, terra=25, ordo=25, perditio=25),
           ["123", "ISI", "456"],
           {"1": "air_shard", "2": "fire_shard", "3": "water_shard", "4": "earth_shard", "5": "order_shard",
            "6": "entropy_shard", "I": "minecraft:iron_ingot", "S": "balanced_shard"}),
    shaped("arcane_door", 1, "wardedarcana", vis(aqua=20, ordo=10, terra=10, ignis=5), ["TDT", "DBD", "TDT"],
           {"T": "thaumium_ingot", "B": "zombie_brain", "D": "greatwood_planks"}),
    shaped("warded_glass", 8, "wardedarcana", vis(aqua=5, ordo=10, terra=5, ignis=5), ["GGG", "WBW", "GGG"],
           {"G": "minecraft:glass", "B": "zombie_brain", "W": "greatwood_planks"}),
    shaped("iron_arcane_key", 2, "wardedarcana", vis(aqua=5, ordo=5), ["NNI", "N  "],
           {"N": "#c:nuggets/iron", "I": "minecraft:iron_ingot"}),
    shaped("gold_arcane_key", 2, "wardedarcana", vis(aqua=5, ordo=5), ["NNI", "N  "],
           {"N": "#c:nuggets/gold", "I": "minecraft:gold_ingot"}),
    shapeless("mirrored_glass", 1, "basicartiface", vis(ignis=10, terra=10),
              ["quicksilver", "minecraft:glass_pane"]),
    shaped("bone_bow", 1, "bonebow", vis(aer=16, perditio=32), ["SB ", "SEB", "SB "],
           {"S": "minecraft:string", "B": "minecraft:bone", "E": "entropy_shard"}),
    shaped("warded_jar", 1, "distilessentia", vis(aqua=1), ["GWG", "G G", "GGG"],
           {"G": "minecraft:glass_pane", "W": "#minecraft:wooden_slabs"}),
    shaped("void_jar", 1, "jarvoid", vis(aqua=5, perditio=15), ["O", "J", "P"],
           {"O": "minecraft:obsidian", "J": "warded_jar", "P": "minecraft:blaze_powder"}),
    shaped("arcane_pedestal", 2, "infusion", vis(aer=5), ["SSS", " S ", "SSS"], {"S": "arcane_stone_block"}),
    shaped("focus_fire", 1, "focusfire", vis(ignis=20, perditio=10), ["CQC", "Q#Q", "CQC"],
           {"C": "fire_shard", "Q": "minecraft:quartz", "#": "minecraft:fire_charge"}),
    shaped("focus_frost", 1, "focusfrost", vis(aqua=10, ordo=10, perditio=10), ["CQC", "Q#Q", "CQC"],
           {"C": "water_shard", "Q": "minecraft:quartz", "#": "minecraft:diamond"}),
    shaped("focus_shock", 1, "focusshock", vis(aer=10, ordo=10, perditio=10), ["CQC", "Q#Q", "CQC"],
           {"C": "air_shard", "Q": "minecraft:quartz", "#": "minecraft:potato"}),
    shaped("focus_trade", 1, "focustrade", vis(ordo=15, perditio=15, terra=10), ["CQE", "Q#Q", "CQE"],
           {"C": "balanced_shard", "E": "balanced_shard", "Q": "minecraft:quartz", "#": "quicksilver"}),
    shaped("focus_excavation", 1, "focusexcavation", vis(terra=20, perditio=5, ordo=5), ["CQC", "Q#Q", "CQC"],
           {"C": "earth_shard", "Q": "minecraft:quartz", "#": "#c:gems/emerald"}),
    shaped("focus_primal", 1, "focusprimal",
           vis(terra=25, perditio=25, ordo=25, aer=25, ignis=25, aqua=25), ["CQC", "Q#Q", "CQC"],
           {"C": "minecraft:diamond", "Q": "minecraft:quartz", "#": "primal_charm"}),
    shaped("focus_pouch", 1, "focuspouch", vis(terra=10, ordo=10, perditio=10), ["LGL", "LBL", "LLL"],
           {"L": "minecraft:leather", "G": "minecraft:gold_ingot", "B": "mundane_belt"}),
    shaped("deconstruction_table", 1, "deconstructor", vis(perditio=20), [" S ", "ATP"],
           {"S": "thaumometer", "T": "table", "P": "minecraft:golden_pickaxe", "A": "minecraft:golden_axe"}),
    shaped("arcane_bore_base", 1, "arcanebore", vis(aer=10, ordo=10), ["WIW", "IDI", "WIW"],
           {"W": "greatwood_planks", "I": "minecraft:iron_ingot", "D": "minecraft:dispenser"}),
    shaped("enchanted_fabric", 1, "enchfabric", vis(aer=1, terra=1, ignis=1, aqua=1, ordo=1, perditio=1),
           [" S ", "SCS", " S "], {"S": "minecraft:string", "C": "#minecraft:wool"}),
    shaped("robe_chestplate", 1, "enchfabric", vis(aer=5), ["I I", "III", "III"], {"I": "enchanted_fabric"}),
    shaped("robe_leggings", 1, "enchfabric", vis(aqua=5), ["III", "I I", "I I"], {"I": "enchanted_fabric"}),
    shaped("robe_boots", 1, "enchfabric", vis(terra=3), ["I I", "I I"], {"I": "enchanted_fabric"}),
    shaped("goggles_of_revealing", 1, "goggles", vis(aer=5, ignis=5, aqua=5, terra=5, perditio=3, ordo=3),
           ["LGL", "L L", "TGT"],
           {"L": "minecraft:leather", "G": "minecraft:gold_ingot", "T": "thaumometer"}),
    shaped("hungry_chest", 1, "hungrychest", vis(aer=5, ordo=3, perditio=3), ["WTW", "W W", "WWW"],
           {"W": "#minecraft:planks", "T": "#minecraft:trapdoors"}),
    shaped("golemancers_bell", 1, "golembell", vis(ordo=5), [" QQ", " QQ", "S  "],
           {"Q": "minecraft:quartz", "S": "minecraft:stick"}),
    shaped("golem_core_blank", 1, "coregather", vis(ordo=5, ignis=5), [" C ", "CNC", " C "],
           {"C": "minecraft:brick", "N": "nitor"}),
]
for el, asp in ELEMENTS:
    RECIPES.append(shaped(f"golem_upgrade_{el}", 1, f"upgrade{el}", vis(**{asp: 10}), ["NNN", "NCN", "NNN"],
                          {"N": "#c:nuggets/gold", "C": f"{el}_shard"}))
RECIPES += [
    shaped("golem_top_hat", 1, "tinyhat", vis(ordo=8, ignis=8), [" C ", " G ", "CCC"],
           {"C": "minecraft:black_wool", "G": "minecraft:gold_ingot"}),
    shaped("golem_fez", 1, "tinyfez", vis(aqua=4, terra=4), ["CCS", "CCS", "  S"],
           {"C": "minecraft:red_wool", "S": "minecraft:string"}),
    shaped("golem_bowtie", 1, "tinybowtie", vis(aer=4, ordo=4), ["CSC", "C C"],
           {"C": "minecraft:black_wool", "S": "minecraft:string"}),
    shaped("golem_spectacles", 1, "tinyglasses", vis(aer=4, aqua=4), ["GIG"],
           {"G": "minecraft:glass", "I": "minecraft:iron_ingot"}),
    shaped("golem_dart_launcher", 1, "tinydart", vis(aer=4, ignis=4), ["AIA", "ADA", "AIA"],
           {"A": "minecraft:arrow", "I": "minecraft:iron_ingot", "D": "minecraft:dispenser"}),
    shaped("golem_visor", 1, "tinyvisor", vis(terra=4, aqua=4), ["IHI"],
           {"I": "minecraft:iron_ingot", "H": "minecraft:iron_helmet"}),
    shaped("golem_iron_plating", 1, "tinyarmor", vis(terra=8), ["I I", "IAI"],
           {"I": "minecraft:iron_ingot", "A": "minecraft:iron_chestplate"}),
    shaped("golem_mace_arm", 1, "tinyhammer", vis(terra=4, ignis=4), ["III", "III", " I "],
           {"I": "minecraft:iron_ingot"}),
    shaped("vis_filter", 2, "distilessentia", vis(ordo=5, aqua=5), ["GWG"],
           {"G": "minecraft:gold_ingot", "W": "silverwood_planks"}),
    shaped("alchemical_furnace", 1, "distilessentia", vis(ignis=5, aqua=5), ["SCS", "SFS", "SSS"],
           {"S": "arcane_stone_block", "C": "crucible", "F": "minecraft:furnace"}),
    shaped("arcane_alembic", 1, "distilessentia", vis(aer=5, aqua=5), ["FIG", "IBI", "I I"],
           {"F": "vis_filter", "I": "minecraft:iron_ingot", "G": "minecraft:gold_ingot", "B": "minecraft:bucket"}),
    shaped("arcane_bellows", 1, "bellows", vis(aer=10, ordo=5), ["WW ", "LCI", "WW "],
           {"W": "#minecraft:planks", "L": "minecraft:leather", "C": "air_shard", "I": "minecraft:iron_ingot"}),
    shaped("essentia_tube", 8, "tubes", vis(aqua=5, ordo=5), [" Q ", "IGI", " B "],
           {"Q": "quicksilver_drop", "I": "minecraft:iron_ingot", "G": "minecraft:glass",
            "B": "minecraft:gold_nugget"}),
    shaped("essentia_resonator", 1, "tubes", vis(aqua=5, aer=5), ["I I", "INI", " S "],
           {"I": "minecraft:iron_ingot", "N": "minecraft:quartz", "S": "minecraft:stick"}),
    shapeless("essentia_valve", 1, "tubes", vis(aqua=5, ordo=5), ["essentia_tube", "minecraft:lever"]),
    shapeless("filtered_essentia_tube", 1, "tubefilter", vis(aqua=5, ordo=16), ["essentia_tube", "vis_filter"]),
    shapeless("restricted_essentia_tube", 1, "tubefilter", vis(aqua=5, terra=16),
              ["essentia_tube", "minecraft:stone"]),
    shapeless("directional_essentia_tube", 1, "tubefilter", vis(aqua=5, ordo=8, perditio=8),
              ["essentia_tube", "#c:dyes/blue"]),
    shaped("essentia_buffer", 1, "centrifuge", vis(aqua=5, ordo=5), ["PVP", "T T", "PRP"],
           {"P": "glass_phial", "V": "essentia_valve", "T": "essentia_tube", "R": "restricted_essentia_tube"}),
    shaped("alchemical_construct", 1, "distilessentia", vis(aqua=5, ordo=5), ["VTF", "TWT", "FTV"],
           {"V": "essentia_valve", "T": "essentia_tube", "F": "vis_filter", "W": "greatwood_planks"}),
    shaped("alchemical_centrifuge", 1, "centrifuge", vis(aqua=5, ordo=5, perditio=5), [" T ", "ACP", " T "],
           {"T": "essentia_tube", "A": "arcane_alembic", "C": "alchemical_construct", "P": "minecraft:piston"}),
    shaped("essentia_crystallizer", 1, "essentiacrystal", vis(aqua=5, terra=15, ordo=5), ["IDI", "QCQ", "WTW"],
           {"I": "#c:ingots/iron", "D": "minecraft:dispenser", "Q": "balanced_shard",
            "C": "alchemical_construct", "W": "#minecraft:planks", "T": "essentia_tube"}),
    shaped("mnemonic_matrix", 1, "thaumatorium", vis(ignis=5, aqua=5, ordo=5), ["IAI", "ABA", "IAI"],
           {"I": "minecraft:iron_ingot", "A": "amber", "B": "zombie_brain"}),
    shaped("flux_scrubber", 1, "fluxscrub", vis(aqua=16, ordo=16, aer=8), [" B ", "GOG", "STS"],
           {"B": "arcane_bellows", "G": "minecraft:gold_ingot", "O": "minecraft:obsidian",
            "S": "arcane_stone_block", "T": "essentia_tube"}),
    shaped("arcane_pressure_plate", 1, "wardedarcana", vis(aqua=20, ordo=10, ignis=5, terra=10), [" B ", "TDT"],
           {"B": "zombie_brain", "T": "thaumium_ingot", "D": "greatwood_planks"}),
    shaped("node_stabilizer", 1, "nodestabilizer", vis(aqua=32, terra=32, ordo=32), [" G ", "QPQ", "SNS"],
           {"G": "minecraft:gold_ingot", "Q": "balanced_shard", "P": "arcane_pedestal",
            "S": "arcane_stone_block", "N": "nitor"}),
    shaped("node_transducer", 1, "vispower", vis(ignis=32, aer=32, perditio=32), ["RCR", "ISI", "RAR"],
           {"R": "minecraft:redstone", "C": "minecraft:quartz", "I": "minecraft:iron_ingot",
            "S": "arcane_stone_block", "A": "minecraft:gold_ingot"}),
    shaped("vis_relay", 2, "vispower", vis(ignis=8, ordo=8), [" I ", "ISI", " I "],
           {"I": "minecraft:iron_ingot", "S": "arcane_stone_block"}),
    shaped("vis_charge_relay", 1, "vischargerelay", vis(ignis=16, ordo=16, aer=16), [" R ", "W W", "I I"],
           {"R": "minecraft:redstone", "W": "greatwood_planks", "I": "minecraft:iron_ingot"}),
    shaped("focal_manipulator", 1, "focalmanipulation", vis(ignis=32, aer=32, perditio=32, terra=32, aqua=32, ordo=32),
           ["IQI", "SPS", "GTG"],
           {"I": "minecraft:iron_ingot", "Q": "minecraft:quartz", "S": "arcane_stone_block", "P": "primal_charm",
            "G": "minecraft:gold_ingot", "T": "thaumium_ingot"}),
    shaped("golem_fetter", 1, "golemfetter", vis(terra=5, ordo=5), ["SSS", "IRI", "BBB"],
           {"S": "arcane_stone_block", "I": "minecraft:iron_ingot", "R": "minecraft:redstone",
            "B": "minecraft:stone_bricks"}),
    shaped("arcane_stone_block", 9, "arcanestone", vis(terra=1, ignis=1), ["SSS", "SCS", "SSS"],
           {"S": "minecraft:stone", "C": "balanced_shard"}),
    shaped("arcane_stone_bricks", 4, "arcanestone", {}, ["SS", "SS"], {"S": "arcane_stone_block"}),
    shaped("arcane_stone_stairs", 4, "arcanestone", {}, ["K  ", "KK ", "KKK"], {"K": "arcane_stone_block"}),
    shaped("arcane_stone_slab", 6, "arcanestone", {}, ["KKK"], {"K": "arcane_stone_block"}),
    shaped("paving_stone_of_travel", 4, "pavetravel", vis(terra=10, aer=10), ["SAS", "SBS"],
           {"S": "arcane_stone_block", "A": "air_shard", "B": "minecraft:ender_pearl"}),
    shaped("arcane_lamp", 1, "arcanelamp", vis(ignis=8, aer=8, aqua=4, perditio=4), [" S ", "IAI", " N "],
           {"S": "minecraft:glass", "I": "minecraft:iron_ingot", "A": "minecraft:redstone_torch", "N": "nitor"}),
    shaped("arcane_spa", 1, "arcanespa", vis(aqua=16, ordo=8, terra=4), ["QIQ", "SJS", "SPS"],
           {"Q": "minecraft:quartz", "I": "minecraft:iron_ingot", "S": "arcane_stone_block", "J": "warded_jar",
            "P": "minecraft:piston"}),
    shaped("paving_stone_of_warding", 4, "paveward", vis(ignis=10, ordo=10), ["SAS", "SBS"],
           {"S": "arcane_stone_block", "A": "fire_shard", "B": "order_shard"}),
    shaped("arcane_levitator", 1, "levitator", vis(aer=10, terra=5), ["WEW", "BNB", "WAW"],
           {"W": "greatwood_planks", "E": "minecraft:ender_pearl", "B": "minecraft:bucket", "N": "nitor",
            "A": "air_shard"}),
    shaped("arcane_ear", 1, "arcaneear", vis(aer=10, ordo=10), ["GIG", "GBG", "WRW"],
           {"G": "minecraft:glass", "I": "minecraft:iron_ingot", "B": "zombie_brain", "W": "greatwood_planks",
            "R": "minecraft:redstone"}),
    shaped("advanced_alchemical_construct", 4, "advalchemyfurnace", vis(terra=10, ordo=30, aqua=10),
           ["VAV", "APA", "VAV"],
           {"V": "void_metal_ingot", "A": "alchemical_construct", "P": "eldritch_eye"}),
    shaped("runic_matrix", 1, "infusion", vis(ordo=40), ["SBS", "BEB", "SBS"],
           {"S": "arcane_stone_block", "B": "#thaumrust_4:shards", "E": "minecraft:ender_pearl"}),
    shaped("gold_wand_cap", 1, "cap_gold", vis(ordo=3, ignis=3, aer=3), ["NNN", "N N"],
           {"N": "#c:nuggets/gold"}),
    shaped("copper_wand_cap", 1, "cap_copper", vis(ordo=2, ignis=2, aer=2), ["NNN", "N N"],
           {"N": "#c:nuggets/copper"}),
    shaped("inert_silver_wand_cap", 1, "cap_silver", vis(ordo=4, ignis=4, aer=4), ["NNN", "N N"],
           {"N": "#c:nuggets/silver"}),
    shaped("inert_thaumium_wand_cap", 1, "cap_thaumium", vis(ordo=6, ignis=6, aer=6), ["NNN", "N N"],
           {"N": "thaumium_nugget"}),
    shaped("inert_void_wand_cap", 1, "capvoid", vis(perditio=27, ordo=27, ignis=18, aer=18), ["NNN", "N N"],
           {"N": "void_metal_nugget"}),
    shaped("greatwood_wand_rod", 1, "rod_greatwood", vis(perditio=3), [" G", "G "], {"G": "greatwood_log"}),
]
RECIPES += [
    shaped(f"{el}_arrow", 8, "primalarrow", vis(**{asp: 8}), ["AAA", "ASA", "AAA"],
           {"A": "minecraft:arrow", "S": f"{el}_shard"})
    for el, asp in ELEMENTS
]
ROD_KEY = {"icy": "ice"}
RECIPES += [
    shaped(f"{wood}_staff_core", 1, f"rod_{ROD_KEY.get(wood, wood)}_staff", vis(ordo=cost), ["  S", " G ", "G  "],
           {"S": "primal_charm", "G": f"{wood}_wand_rod"})
    for wood, cost in [("greatwood", 8), ("obsidian", 14), ("silverwood", 24), ("icy", 14), ("quartz", 14),
                       ("reed", 14), ("blaze", 14), ("bone", 14)]
]


def problems(recipes):
    out = []
    for r in recipes:
        pat = r.get("pattern")
        if pat is None:
            continue
        rid = r["result"]["id"]
        if len({len(row) for row in pat}) > 1:
            out.append(f"{rid}: pattern rows differ in length")
        letters = {c for row in pat for c in row if c != " "}
        keys = set(r["key"])
        if letters - keys:
            out.append(f"{rid}: letters without key {sorted(letters - keys)}")
        if keys - letters:
            out.append(f"{rid}: keys not used {sorted(keys - letters)}")
    return out


def main():
    if ARCANE.exists():
        shutil.rmtree(ARCANE)
    for old in (OLD_ARCANE, PENDING):
        if old.exists():
            shutil.rmtree(old)
    for data in RECIPES:
        write(ARCANE / f"{data['result']['id'].split(':', 1)[1]}.json", data)
    print("arcane written:", len(RECIPES))
    bad = problems(RECIPES)
    print("problems:", len(bad))
    for line in bad:
        print(line)


if __name__ == "__main__":
    main()
