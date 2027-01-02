import shutil

from gen_lib import DATA, MOD, write

INFUSION = DATA / "thaumcraft" / "infusion"
ENCHANT = DATA / "thaumcraft" / "infusion_enchantment"
CATALYST = "salis_mundus"
OWN_ENCHANTS = {"haste", "repair"}
DUST = ["#c:dusts"]
QUARTZ = "minecraft:quartz"
DIAMOND = "minecraft:diamond"
LOG = "greatwood_log"
SHARD = {0: "air_shard", 1: "fire_shard", 2: "water_shard", 3: "earth_shard", 4: "order_shard",
         5: "entropy_shard", 6: "balanced_shard"}


def f(v):
    return v if (":" in v or v.startswith("#")) else f"{MOD}:{v}"


def A(s):
    return {k: int(n) for k, n in (p.split(":") for p in s.split())}


def row(name, research, result, aspects, centre, comps, instability, count=1, data=None):
    return (name, research, result, count, data, instability, aspects, centre, comps)


ROWS = [
    row("silver_wand_cap", "cap_silver", "silver_wand_cap", "potentia:2 auram:1", "inert_silver_wand_cap",
        DUST * 2, 4),
    row("thaumium_wand_cap", "cap_thaumium", "thaumium_wand_cap", "potentia:2 auram:1",
        "inert_thaumium_wand_cap", DUST * 3, 5),
    row("void_wand_cap", "capvoid", "void_wand_cap", "potentia:2 vacuos:2 alienis:2 auram:2",
        "inert_void_wand_cap", DUST * 4, 8),
    row("obsidian_wand_rod", "rod_obsidian", "obsidian_wand_rod", "terra:2 praecantatio:1 tenebrae:1",
        "minecraft:obsidian", [SHARD[6], SHARD[3]], 3),
    row("ice_wand_rod", "rod_ice", "ice_wand_rod", "aqua:2 praecantatio:1 gelum:1", "minecraft:ice",
        [SHARD[6], SHARD[2]], 3),
    row("quartz_wand_rod", "rod_quartz", "quartz_wand_rod", "ordo:2 praecantatio:1 vitreus:1",
        "minecraft:quartz_block", [SHARD[6], SHARD[4]], 3),
    row("reed_wand_rod", "rod_reed", "reed_wand_rod", "aer:2 praecantatio:1 motus:1", "minecraft:sugar_cane",
        [SHARD[6], SHARD[0]], 3),
    row("blaze_wand_rod", "rod_blaze", "blaze_wand_rod", "ignis:2 praecantatio:1 bestia:1",
        "minecraft:blaze_rod", [SHARD[6], SHARD[1]], 3),
    row("silverwood_wand_rod", "rod_silverwood", "silverwood_wand_rod",
        "aer:9 ignis:9 aqua:9 terra:9 ordo:9 perditio:9 praecantatio:9", "silverwood_log",
        [SHARD[6], SHARD[0], SHARD[1], SHARD[2], SHARD[3], SHARD[4], SHARD[5]], 5),
    row("primal_staff_core", "rodprimalstaff", "primal_staff_core",
        "aer:1 ignis:1 aqua:1 terra:1 ordo:1 perditio:1 praecantatio:2", "silverwood_wand_rod",
        ["primal_charm", "obsidian_wand_rod", "ice_wand_rod", "quartz_wand_rod", "primal_charm",
         "reed_wand_rod", "blaze_wand_rod", "bone_wand_rod"], 8),
    row("focus_hellbat", "focushellbat", "focus_hellbat", "ignis:25 aer:15 bestia:15 perditio:25",
        "minecraft:blaze_powder", [QUARTZ, SHARD[1], QUARTZ, SHARD[0], QUARTZ, SHARD[5]], 3),
    row("focus_portable_hole", "focusportablehole", "focus_portable_hole",
        "iter:25 alienis:10 permutatio:10 perditio:25", "minecraft:ender_pearl",
        [QUARTZ, SHARD[3], QUARTZ, SHARD[0], QUARTZ, SHARD[5]], 3),
    row("focus_warding", "focuswarding", "focus_warding", "terra:25 tutamen:25 ordo:25 cognitio:10",
        "minecraft:nether_star",
        ["quicksilver", SHARD[3], QUARTZ, SHARD[4], "quicksilver", SHARD[3], QUARTZ, SHARD[4]], 4),
    row("wand_recharge_pedestal", "wandped", "wand_recharge_pedestal", "auram:10 praecantatio:15 permutatio:15",
        "arcane_pedestal", ["minecraft:gold_ingot", DIAMOND, "primal_charm", DIAMOND], 3),
    row("compound_recharge_focus", "wandpedfoc", "compound_recharge_focus", "ordo:10 praecantatio:15 permutatio:10",
        "minecraft:comparator", [SHARD[3], "vis_filter"] * 4, 4),
    row("advanced_node_stabilizer", "nodestabilizeradv", "advanced_node_stabilizer",
        "auram:32 praecantatio:16 ordo:16 potentia:16", "node_stabilizer",
        ["nitor", "minecraft:redstone_block", "alumentum", "minecraft:redstone_block"] * 2, 10),
    row("brain_in_a_jar", "jarbrain", "brain_in_a_jar", "cognitio:10 sensus:10 exanimis:20", "warded_jar",
        ["zombie_brain", "minecraft:spider_eye", "minecraft:water_bucket", "minecraft:spider_eye"], 4),
    row("thaumostatic_harness", "hoverharness", "thaumostatic_harness", "volatus:32 potentia:32 machina:32 iter:16",
        "minecraft:leather_chestplate",
        [SHARD[0], SHARD[0], "greatwood_planks", "greatwood_planks", "minecraft:comparator", "minecraft:gold_ingot",
         "minecraft:gold_ingot", "minecraft:iron_ingot", "minecraft:iron_ingot"], 6),
    row("magic_mirror", "mirror", "magic_mirror", "iter:8 tenebrae:8 permutatio:8", "mirrored_glass",
        ["minecraft:gold_ingot"] * 3 + ["minecraft:ender_pearl"], 1),
    row("magic_hand_mirror", "mirrorhand", "magic_hand_mirror", "instrumentum:16 iter:16", "magic_mirror",
        ["minecraft:stick", "minecraft:compass", "minecraft:map"], 5),
    row("essentia_mirror", "mirroressentia", "essentia_mirror", "iter:8 aqua:8 permutatio:8", "mirrored_glass",
        ["minecraft:iron_ingot"] * 3 + ["minecraft:ender_pearl"], 2),
    row("axe_of_the_stream", "elementalaxe", "axe_of_the_stream", "aqua:16 arbor:8", "thaumium_axe",
        [SHARD[2], SHARD[2], DIAMOND, LOG], 1),
    row("pickaxe_of_the_core", "elementalpick", "pickaxe_of_the_core", "ignis:8 perfodio:8 sensus:8",
        "thaumium_pickaxe", [SHARD[1], SHARD[1], DIAMOND, LOG], 1),
    row("sword_of_the_zephyr", "elementalsword", "sword_of_the_zephyr", "aer:8 motus:8 potentia:8",
        "thaumium_sword", [SHARD[0], SHARD[0], DIAMOND, LOG], 1),
    row("shovel_of_the_earthmover", "elementalshovel", "shovel_of_the_earthmover", "terra:16 fabrico:8",
        "thaumium_shovel", [SHARD[3], SHARD[3], DIAMOND, LOG], 1),
    row("hoe_of_growth", "elementalhoe", "hoe_of_growth", "messis:8 herba:8 terra:8", "thaumium_hoe",
        [SHARD[4], SHARD[5], DIAMOND, LOG], 1),
    row("boots_of_the_traveler", "bootstraveller", "boots_of_the_traveler", "volatus:25 iter:25",
        "minecraft:leather_boots",
        [SHARD[0], SHARD[0], "enchanted_fabric", "enchanted_fabric", "minecraft:feather", "minecraft:cod"], 1),
    row("golem_core_alchemy", "corealchemy", "golem_core_alchemy", "praecantatio:15 aqua:15 motus:15",
        "golem_core_decanting", ["warded_jar", "minecraft:potion", "minecraft:potion", "minecraft:potion"], 2),
    row("golem_core_sorting", "coresorting", "golem_core_sorting", "vacuos:16 permutatio:16 fames:16 lucrum:16",
        "zombie_brain", ["golem_core_fill", "minecraft:comparator", "golem_core_empty", "minecraft:paper"], 3),
    row("golem_core_chop", "corelumber", "golem_core_chop", "instrumentum:16 arbor:16 messis:16",
        "golem_core_harvest", ["axe_of_the_stream", "minecraft:iron_axe", "minecraft:iron_axe",
                               "minecraft:iron_axe"], 2),
    row("golem_core_fishing", "corefishing", "golem_core_fishing", "aqua:16 messis:16 bestia:16",
        "golem_core_harvest", ["minecraft:fishing_rod", "minecraft:cod", "minecraft:salmon",
                               "minecraft:tropical_fish"], 3),
    row("golem_core_use", "coreuse", "golem_core_use", "instrumentum:20 machina:20 humanus:20",
        "golem_core_empty", ["minecraft:comparator", "minecraft:flint_and_steel", "minecraft:shears",
                             "minecraft:lever"], 3),
    row("arcane_bore", "arcanebore", "arcane_bore", "potentia:16 perfodio:32 machina:32 vacuos:16 motus:16",
        "minecraft:piston", ["greatwood_planks", "greatwood_planks", "minecraft:gold_ingot", "minecraft:gold_ingot",
                             "minecraft:diamond_pickaxe", "minecraft:diamond_shovel", SHARD[0], SHARD[3]], 4),
    row("traveling_trunk", "traveltrunk", "traveling_trunk", "motus:4 spiritus:4 iter:4 vacuos:16", "hungry_chest",
        ["minecraft:iron_ingot", "greatwood_planks", "wood_golem", "greatwood_planks"], 3),
    row("lamp_of_growth", "lampgrowth", "lamp_of_growth", "herba:16 lux:8 victus:16", "arcane_lamp",
        ["minecraft:gold_ingot", "minecraft:bone_meal", SHARD[3], "minecraft:gold_ingot", "minecraft:bone_meal",
         SHARD[3]], 4),
    row("lamp_of_fertility", "lampfertility", "lamp_of_fertility", "bestia:16 victus:16 lux:8", "arcane_lamp",
        ["minecraft:gold_ingot", "minecraft:wheat", SHARD[1], "minecraft:gold_ingot", "minecraft:carrot",
         SHARD[1]], 4),
    row("fortress_helmet", "armorfortress", "fortress_helmet", "metallum:24 tutamen:16 praecantatio:16",
        "thaumium_helmet", ["thaumium_ingot", "thaumium_ingot", "minecraft:gold_ingot", "minecraft:gold_ingot",
                            "minecraft:emerald"], 3),
    row("fortress_cuirass", "armorfortress", "fortress_cuirass", "metallum:24 tutamen:24 praecantatio:16",
        "thaumium_chestplate", ["thaumium_ingot"] * 4 + ["minecraft:gold_ingot", "minecraft:leather"], 3),
    row("fortress_thigh_guards", "armorfortress", "fortress_thigh_guards", "metallum:24 tutamen:20 praecantatio:16",
        "thaumium_leggings", ["thaumium_ingot"] * 3 + ["minecraft:gold_ingot", "minecraft:leather"], 3),
    row("void_robe_hood", "armorvoidfortress", "void_robe_hood", "metallum:16 sensus:16 tutamen:16 pannus:16 "
        "praecantatio:16 alienis:16 vacuos:16", "void_metal_helmet",
        ["goggles_of_revealing", "enchanted_fabric", "enchanted_fabric", CATALYST, "enchanted_fabric",
         "enchanted_fabric"], 6),
    row("void_robe_robe", "armorvoidfortress", "void_robe_robe", "metallum:24 tutamen:24 pannus:24 "
        "praecantatio:16 alienis:16 vacuos:24", "void_metal_chestplate",
        ["robe_chestplate", "void_metal_ingot", "thaumium_ingot", CATALYST, "enchanted_fabric", "minecraft:leather"],
        6),
    row("void_robe_leggings", "armorvoidfortress", "void_robe_leggings", "metallum:20 tutamen:20 pannus:20 "
        "praecantatio:16 alienis:16 vacuos:20", "void_metal_leggings",
        ["robe_leggings", "void_metal_ingot", "thaumium_ingot", CATALYST, "enchanted_fabric", "minecraft:leather"],
        6),
    row("fortress_helmet_goggles", "helmgoggles", "fortress_helmet", "sensus:32 auram:16 tutamen:16", "fortress_helmet",
        ["minecraft:slime_ball", "goggles_of_revealing"], 5, data={"goggles": 1}),
    row("fortress_helmet_grinning_devil", "maskgrinningdevil", "fortress_helmet", "cognitio:64 sano:64 tutamen:16",
        "fortress_helmet", ["minecraft:ink_sac", "minecraft:iron_ingot", "minecraft:leather", "shimmerleaf",
                            "zombie_brain", "minecraft:iron_ingot"], 8, data={"mask": 0}),
    row("fortress_helmet_angry_ghost", "maskangryghost", "fortress_helmet", "perditio:64 mortuus:64 tutamen:16",
        "fortress_helmet", ["minecraft:bone_meal", "minecraft:iron_ingot", "minecraft:leather",
                            "minecraft:poisonous_potato", "minecraft:wither_skeleton_skull", "minecraft:iron_ingot"],
        8, data={"mask": 1}),
    row("fortress_helmet_sipping_fiend", "masksippingfiend", "fortress_helmet", "exanimis:64 victus:64 tutamen:16",
        "fortress_helmet", ["minecraft:red_dye", "minecraft:iron_ingot", "minecraft:leather", "minecraft:ghast_tear",
                            "minecraft:milk_bucket", "minecraft:iron_ingot"], 8, data={"mask": 2}),
    row("sanity_checker", "sanitycheck", "sanity_checker", "cognitio:24 sensus:24 alienis:8", "thaumometer",
        ["mirrored_glass", "zombie_brain", DIAMOND], 4),
    row("essentia_reservoir", "essentiareservoir", "essentia_reservoir", "aqua:8 vacuos:8 praecantatio:8 permutatio:8",
        "essentia_buffer", ["void_metal_ingot", "warded_jar", "warded_jar", "void_metal_ingot", "warded_jar",
                            "warded_jar"], 6),
    row("primal_crusher", "primalcrusher", "primal_crusher",
        "perfodio:24 instrumentum:24 perditio:16 vacuos:16 telum:16 alienis:16 lucrum:16", "eldritch_eye",
        [ "primal_charm", "void_metal_pickaxe", "void_metal_shovel", "primal_charm", "pickaxe_of_the_core",
          "shovel_of_the_earthmover"], 6),
    row("eldritch_eye", "oculus", "eldritch_eye", "alienis:64 vacuos:16 tenebrae:16 iter:16", "minecraft:ender_eye",
        ["void_seed", "minecraft:gold_ingot"], 5),
    row("sinister_lodestone", "sinstone", "sinister_lodestone", "sensus:8 tenebrae:8 alienis:8 auram:8",
        "minecraft:flint", ["nitor", SHARD[4], "knowledge_fragment", SHARD[5]], 5),
    row("amulet_of_vis_storage", "visamulet", "amulet_of_vis_storage", "auram:24 potentia:64 praecantatio:64 vacuos:24",
        "mundane_amulet", ["primal_charm", "mixed_crystal_cluster", "mixed_crystal_cluster", "primal_charm",
                           "mixed_crystal_cluster", "mixed_crystal_cluster"], 6),
    row("amulet_of_runic_shielding", "runicarmor", "amulet_of_runic_shielding",
        "tutamen:20 praecantatio:35 potentia:35", "mundane_amulet",
        ["primal_charm", "amber", "enchanted_fabric", "nitor", "nitor", "scribing_tools"], 4),
    row("amulet_of_emergency_shielding", "runicemergency", "amulet_of_emergency_shielding",
        "tutamen:20 praecantatio:35 terra:32 vacuos:32", "amulet_of_runic_shielding",
        [SHARD[6], SHARD[3], SHARD[3], "minecraft:potion", SHARD[3], SHARD[3]], 7),
    row("ring_of_runic_shielding", "runicarmor", "ring_of_runic_shielding",
        "tutamen:10 praecantatio:25 potentia:25", "mundane_ring",
        ["primal_charm", "amber", "enchanted_fabric", "nitor", "scribing_tools"], 3),
    row("charged_ring_of_shielding", "runiccharged", "charged_ring_of_shielding",
        "tutamen:16 praecantatio:16 potentia:64", "ring_of_runic_shielding",
        [SHARD[6], SHARD[1], SHARD[1], "minecraft:potion", SHARD[1], SHARD[1]], 6),
    row("revitalizing_ring_of_shielding", "runichealing", "revitalizing_ring_of_shielding",
        "tutamen:16 praecantatio:16 aqua:32 sano:32", "ring_of_runic_shielding",
        [SHARD[6], SHARD[2], SHARD[2], "minecraft:potion", SHARD[2], SHARD[2]], 6),
    row("girdle_of_runic_shielding", "runicarmor", "girdle_of_runic_shielding",
        "tutamen:30 praecantatio:50 potentia:50", "mundane_belt",
        ["primal_charm", "amber", "enchanted_fabric", "nitor", "nitor", "nitor", "scribing_tools"], 4),
    row("kinetic_girdle_of_shielding", "runickinetic", "kinetic_girdle_of_shielding",
        "tutamen:33 praecantatio:55 aer:64", "girdle_of_runic_shielding",
        [SHARD[6], SHARD[0], SHARD[0], "minecraft:potion", SHARD[0], SHARD[0]], 7),
    row("hover_girdle", "hovergirdle", "hover_girdle", "volatus:16 potentia:32 aer:32 iter:16", "mundane_belt",
        [SHARD[0], "minecraft:feather", "minecraft:gold_ingot", SHARD[3], "minecraft:feather", "minecraft:gold_ingot"], 8),
]

ENCH = [
    ("repair", "praecantatio:8 fabrico:10 ordo:10", ["minecraft:anvil"]),
    ("haste", "praecantatio:4 iter:8 volatus:8", ["nitor"]),
    ("protection", "praecantatio:4 tutamen:8", ["minecraft:iron_ingot"]),
    ("fire_protection", "praecantatio:4 tutamen:4 ignis:4", ["minecraft:iron_ingot", "minecraft:magma_cream"]),
    ("blast_protection", "praecantatio:4 tutamen:4 perditio:4", ["minecraft:iron_ingot", "minecraft:gunpowder"]),
    ("projectile_protection", "praecantatio:4 tutamen:4 volatus:4", ["minecraft:iron_ingot", "minecraft:arrow"]),
    ("feather_falling", "praecantatio:4 aer:4 volatus:4", ["minecraft:feather"]),
    ("respiration", "praecantatio:4 aer:8 aqua:8", ["minecraft:sugar_cane"]),
    ("aqua_affinity", "praecantatio:4 motus:8 aqua:8", ["minecraft:sugar_cane", "minecraft:slime_ball"]),
    ("thorns", "praecantatio:4 telum:8 herba:8", ["minecraft:dead_bush", QUARTZ]),
    ("sharpness", "praecantatio:4 telum:8", ["minecraft:iron_sword"]),
    ("smite", "praecantatio:4 telum:4 exanimis:4", ["minecraft:iron_sword", "minecraft:glowstone_dust"]),
    ("bane_of_arthropods", "praecantatio:4 telum:4 bestia:4", ["minecraft:iron_sword", "amber"]),
    ("knockback", "praecantatio:4 telum:3 motus:3", ["minecraft:piston"]),
    ("fire_aspect", "praecantatio:4 telum:4 ignis:8", ["minecraft:iron_sword", "minecraft:blaze_powder"]),
    ("looting", "praecantatio:4 telum:4 lucrum:8", ["minecraft:iron_sword", DIAMOND]),
    ("efficiency", "praecantatio:4 instrumentum:4 ordo:4", ["minecraft:iron_pickaxe"]),
    ("silk_touch", "praecantatio:16 instrumentum:16 ordo:16 messis:16 perfodio:16",
     ["minecraft:iron_pickaxe", "minecraft:cobweb"]),
    ("unbreaking", "praecantatio:4 instrumentum:4 ordo:8", ["minecraft:iron_pickaxe", "minecraft:obsidian"]),
    ("fortune", "praecantatio:4 instrumentum:4 lucrum:8", ["minecraft:iron_pickaxe", DIAMOND]),
    ("power", "praecantatio:4 telum:8", ["minecraft:bow"]),
    ("punch", "praecantatio:4 telum:3 motus:3", ["minecraft:piston"]),
    ("flame", "praecantatio:4 telum:4 ignis:8", ["minecraft:bow", "minecraft:blaze_powder"]),
    ("infinity", "praecantatio:8 telum:16 vacuos:16 permutatio:16", ["minecraft:bow", "minecraft:arrow"]),
]


def main():
    if INFUSION.exists():
        shutil.rmtree(INFUSION)
    if ENCHANT.exists():
        shutil.rmtree(ENCHANT)
    for name, research, result, count, data, instability, aspects, centre, comps in ROWS:
        out = {"research": research, "instability": instability, "aspects": A(aspects), "centre": f(centre),
               "components": [f(c) for c in comps],
               "result": {"id": f(result), "count": count, **({"data": data} if data else {})}}
        write(INFUSION / f"{name}.json", out)
    for enchant, aspects, comps in ENCH:
        write(ENCHANT / f"{enchant}.json", {"research": "infusionenchantment", "enchantment": f"{MOD}:{enchant}" if enchant in OWN_ENCHANTS else f"minecraft:{enchant}",
                                            "instability": 0, "aspects": A(aspects),
                                            "components": [f(c) for c in comps + [CATALYST]]})
    print("infusion written:", len(ROWS), "enchantments written:", len(ENCH))


if __name__ == "__main__":
    main()
