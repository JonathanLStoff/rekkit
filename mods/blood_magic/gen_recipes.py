"""Writes blood_magic crafting recipes from the Java GameRegistry calls (AlchemicalWizardry.load).

Rows: (kind, output_id, count, pattern_or_ingredients, key). kind: shaped | orb_shaped | shapeless.
Orb ids in orb_shaped keys become #blood_magic:orbs/tier_N (tier = orb level).
Ids that the mod or vanilla does not define are skipped and printed. Java line in comments.
"""
import json, os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "content", "data", "blood_magic", "recipe")
ITEM_DIRS = [os.path.join(HERE, "content", "data", "blood_magic", "horizon", k) for k in ("item", "block")]
FLUID_ITEMS = {"bucket_of_life"}  # made by horizon/fluid/life_essence.json
ORB_TIER = {"weak_blood_orb": 1, "apprentice_blood_orb": 2, "magicians_blood_orb": 3,
            "master_blood_orb": 4, "archmages_blood_orb": 5, "transcendent_blood_orb": 6}

# The Java passes exact ItemStacks everywhere (no ore-dictionary names), so these are exact items, not c: tags.
G, LAVA_BKT, COBBLE, WATER_BKT, BKT = "minecraft:glass", "minecraft:lava_bucket", "minecraft:cobblestone", "minecraft:water_bucket", "minecraft:bucket"
IRON, GOLD, DIA = "minecraft:iron_ingot", "minecraft:gold_ingot", "minecraft:diamond"
STONE, OBS, MAGMA, STRING, FURN = "minecraft:stone", "minecraft:obsidian", "minecraft:magma_cream", "minecraft:string", "minecraft:furnace"
SUGAR, FEATHER, GHAST, GLOWD, REDD = "minecraft:sugar", "minecraft:feather", "minecraft:ghast_tear", "minecraft:glowstone_dust", "minecraft:redstone"
GLOWB, IRONB, SAPLING, REED, RWOOL, STICK, GOLDNUG = "minecraft:glowstone", "minecraft:iron_block", "minecraft:oak_sapling", "minecraft:sugar_cane", "minecraft:red_wool", "minecraft:stick", "minecraft:gold_nugget"
GUNPOWDER = "minecraft:gunpowder"
# 1.7.10 dye, any meta: the 16 colours plus the four items that were dyes themselves.
DYES = ["minecraft:%s_dye" % c for c in ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray",
        "cyan", "purple", "blue", "brown", "green", "red", "black")] + ["minecraft:" + i for i in ("ink_sac", "cocoa_beans", "lapis_lazuli", "bone_meal")]
# 1.7.10 log, any meta: its four woods only (log2 is another block).
LOGS = ["minecraft:%s_log" % w for w in ("oak", "spruce", "birch", "jungle")]

def with_components(item, components):
    return {"type": "neoforge:components", "items": item, "components": components}

def unused_tool(kind):
    # ItemStack(scribe tool) is damage 0: a used tool does not match.
    return with_components("blood_magic:elemental_inscription_tool_" + kind, {"minecraft:damage": 0})

# Mod ids as the Java fields name them (meta 0 where a stack has meta).
CORE = {"quartz": "quartz_rod", "empty": "empty_core", "magicales_cable": "magicales_cable", "wood_brace": "wooden_brace",
        "stone_brace": "stone_brace", "projectile": "projectile_core", "self": "self_core", "melee": "melee_core",
        "paradigm": "paradigm_plate", "output": "output_spell_cable", "flame": "fire_core", "ice": "icy_core",
        "wind": "gusty_core", "earth": "earthen_core", "input": "input_spell_cable", "cracked": "cracked_runic_plate",
        "runic": "runic_plate", "imbued_runic": "imbued_runic_plate", "default": "unattuned_core",
        "offense": "offensive_core", "defensive": "defensive_core", "environmental": "environmental_core",
        "power": "power_core", "cost": "reduction_core", "potency": "potency_core", "obsidian_brace": "obsidian_brace",
        "tool": "tool_core", "ethereal": "ethereal_slate", "life_shard": "life_shard", "soul_shard": "soul_shard",
        "soul_plate": "soul_runic_plate", "living_brace": "living_brace", "ender_shard": "ender_shard"}
ALCH = {"offensa": "offensa", "praesidium": "praesidium", "orbis_terrae": "orbis_terrae",
        "strengthened_catalyst": "strengthened_catalyst", "concentrated_catalyst": "concentrated_catalyst",
        "fractured_bone": "fractured_bone", "virtus": "virtus", "reductus": "reductus", "potentia": "potentia"}
M = {  # Java local -> id
    "blank": "blank_slate", "rslate": "reinforced_slate", "islate": "imbued_slate", "dslate": "demonic_slate",
    "weak_orb": "weak_blood_orb", "apprentice_orb": "apprentice_blood_orb", "magician_orb": "magicians_blood_orb",
    "master_orb": "master_blood_orb", "archmage_orb": "archmages_blood_orb", "transc_orb": "transcendent_blood_orb",
    "water_sigil": "water_sigil", "lava_sigil": "lava_sigil", "void_sigil": "void_sigil", "air_sigil": "air_sigil",
    "lava_crystal": "lava_crystal", "weak_shard": "weak_blood_shard", "demon_shard": "demon_blood_shard",
    "simple_catalyst": "simple_catalyst", "ritual_diviner": "ritual_diviner", "dusk_diviner": "ritual_diviner",
    "dusk_tool": "elemental_inscription_tool_dusk", "dawn_tool": "elemental_inscription_tool_dawn",
    "air_tool": "elemental_inscription_tool_air", "water_tool": "elemental_inscription_tool_water",
    "fire_tool": "elemental_inscription_tool_fire", "earth_tool": "elemental_inscription_tool_earth",
    "divination": "divination_sigil", "mining": "sigil_of_the_fast_miner", "elemental": "sigil_of_elemental_affinity",
    "holding": "sigil_of_holding", "haste": "sigil_of_haste", "bridge": "sigil_of_the_phantom_bridge",
    "magnetism": "sigil_of_magnetism", "blood_lamp": "sigil_of_the_blood_lamp", "compression": "sigil_of_compression",
    "ender_severance": "sigil_of_ender_severance", "supression": "sigil_of_supression", "harvest": "harvest_goddess_sigil",
    "armour_inhibitor": "armour_inhibitor", "energy_bazooka": "energy_bazooka", "energy_blaster": "energy_blaster",
    "tennebrae": "tenebrae", "aether": "aether", "terrae": "terrae", "incendium": "incendium", "aquasalus": "aquasalus",
    "crystallos": "crystallos", "crepitous": "crepitous", "magicales": "magicales", "sanctus": "sanctus",
    "dagger": "sacrificial_knife", "attuned": "unattuned_crystal", "inputrf": "input_routing_focus",
    "tele": "teleposition_focus", "rtele": "reinforced_teleposition_focus", "dtele": "demonic_teleposition_focus",
    "etele": "enhanced_teleposition_focus", "tank_seg": "alchemic_segmenter", "tank_clr": "alchemic_cleanser",
    "dest_clr": "destination_clearer", "ender_shard": "ender_shard", "bucket_life": "bucket_of_life",
    "rune_sac": "rune_of_sacrifice", "rune_ssac": "rune_of_self_sacrifice", "speed_rune": "speed_rune",
    "blood_rune": "blood_rune", "ritual_stone": "ritual_stone", "master_stone": "master_ritual_stone",
    "imperfect_stone": "imperfect_ritual_stone", "altar": "blood_altar", "empty_socket": "empty_socket",
    "blood_socket": "blood_socket", "armour_forge": "armour_forge", "lg_brick": "large_bloodstone_brick",
    "brick": "bloodstone_brick", "hom_heart": "hom_heart", "writing_table": "alchemic_chemistry_set",
    "pedestal": "arcane_pedestal", "plinth": "arcane_plinth", "teleposer": "teleposer", "crystal": "crystal_cluster",
    "calcinator": "alchemic_calcinator", "belljar": "crystal_belljar", "reagent_conduit": "reagent_conduit",
    "conduit": "conduit", "paradigm_blk": "spell_paradigm", "effect_blk": "spell_effect",
    "modifier_blk": "spell_modifier", "enhancement_blk": "spell_enhancement", "crucible": "incense_crucible",
    "stability": "stability_glyph", "enchant_glyph": "enchantment_glyph", "ritual_dismantler": "ritual_dismantler",
    "growth": "growth_sigil", "dust_glow": GLOWD, "dust_red": REDD,
}
M.update({k: v for k, v in CORE.items()})
M.update({k: v for k, v in ALCH.items()})

# ---- Plain shaped: Java lines 697-1088 (addRecipe with ItemStack or Object[] grid, no orb cell) ----
SHAPED = [
    # 714 blood altar
    ("shaped", "blood_altar", 1, ["s s", "scs", "gdg"], {"s": STONE, "c": FURN, "d": DIA, "g": GOLD}),
    # 718 speed rune
    ("shaped", "speed_rune", 1, ["sbs", "uru", "sbs"], {"u": SUGAR, "s": STONE, "r": "blood_rune", "b": "blank_slate"}),
    # 873 empty socket
    ("shaped", "empty_socket", 1, ["bgb", "gdg", "bgb"], {"b": "weak_blood_shard", "g": G, "d": DIA}),
    # 878 bloodstone brick, 4 per craft
    ("shaped", "bloodstone_brick", 4, ["bb", "bb"], {"b": "large_bloodstone_brick"}),
    # 921 arcane pedestal
    ("shaped", "arcane_pedestal", 1, ["ooo", " c ", "ooo"], {"o": OBS, "c": "weak_blood_shard"}),
    # 923 arcane plinth
    ("shaped", "arcane_plinth", 1, ["iii", " p ", "iii"], {"i": IRONB, "p": "arcane_pedestal"}),
    # 971 teleposer
    ("shaped", "teleposer", 1, ["ggg", "efe", "ggg"], {"g": GOLD, "f": "teleposition_focus", "e": "minecraft:ender_pearl"}),
    # 999 armour inhibitor
    ("shaped", "armour_inhibitor", 1, [" gg", "gsg", "gg "], {"g": GOLD, "s": "weak_blood_shard"}),
    # 1086 key of diablo: id not in mod, skipped below
    # 1001 ritual diviner
    ("shaped", "ritual_diviner", 1, ["d1d", "2e3", "d4d"],
     {"1": unused_tool("air"), "2": unused_tool("water"), "3": unused_tool("fire"), "4": unused_tool("earth"), "d": DIA, "e": "minecraft:emerald"}),
    # 1021 dusk diviner (metadata 1: may place dusk stones), 2237 dawn diviner (metadata 2) made from a dusk one
    ("shaped", "ritual_diviner", 1, [" d ", "srs", " d "],
     {"d": unused_tool("dusk"), "s": "demonic_slate", "r": "ritual_diviner"}, "ritual_diviner_dusk", {"minecraft:custom_model_data": {"strings": ["dusk"]}}),
    ("shaped", "ritual_diviner", 1, [" d ", "srs", " d "],
     {"d": unused_tool("dawn"), "s": "ethereal_slate", "r": with_components("blood_magic:ritual_diviner", {"minecraft:custom_model_data": {"strings": ["dusk"]}})},
     "ritual_diviner_dawn", {"minecraft:custom_model_data": {"strings": ["dawn"]}}),
    # 1035 sigil of magnetism (orb cell handled in ORB below) -- see ORB_SHAPED
    # 2107 ritual stone etc. handled below
    # 1657 crystal cluster (block)
    ("shaped", "crystal_cluster", 1, ["lsl", "sls", "lsl"], {"l": "life_shard", "s": "soul_shard"}),
    # 1658 crystal cluster brick x4
    ("shaped", "crystal_cluster_brick", 4, ["ss", "ss"], {"s": "crystal_cluster"}),
    # 1661 quartz rod
    ("shaped", "quartz_rod", 1, ["qqq"], {"q": "minecraft:quartz"}),
    # 1662 empty core
    ("shaped", "empty_core", 1, ["gig", "nrn", "gig"], {"n": GOLD, "i": IRON, "g": G, "r": "simple_catalyst"}),
    # 1665 magicales cable x5
    ("shaped", "magicales_cable", 5, ["sss", "mmm", "sss"], {"s": STRING, "m": "magicales"}),
    # 1668 wooden brace
    ("shaped", "wooden_brace", 1, [" il", "ili", "li "], {"l": LOGS, "i": STRING}),
    # 1670 stone brace
    ("shaped", "stone_brace", 1, [" is", "isi", "si "], {"i": IRON, "s": "reinforced_slate"}),
    # 1671 obsidian brace
    ("shaped", "obsidian_brace", 1, [" is", "ibi", "si "], {"i": OBS, "s": "reinforced_slate", "b": "stone_brace"}),
    # 1673 living brace
    ("shaped", "living_brace", 1, [" gc", "gog", "sg "], {"g": GOLD, "o": "obsidian_brace", "c": "life_shard", "s": "demonic_slate"}),
    # 1748 paradigm plate
    ("shaped", "paradigm_plate", 1, ["isi", "rgr", "isi"], {"i": IRON, "r": STONE, "g": GOLD, "s": "reinforced_slate"}),
    # 1750 output spell cable
    ("shaped", "output_spell_cable", 1, [" si", "s c", " si"], {"s": STONE, "i": IRON, "c": "simple_catalyst"}),
    # 1798 input spell cable
    ("shaped", "input_spell_cable", 1, ["ws ", "rcs", "ws "], {"w": "blank_slate", "s": STONE, "r": "imbued_slate", "c": "simple_catalyst"}),
    # 1979 blood conduit
    ("shaped", "spell_conduit", 1, ["q q", "ccc", "q q"], {"q": "quartz_rod", "c": "magicales_cable"}),
    # 2087 attuned crystal
    ("shaped", "alchemic_router", 1, ["Sr ", " ar", "s S"],
     {"r": "quartz_rod", "s": "minecraft:stick", "a": "strengthened_catalyst", "S": STONE}),
    # 2102 tank segmenter
    ("shaped", "alchemic_segmenter", 1, ["gqi", " rq", "q g"], {"q": "quartz_rod", "i": IRON, "r": "strengthened_catalyst", "g": GOLD}),
    # 2106 destination clearer
    ("shaped", "alchemic_cleanser", 1, ["qcq", "c c", "qcq"], {"q": "quartz_rod", "c": "simple_catalyst"}),
    # 2108 calcinator
    ("shaped", "alchemic_calcinator", 1, ["pgp", "gsg", "ccc"],
     {"p": "cracked_runic_plate", "g": G, "s": "strengthened_catalyst", "c": COBBLE}),
    # 2112 crystal belljar
        # dropped: vanilla field not confirmed
    # 2116 reagent conduit
    ("shaped", "alchemy_relay", 1, ["isi", "scs", "isi"], {"c": "concentrated_catalyst", "s": STRING, "i": IRON}),
    # 2118 ritual dismantler
    ("shaped", "ritual_dismantler", 1, ["a a", " b "], {"a": "minecraft:redstone_torch", "b": "ritual_diviner"}),
    # 2158-2175 routing focuses (input, output meta 0..4)
    ("shaped", "input_routing_focus", 1, ["sgs", "geg", "sgs"], {"e": "ender_shard", "s": STICK, "g": G}),
    ("shaped", "default_output_routing_focus", 1, ["sgs", "geg", "sgs"], {"e": "ender_shard", "s": STICK, "g": STONE}),
    ("shaped", "output_routing_focus_moditem", 1, ["sgs", "geg", "sgs"], {"e": "ender_shard", "s": STICK, "g": "minecraft:sandstone"}),
    ("shaped", "output_routing_focus_ignore_meta", 1, ["sgs", "geg", "sgs"], {"e": "ender_shard", "s": STICK, "g": DYES}),
    ("shaped", "output_routing_focus_matchnbt", 1, ["sgs", "geg", "sgs"], {"e": "ender_shard", "s": STICK, "g": OBS}),
    ("shaped", "output_routing_focus_global", 1, ["sgs", "geg", "sgs"], {"e": "ender_shard", "s": STICK, "g": STRING}),
    # 2349 incense crucible (2350)
    ("shaped", "incense_crucible", 1, ["i i", "sis", " S "], {"s": "minecraft:stone_slab", "i": IRON, "S": STONE}),
]

# ---- Orb-aware shaped (ShapedBloodOrbRecipe): an orb id in the key becomes its tier tag ----
ORB_SHAPED = [
    # 700 lava crystal (weak)
    ("orb_shaped", "lava_crystal", 1, ["glg", "lbl", "odo"], {"g": G, "l": LAVA_BKT, "b": "weak_blood_orb", "d": DIA, "o": OBS}),
    # 704 water sigil (weak)
    ("orb_shaped", "water_sigil", 1, ["www", "wbw", "wow"], {"w": WATER_BKT, "b": "blank_slate", "o": "weak_blood_orb"}),
    # 711 void sigil (apprentice)
    ("orb_shaped", "void_sigil", 1, ["ese", "ere", "eoe"], {"e": BKT, "r": "reinforced_slate", "o": "apprentice_blood_orb", "s": STRING}),
    # 716 blood rune (weak)
    ("orb_shaped", "blood_rune", 1, ["sss", "ror", "sss"], {"s": STONE, "o": "weak_blood_orb", "r": "blank_slate"}),
    # 720 blood rune meta1 -> id blood_rune_1 (skipped if absent)
    ("orb_shaped", "rune_of_augmented_capacity", 1, ["sbs", "bob", "srs"], {"s": STONE, "o": "magicians_blood_orb", "b": BKT, "r": "imbued_slate"}),
    # 736 blood rune meta2
    ("orb_shaped", "rune_of_dislocation", 1, ["sbs", "bob", "srs"], {"s": STONE, "o": "magicians_blood_orb", "b": WATER_BKT, "r": "imbued_slate"}),
    # 752 blood rune meta3
    ("orb_shaped", "rune_of_the_orb", 1, ["sws", "ror", "sws"], {"s": STONE, "o": "master_blood_orb", "w": "weak_blood_orb", "r": "demonic_slate"}),
    # 768 blood rune meta4
    ("orb_shaped", "rune_of_superior_capacity", 1, ["srs", "beb", "sos"], {"s": OBS, "o": "master_blood_orb", "r": "demonic_slate", "b": BKT, "e": "rune_of_augmented_capacity"}),
    # 786 air sigil
    ("orb_shaped", "air_sigil", 1, ["fgf", "fsf", "fof"], {"f": FEATHER, "g": GHAST, "s": "reinforced_slate", "o": "apprentice_blood_orb"}),
    # 791 mining sigil
    ("orb_shaped", "sigil_of_the_fast_miner", 1, ["sps", "hra", "sos"],
     {"o": "apprentice_blood_orb", "s": STONE, "p": "minecraft:iron_pickaxe", "h": "minecraft:iron_shovel", "a": "minecraft:iron_axe", "r": "reinforced_slate"}),
    # 811 rune of sacrifice
    ("orb_shaped", "rune_of_sacrifice", 1, ["srs", "gog", "srs"], {"s": STONE, "g": GOLD, "o": "apprentice_blood_orb", "r": "reinforced_slate"}),
    # 816 rune of self sacrifice
    ("orb_shaped", "rune_of_self_sacrifice", 1, ["srs", "gog", "srs"], {"s": STONE, "g": GLOWD, "o": "apprentice_blood_orb", "r": "reinforced_slate"}),
    # 821 divination sigil
    ("orb_shaped", "divination_sigil", 1, ["ggg", "gsg", "gog"], {"g": G, "s": "blank_slate", "o": "weak_blood_orb"}),
    # 840 ritual stone x4
    ("orb_shaped", "ritual_stone", 4, ["srs", "ror", "srs"], {"s": OBS, "o": "apprentice_blood_orb", "r": "reinforced_slate"}),
    # 843 master ritual stone
    ("orb_shaped", "master_ritual_stone", 1, ["brb", "ror", "brb"], {"b": OBS, "o": "magicians_blood_orb", "r": "ritual_stone"}),
    # 846 imperfect ritual stone
    ("orb_shaped", "imperfect_ritual_stone", 1, ["bsb", "sos", "bsb"], {"s": STONE, "b": OBS, "o": "weak_blood_orb"}),
    # 849 elemental affinity
    ("orb_shaped", "sigil_of_elemental_affinity", 1, ["oao", "wsl", "oro"],
     {"o": OBS, "a": "air_sigil", "w": "water_sigil", "l": "lava_sigil", "r": "magicians_blood_orb", "s": "imbued_slate"}),
    # 869 sigil of holding
    ("orb_shaped", "sigil_of_holding", 1, ["asa", "srs", "aoa"], {"a": "blank_slate", "s": STONE, "r": "imbued_slate", "o": "magicians_blood_orb"}),
    # 875 armour forge
    ("orb_shaped", "soul_armour_forge", 1, ["sfs", "fof", "sfs"], {"f": "filled_socket", "s": STONE, "o": "magicians_blood_orb"}),
    # 880 growth sigil (id growth_sigil absent -> skipped)
    ("orb_shaped", "sigil_of_the_green_grove", 1, ["srs", "rer", "sos"], {"s": SAPLING, "r": REED, "o": "apprentice_blood_orb", "e": "reinforced_slate"}),
    # 885 hom heart
    ("orb_shaped", "spell_table", 1, ["www", "srs", "sos"], {"w": RWOOL, "s": STONE, "r": "blood_rune", "o": "apprentice_blood_orb"}),
    # 917 alchemic chemistry set (writing table): ' s ' cell is a vanilla id not resolved -> skipped
    # 930 sigil of haste
        # dropped: vanilla field not confirmed
    # 948 sigil of wind: output id not in mod, skipped
    # 983 sigil of the phantom bridge
        # dropped: vanilla field not confirmed
    # 1036 sigil of magnetism
    ("orb_shaped", "sigil_of_magnetism", 1, ["bgb", "gsg", "bob"],
     {"b": IRONB, "g": GOLD, "s": "imbued_slate", "o": "magicians_blood_orb"}),
    # 1052 energy bazooka
    ("orb_shaped", "energy_bazooka", 1, ["Ocd", "cb ", "d w"],
     {"O": "archmages_blood_orb", "c": "crepitous", "b": "energy_blaster", "d": DIA, "w": "weak_blood_shard"}),
    # 1070 blood lamp sigil
    ("orb_shaped", "sigil_of_the_blood_lamp", 1, ["btb", "sss", "bob"],
     {"o": "magicians_blood_orb", "b": GLOWB, "t": "minecraft:torch", "s": "imbued_slate"}),
    # 1676-1800 cores (ORB tier per orb id)
        # dropped: vanilla field grid not confirmed
    ("orb_shaped", "self_core", 1, ["sbs", "ncn", "sos"],
     {"c": "empty_core", "s": "sanctus", "b": "weak_blood_shard", "o": "magicians_blood_orb", "n": GLOWD}),
        # dropped: vanilla field grid not confirmed
    ("orb_shaped", "tool_core", 1, ["sbs", "ncn", "sos"],
     {"c": "empty_core", "s": "terrae", "b": "weak_blood_shard", "o": "magicians_blood_orb", "n": OBS}),
    ("orb_shaped", "fire_core", 1, ["mdm", "scs", "mom"],
     {"m": "incendium", "c": "empty_core", "o": "magicians_blood_orb", "d": DIA, "s": "weak_blood_shard"}),
    ("orb_shaped", "icy_core", 1, ["mdm", "scs", "mom"],
     {"m": "crystallos", "c": "empty_core", "o": "magicians_blood_orb", "d": DIA, "s": "weak_blood_shard"}),
    ("orb_shaped", "gusty_core", 1, ["mdm", "scs", "mom"],
     {"m": "aether", "c": "empty_core", "o": "magicians_blood_orb", "d": DIA, "s": "weak_blood_shard"}),
    ("orb_shaped", "earthen_core", 1, ["mdm", "scs", "mom"],
     {"m": "terrae", "c": "empty_core", "o": "magicians_blood_orb", "d": DIA, "s": "weak_blood_shard"}),
    ("orb_shaped", "unattuned_core", 1, ["msm", "geg", "mom"],
     {"m": "strengthened_catalyst", "e": "empty_core", "o": "magicians_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
    ("orb_shaped", "offensive_core", 1, ["msm", "geg", "mom"],
     {"m": "offensa", "e": "empty_core", "o": "magicians_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
    ("orb_shaped", "defensive_core", 1, ["msm", "geg", "mom"],
     {"m": "praesidium", "e": "empty_core", "o": "magicians_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
    ("orb_shaped", "environmental_core", 1, ["msm", "geg", "mom"],
     {"m": "orbis_terrae", "e": "empty_core", "o": "magicians_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
    ("orb_shaped", "power_core", 1, ["msm", "geg", "mom"],
     {"m": "virtus", "e": "empty_core", "o": "master_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
    ("orb_shaped", "reduction_core", 1, ["msm", "geg", "mom"],
     {"m": "reductus", "e": "empty_core", "o": "master_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
    ("orb_shaped", "potency_core", 1, ["msm", "geg", "mom"],
     {"m": "potentia", "e": "empty_core", "o": "master_blood_orb", "s": "weak_blood_shard", "g": GOLD}),
        # dropped: vanilla field not confirmed
    ("orb_shaped", "rune_of_acceleration", 1, ["bsb", "grg", "bob"],
     {"s": "ethereal_slate", "o": "archmages_blood_orb", "r": "speed_rune", "b": BKT, "g": GOLD}),
        # dropped: vanilla field not confirmed
    ("orb_shaped", "sigil_of_supression", 1, ["wtl", "wvl", "wol"],
     {"v": "void_sigil", "t": "teleposer", "o": "master_blood_orb", "l": LAVA_BKT, "w": WATER_BKT}),
    ("orb_shaped", "sigil_of_ender_severance", 1, ["ptp", "ese", "pop"],
     {"s": "demonic_slate", "t": "weak_blood_shard", "o": "master_blood_orb", "e": "minecraft:ender_eye", "p": "minecraft:ender_pearl"}),
]

# Java AlchemicalWizardry.load rows the first pass skipped (field name differs from the id); unresolved vanilla fields are left out.
SHAPED += [
    # 697 sacrificial dagger
    ("shaped", "sacrificial_knife", 1, ["ggg", " dg", "i g"], {"g": G, "d": GOLD, "i": IRON}),
    # 1086 key of diablo
    ("shaped", "key_of_binding", 1, [" gw", "gdg", "wg "], {"g": GOLD, "d": DIA, "w": "weak_blood_shard"}),
    # 2112 crystal belljar: planks meta is any (craftingConstant), so the planks tag
    ("shaped", "crystal_belljar", 1, ["GGG", "GcG", "www"], {"G": G, "c": "concentrated_catalyst", "w": "#minecraft:planks"}),
    # 1980 spell paradigm meta 0
    ("shaped", "particle_generator", 1, ["gb ", "pcw", "gb "],
     {"p": "paradigm_plate", "c": "projectile_core", "g": GOLD, "b": "stone_brace", "w": "output_spell_cable"}),
]
ORB_SHAPED += [
    # 820 seer sigil
    ("orb_shaped", "sigil_of_sight", 1, ["gbg", "gsg", "gog"],
     {"g": G, "b": "bucket_of_life", "s": "divination_sigil", "o": "apprentice_blood_orb"}),
    # 947 sigil of wind
    ("orb_shaped", "sigil_of_the_whirlwind", 1, ["faf", "grg", "fof"],
     {"f": FEATHER, "g": GHAST, "a": "air_sigil", "o": "master_blood_orb", "r": "demonic_slate"}),
    # 1949 compression sigil
    ("orb_shaped", "sigil_of_compression", 1, ["pop", "csc", "obo"],
     {"p": "minecraft:piston", "o": OBS, "c": "minecraft:crafting_table", "s": "demonic_slate", "b": "master_blood_orb"}),
]

# Second pass (Java 929-998, 1980-1997, 889-913): fields confirmed by another use in the mod; see the inbox report for the rest.
SHAPED += [
    # 1987-1996 spell paradigm metas 1-3
    ("shaped", "self_augmentator", 1, ["gb ", "pcw", "gb "],
     {"p": "paradigm_plate", "c": "self_core", "g": GOLD, "b": "stone_brace", "w": "output_spell_cable"}),
    ("shaped", "melee_aggregator", 1, ["gb ", "pcw", "gb "],
     {"p": "paradigm_plate", "c": "melee_core", "g": GOLD, "b": "stone_brace", "w": "output_spell_cable"}),
    ("shaped", "tool_forger", 1, ["gb ", "pcw", "gb "],
     {"p": "paradigm_plate", "c": "tool_core", "g": GOLD, "b": "stone_brace", "w": "output_spell_cable"}),
]
ORB_SHAPED += [
    # 929 sigil of haste (field_151106_aX = cookie, confirmed by cratedCookie)
    ("orb_shaped", "sigil_of_haste", 1, ["csc", "sts", "ror"],
     {"c": "minecraft:cookie", "s": SUGAR, "t": "demonic_slate", "r": OBS, "o": "master_blood_orb"}),
    # 982 sigil of the phantom bridge (field_150425_aM = soul sand, confirmed by soulSandStack)
    ("orb_shaped", "sigil_of_the_phantom_bridge", 1, ["nnn", "nsn", "ror"],
     {"n": STONE, "r": "minecraft:soul_sand", "s": "imbued_slate", "o": "magicians_blood_orb"}),
]
# Third pass: vanilla fields settled by the 1.7.10 Items registration order (coordinator): 151067_bt brewing stand, 151013_M golden hoe,
# 151059_bz fire charge, 151032_g arrow, 151027_R leather chestplate, 151078_bh rotten flesh.
SHAPED += [
    # 1668-ish blood letter's pack (Java 1088): f = flint 151145_ak
    ("shaped", "blood_letters_pack", 1, ["gbg", "flf", "gsg"],
     {"g": G, "b": BKT, "f": "minecraft:flint", "l": "minecraft:leather_chestplate", "s": "blank_slate"}),
]
ORB_SHAPED += [
    # 916 writing table
    ("orb_shaped", "alchemic_chemistry_set", 1, [" s ", "ror"],
     {"s": "minecraft:brewing_stand", "r": OBS, "o": "weak_blood_orb"}),
    # 1915 harvest goddess sigil
    ("orb_shaped", "harvest_goddess_sigil", 1, ["mgm", "gsg", "mom"],
     {"m": "minecraft:dirt", "g": "minecraft:golden_hoe", "s": "ethereal_slate", "o": "archmages_blood_orb"}),
    # 1712 melee core
    ("orb_shaped", "melee_core", 1, ["sbs", "ncn", "sos"],
     {"s": "incendium", "b": "weak_blood_shard", "n": "minecraft:fire_charge", "c": "empty_core", "o": "magicians_blood_orb"}),
    # 1676 projectile core
    ("orb_shaped", "projectile_core", 1, ["mbm", "aca", "mom"],
     {"m": "magicales", "b": "weak_blood_shard", "a": "minecraft:arrow", "c": "empty_core", "o": "magicians_blood_orb"}),
]

# Plain shaped rows the first passes left out (Java line after each).
SHAPED += [
    ("shaped", "lava_sigil", 1, ["lml", "lbl", "lcl"], {"l": LAVA_BKT, "m": MAGMA, "b": "blank_slate", "c": "lava_crystal"}),  # 706
    ("shaped", "crucible_of_fire", 1, ["bgb", "ico", "bgb"], {"c": "fire_core", "b": "stone_brace", "g": GOLD, "i": "input_spell_cable", "o": "output_spell_cable"}),  # 1998
    ("shaped", "ice_maker", 1, ["bgb", "ico", "bgb"], {"c": "icy_core", "b": "stone_brace", "g": GOLD, "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2002
    ("shaped", "wind_generator", 1, ["bgb", "ico", "bgb"], {"c": "gusty_core", "b": "stone_brace", "g": GOLD, "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2006
    ("shaped", "earth_former", 1, ["bgb", "ico", "bgb"], {"c": "earthen_core", "b": "stone_brace", "g": GOLD, "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2010
    ("shaped", "default_spell_modifier", 1, ["bgb", "ico", "bgb"], {"c": "unattuned_core", "i": "input_spell_cable", "o": "output_spell_cable", "b": "stone_brace", "g": IRON}),  # 2014
    ("shaped", "offensive_spell_modifier", 1, ["bgb", "ico", "bgb"], {"c": "offensive_core", "i": "input_spell_cable", "o": "output_spell_cable", "b": "stone_brace", "g": IRON}),  # 2018
    ("shaped", "defensive_spell_modifier", 1, ["bgb", "ico", "bgb"], {"c": "defensive_core", "i": "input_spell_cable", "o": "output_spell_cable", "b": "stone_brace", "g": IRON}),  # 2022
    ("shaped", "environmental_spell_modifier", 1, ["bgb", "ico", "bgb"], {"c": "environmental_core", "i": "input_spell_cable", "o": "output_spell_cable", "b": "stone_brace", "g": IRON}),  # 2026
    ("shaped", "unstable_spell_empowerer", 1, ["bpb", "ico", "bpb"], {"c": "power_core", "b": "wooden_brace", "p": "cracked_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2030
    ("shaped", "standard_spell_empowerer", 1, ["bpb", "ico", "bpb"], {"c": "power_core", "b": "stone_brace", "p": "runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2034
    ("shaped", "reinforced_spell_empowerer", 1, ["bpb", "ico", "bpb"], {"c": "power_core", "b": "obsidian_brace", "p": "imbued_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2038
    ("shaped", "imbued_spell_empowerer", 1, ["bpb", "ico", "bpb"], {"c": "power_core", "b": "living_brace", "p": "soul_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2044
    ("shaped", "unstable_spell_dampener", 1, ["bpb", "ico", "bpb"], {"c": "reduction_core", "b": "wooden_brace", "p": "cracked_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2048
    ("shaped", "standard_spell_dampener", 1, ["bpb", "ico", "bpb"], {"c": "reduction_core", "b": "stone_brace", "p": "runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2052
    ("shaped", "reinforced_spell_dampener", 1, ["bpb", "ico", "bpb"], {"c": "reduction_core", "b": "obsidian_brace", "p": "imbued_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2056
    ("shaped", "imbued_spell_dampener", 1, ["bpb", "ico", "bpb"], {"c": "reduction_core", "b": "living_brace", "p": "soul_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2062
    ("shaped", "unstable_spell_augmentor", 1, ["bpb", "ico", "bpb"], {"c": "potency_core", "b": "wooden_brace", "p": "cracked_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2066
    ("shaped", "standard_spell_augmentor", 1, ["bpb", "ico", "bpb"], {"c": "potency_core", "b": "stone_brace", "p": "runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2072
    ("shaped", "reinforced_spell_augmentor", 1, ["bpb", "ico", "bpb"], {"c": "potency_core", "b": "obsidian_brace", "p": "imbued_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2076
    ("shaped", "imbued_spell_augmentor", 1, ["bpb", "ico", "bpb"], {"c": "potency_core", "b": "living_brace", "p": "soul_runic_plate", "i": "input_spell_cable", "o": "output_spell_cable"}),  # 2082
    ("shaped", "stability_glyph", 1, ["1s1", "grg", "bob"], {"1": "crepitous", "s": "magicales", "g": "ethereal_slate", "r": "blood_rune", "o": "transcendent_blood_orb", "b": "praesidium"}),  # 2177
    ("shaped", "glyph_of_the_adept_enchanter", 1, ["1s1", "grg", "bob"], {"1": "offensa", "s": "life_shard", "g": "ethereal_slate", "r": "blood_rune", "o": "transcendent_blood_orb", "b": "magicales"}),  # 2197
    ("shaped", "glyph_of_arcane_potential", 1, ["1s1", "grg", "bob"], {"1": "virtus", "s": "soul_shard", "g": "ethereal_slate", "r": "blood_rune", "o": "transcendent_blood_orb", "b": "magicales"}),  # 2217
]

SHAPELESS = [
    ("shapeless", "large_bloodstone_brick", 32, ["weak_blood_shard", STONE]),
    ("shapeless", "ender_shard", 8, ["weak_blood_shard", "minecraft:ender_pearl"]),
    ("shapeless", "potion_flask", 1, ["potion_flask", "minecraft:glass_bottle", REDD, GLOWD]),
    ("shapeless", "reinforced_teleposition_focus", 1, ["enhanced_teleposition_focus", "weak_blood_shard"]),
    ("shapeless", "demonic_teleposition_focus", 1, ["reinforced_teleposition_focus", "demon_blood_shard"]),
    ("shapeless", "minecraft:bone_meal", 5, ["fractured_bone"]),
    ("shapeless", "weak_blood_shard", 5, ["master_blood_orb", "weak_blood_shard", "imbued_slate"]),
]

# 889-914 heads from a wither skeleton skull (skull metadata 1): zombie (2), skeleton (0), creeper (4)
SHAPELESS += [
    ("shapeless", "minecraft:zombie_head", 1, ["minecraft:wither_skeleton_skull", "minecraft:rotten_flesh", IRON, "minecraft:leather"]),
    ("shapeless", "minecraft:skeleton_skull", 1, ["minecraft:wither_skeleton_skull", "minecraft:bow", "minecraft:arrow", "minecraft:bone"]),
    ("shapeless", "minecraft:creeper_head", 1, ["minecraft:wither_skeleton_skull", GUNPOWDER, "minecraft:dirt", "minecraft:sand"]),
]

# The incense (ItemIncense.registerIncenseRecipes): ash from logs and charcoal, the others from ash, dyes and an orb.
LEAVES = ["minecraft:%s_leaves" % w for w in ("oak", "spruce", "birch", "jungle")]
SHAPED.append(("shaped", "wood_ash", 1, ["WWW", "WCW", "WWW"], {"W": LOGS, "C": "minecraft:charcoal"}))
SHAPELESS += [
    ("shapeless", "byrrus", 1, ["wood_ash", "#c:dyes/red", "#c:dyes/red", REDD, LEAVES, LEAVES, "apprentice_blood_orb"]),
    ("shapeless", "livens", 1, ["wood_ash", "#c:dyes/blue", "#c:dyes/blue", GOLDNUG, GOLDNUG, GLOWD, STRING, STRING, "magicians_blood_orb"]),
    ("shapeless", "viridis", 1, ["wood_ash", "#c:dyes/green", "#c:dyes/green", "minecraft:soul_sand", GUNPOWDER,
                                 "minecraft:fermented_spider_eye", "master_blood_orb"]),
    ("shapeless", "purpura", 1, ["wood_ash", "#c:dyes/purple", "#c:dyes/purple", "minecraft:quartz", "minecraft:nether_wart",
                                 "minecraft:blaze_powder", "fractured_bone", GOLDNUG, "archmages_blood_orb"]),
]

def exists(pid):
    if not pid.startswith("blood_magic:"):
        return True  # vanilla ids and tags are not checked here
    name = pid.split(":")[-1]
    return name in FLUID_ITEMS or any(os.path.isfile(os.path.join(d, name + ".json")) for d in ITEM_DIRS)

def ingredient(v):
    """A table value as recipe JSON: an orb is its tier tag, a list or a component ingredient stays as it is."""
    if not isinstance(v, str):
        return v
    if v in ORB_TIER:
        return "#blood_magic:orbs/tier_%d" % ORB_TIER[v]
    return qualify(v)

def qualify(v):
    if v.startswith("#") or ":" in v:
        return v
    return "blood_magic:" + v

def main():
    """Rows: (kind, output, count, pattern, key[, file name, result components]) or (shapeless, output, count, ingredients)."""
    os.makedirs(OUT, exist_ok=True)
    files, skipped = {}, []
    for kind, out, n, *rest in SHAPED + ORB_SHAPED + SHAPELESS:
        fname = out.split(":")[-1]
        result = {"count": n, "id": qualify(out)}
        if kind == "shapeless":
            used = [ingredient(v) for v in rest[0]]
            body = {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": used, "result": result}
        else:
            # A plain row's orb is one exact stack (the transcendent orb of the glyphs), not a tier.
            key = {ch: ingredient(v) if kind == "orb_shaped" or not isinstance(v, str) else qualify(v) for ch, v in rest[1].items()}
            used = list(key.values())
            body = {"type": "minecraft:crafting_shaped", "category": "misc", "key": key, "pattern": rest[0], "result": result}
            if len(rest) > 2:
                fname, result["components"] = rest[2:]
        ids = [result["id"]] + [v if isinstance(v, str) else v["items"] for v in used if not isinstance(v, list)]
        missing = [v for v in ids if not exists(v)]
        if missing:
            skipped.append((fname, "missing id " + ",".join(missing)))
            continue
        assert fname not in files, fname
        files[fname] = body
    # Whole-file replace, and only of changed files: a running game may be reading the folder.
    for fname, body in files.items():
        path = os.path.join(OUT, fname + ".json")
        if os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                if json.load(f) == body:
                    continue
        with open(path + ".tmp", "w", encoding="utf-8") as f:
            json.dump(body, f, indent=2)
            f.write("\n")
        os.replace(path + ".tmp", path)
        print("wrote", fname)
    for f in os.listdir(OUT):
        if f.endswith(".json") and f[:-5] not in files:
            os.remove(os.path.join(OUT, f))
            print("removed", f)
    print("recipes", len(files))
    for s in skipped:
        print("skipped", s[0], "-", s[1])

if __name__ == "__main__":
    main()
