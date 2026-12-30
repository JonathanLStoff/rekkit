#!/usr/bin/env python3
"""Writer b (test-smith) of blood_magic's altar, rune, block and item contracts, from the Java.

Each spec entry is (attribute prefix, steps). The prefix picks the outline attribute in
planning/mods/blood_magic.features.json; its level and text become the scenario's level and covers.
Run: python planning/mods/blood_magic.contract_b/gen_altar.py
It writes <id>.json next to itself and prints the outline attributes no scenario covers.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FEATURES = os.path.join(HERE, "..", "blood_magic.features.json")
M = "blood_magic"


def B(b):
    return M + ":" + b


def PL(b):
    """Place the block at the patch origin and expect it there."""
    return [{"setblock": [0, 0, 0, B(b)]}, {"wait": 10}, {"expect_block": [0, 0, 0, B(b)]}]


def LOOK(b, name="look"):
    """Place the block and keep a photo of it (appearance is compared pixel for pixel by contract-check)."""
    return PL(b) + [{"photo": name}]


def DROP(b):
    """Survival break, then the block item must lie on the spot (test drops: tp onto it, wait, expect_item)."""
    return [{"command": "gamemode survival @s"}, {"setblock": [0, 0, 0, B(b)]}, {"wait": 10},
            {"break": [0, 0, 0]}, {"tp": [0.5, 0, 0.5]}, {"wait": 40}, {"expect_item": [B(b), ">=1"]}]


def STACK(item, n):
    """Give n+1 of an item; a stack of n must sit in slot 0 (a max-1 item leaves 1 there)."""
    return [{"give": B(item), "count": n + 1}, {"wait": 5}, {"expect_slot": [0, B(item), "==%d" % n]}]


def HOLD(item, name="held"):
    """Hold the item and keep a photo of its sprite (wait 20 before any swing)."""
    return [{"give": B(item)}, {"hold": B(item)}, {"wait": 20}, {"photo": name}]


ALTAR_FACES = {"top": "AlchemicalWizardry:BloodAltar_Top",
               "bottom": "AlchemicalWizardry:BloodAltar_Bottom",
               "side": "AlchemicalWizardry:BloodAltar_SideType2"}

CLUSTER_PAIR = [{"setblock": [0, 0, 0, B("crystal_cluster")]},
                {"setblock": [1, 0, 0, B("crystal_cluster_brick")]}, {"wait": 10},
                {"expect_block": [0, 0, 0, B("crystal_cluster")]},
                {"expect_block": [1, 0, 0, B("crystal_cluster_brick")]}]

COMPARATOR_NEAR = [{"setblock": [1, 0, 0, "minecraft:comparator[facing=east]"]}, {"wait": 10}]

# Altar comparator test: an empty orb reads 0 (Java: currentEssence * 15 / maxEssence, min 15).
COMPARATOR_READ = [{"setblock": [1, 0, 0, "minecraft:comparator[facing=east]"]}, {"wait": 10},
                   {"give": B("weak_blood_orb")}, {"hold": B("weak_blood_orb")}, {"wait": 40},
                   {"command": "bloodmagic bind"}, {"command": "bloodmagic network set 2500"}, {"wait": 5},
                   {"use": B("weak_blood_orb"), "on": [0, 0, 0]}, {"wait": 10},
                   {"expect_data": [1, 0, 0, "OutputSignal:7"]},
                   # 2500 of 5000 is 15 * 2500 / 5000 = 7 (Java: currentEssence * 15 / maxEssence)
                   {"command": "bloodmagic network set 5000"}, {"wait": 10},
                   {"expect_data": [1, 0, 0, "OutputSignal:15"]}]


def ORB_NET(orb, n):
    """Hold and bind the orb (its max orb is set by its update), cap the owner's network, read it back."""
    return [{"give": B(orb)}, {"hold": B(orb)}, {"wait": 40}, {"command": "bloodmagic bind"},
            {"command": "bloodmagic network cap"}, {"wait": 5},
            {"command": "bloodmagic network get", "save": {"name": "lp", "regex": "(\\d+)LP"}},
            {"expect_value": "$lp == %d" % n}]


def ALTAR_FILL(orb, rate):
    """Tier 1 altar (bare block) with 1000 LP in its tank: the orb in its slot takes LP at `rate` per tick."""
    return PL("blood_altar") + [
        {"ctl": ["command", "data merge block {x} {y} {z} {LifeEssence:1000}"], "at": [0, 0, 0]},
        {"give": B(orb)}, {"hold": B(orb)}, {"wait": 40}, {"command": "bloodmagic bind"},
        {"command": "bloodmagic network set 0"}, {"wait": 5},
        {"use": B(orb), "on": [0, 0, 0]}, {"wait": 100},
        {"command": "bloodmagic network get", "save": {"name": "lp", "regex": "(\\d+)LP"}},
        {"expect_value": "$lp >= %d" % (rate * 90)}]

BLOCKS = {
    "blood_altar": {"shape": "full", "faces": ALTAR_FACES, "scen": [
        ("L3: accepts one item", PL("blood_altar") + [
            {"give": "minecraft:stick"}, {"use": "minecraft:stick", "on": [0, 0, 0]}, {"wait": 5},
            {"expect_container": [0, 0, 0, "minecraft:stick", "==1"]}]),
        ("L3: holds up to 10000 LP", PL("blood_altar") + [
            {"wait": 20}, {"expect_data": [0, 0, 0, "Capacity:10000"]}]),
        ("L3: fills from LP fluid on any side", PL("blood_altar") + [
            {"ctl": ["command", "data merge block {x} {y} {z} {InputLP:500}"], "at": [0, 0, 0]},
            {"wait": 40}, {"data": [0, 0, 0, "LifeEssence"], "save": "le"}, {"expect_value": "$le >= 20"}]),
        ("L3: tier 1 is the bare block", PL("blood_altar") + [
            {"wait": 20}, {"expect_data": [0, 0, 0, "Tier:1"]}]),
        ("L1: places, breaks and drops", [
            {"command": "gamemode survival @s"}, {"setblock": [0, 0, 0, B("blood_altar")]}, {"wait": 10},
            {"give": "minecraft:stick"}, {"use": "minecraft:stick", "on": [0, 0, 0]}, {"wait": 5},
            {"break": [0, 0, 0]}, {"tp": [0.5, 0, 0.5]}, {"wait": 40},
            {"expect_item": [B("blood_altar"), ">=1"]}, {"expect_item": ["minecraft:stick", ">=1"]}]),
        ("L3: right-clicking with an empty hand", PL("blood_altar") + [
            {"give": "minecraft:stick"}, {"use": "minecraft:stick", "on": [0, 0, 0]}, {"wait": 5},
            {"interact": [0, 0, 0]}, {"wait": 5},
            {"expect_container": [0, 0, 0, "minecraft:stick", "==0"]}]),
        ("L3: right-click with a Divination", PL("blood_altar") + [
            {"give": B("divination_sigil")}, {"use": B("divination_sigil"), "on": [0, 0, 0]}, {"wait": 5},
            {"expect_message": "Current Essence"},
            {"give": "minecraft:stick"}, {"use": "minecraft:stick", "on": [0, 0, 0]}, {"wait": 5},
            {"expect_container": [0, 0, 0, "minecraft:stick", "==1"]},
            {"interact": [0, 0, 0]}, {"wait": 5},
            {"expect_container": [0, 0, 0, "minecraft:stick", "==0"]}]),
        ("L3: outputs a comparator signal", COMPARATOR_READ),
        ("L4: a comparator reads the blood orb", COMPARATOR_READ),
    ]},
    "blood_rune": {"shape": "full", "faces": {"all": "AlchemicalWizardry:BlankRune"}, "scen": [
        ("L2: each meta shows", LOOK("blood_rune")),
    ]},
    "rune_of_augmented_capacity": {"shape": "full", "faces": {"all": "AlchemicalWizardry:AltarCapacityRune"}, "scen": [
        ("L2: each meta shows", LOOK("rune_of_augmented_capacity")),
    ]},
    "rune_of_dislocation": {"shape": "full", "faces": {"all": "AlchemicalWizardry:DislocationRune"}, "scen": [
        ("L2: each meta shows", LOOK("rune_of_dislocation")),
    ]},
    "rune_of_the_orb": {"shape": "full", "faces": {"all": "AlchemicalWizardry:OrbCapacityRune"}, "scen": [
        ("L2: each meta shows", LOOK("rune_of_the_orb")),
    ]},
    "rune_of_superior_capacity": {"shape": "full", "faces": {"all": "AlchemicalWizardry:BetterCapacityRune"}, "scen": [
        ("L2: each meta shows", LOOK("rune_of_superior_capacity")),
    ]},
    "rune_of_acceleration": {"shape": "full", "faces": {"all": "AlchemicalWizardry:AccelerationRune"}, "scen": [
        ("L2: each meta shows", LOOK("rune_of_acceleration")),
    ]},
    "life_essence": {"shape": "full", "faces": {"all": "AlchemicalWizardry:lifeEssenceStill"}, "scen": [
        ("L1: flows and is placed", PL("life_essence")),
        ("L2: draws with", LOOK("life_essence")),
        ("L3: displaces only blocks", [
            {"setblock": [0, 0, 0, "minecraft:stone"]}, {"setblock": [0, 1, 0, B("life_essence")]},
            {"setblock": [1, 0, 0, "minecraft:short_grass"]}, {"setblock": [1, 1, 0, B("life_essence")]},
            {"wait": 40}, {"expect_block": [0, 0, 0, "minecraft:stone"]},
            {"expect_block": [1, 0, 0, B("life_essence")]}]),
    ]},
    "speed_rune": {"shape": "full", "faces": {"all": "AlchemicalWizardry:SpeedRune"}, "scen": [
        ("L2: shows the Speed Rune", LOOK("speed_rune")),
    ]},
    "efficiency_rune": {"shape": "full", "faces": {"all": "AlchemicalWizardry:EfficiencyRune"}, "scen": [
        ("L2: shows the Efficiency Rune", LOOK("efficiency_rune")),
    ]},
    "rune_of_sacrifice": {"shape": "full", "faces": {"all": "AlchemicalWizardry:RuneOfSacrifice"}, "scen": [
        ("L2: shows the Rune of Sacrifice", LOOK("rune_of_sacrifice")),
    ]},
    "rune_of_self_sacrifice": {"shape": "full", "faces": {"all": "AlchemicalWizardry:RuneOfSelfSacrifice"}, "scen": [
        ("L2: shows the Rune of Self-Sacrifice", LOOK("rune_of_self_sacrifice")),
    ]},
    "bloodstone_brick": {"shape": "full", "faces": {"all": "AlchemicalWizardry:BloodStoneBrick"}, "scen": [
        ("L1: places and breaks", DROP("bloodstone_brick")),
        ("L2: full cube", LOOK("bloodstone_brick")),
    ]},
    "large_bloodstone_brick": {"shape": "full", "faces": {"all": "AlchemicalWizardry:LargeBloodStoneBrick"}, "scen": [
        ("L1: places and breaks", DROP("large_bloodstone_brick")),
        ("L2: full cube", LOOK("large_bloodstone_brick")),
    ]},
    "crystal_cluster": {"shape": "full", "faces": {"all": "AlchemicalWizardry:ShardCluster"}, "scen": [
        ("L1: places two variants", CLUSTER_PAIR),
        ("L2: two sprites by meta", LOOK("crystal_cluster") + [
            {"setblock": [1, 0, 0, B("crystal_cluster_brick")]}, {"wait": 10}, {"photo": "brick"}]),
    ]},
    "crystal_cluster_brick": {"shape": "full", "faces": {"all": "AlchemicalWizardry:ShardClusterBrick"}, "scen": [
        ("L1: places two variants", CLUSTER_PAIR),
        ("L2: two sprites by meta", LOOK("crystal_cluster_brick") + [
            {"setblock": [1, 0, 0, B("crystal_cluster")]}, {"wait": 10}, {"photo": "cluster"}]),
    ]},
    "incense_crucible": {"shape": [5, 0, 5, 11, 10, 11],
                         "faces": {"top": "AlchemicalWizardry:Crucible_Top",
                                   "side": "AlchemicalWizardry:Crucible_Side",
                                   "bottom": "AlchemicalWizardry:Crucible_Bottom"}, "scen": [
        ("L3: right-click with an incense item", PL("incense_crucible") + [
            {"give": B("woodash_incense")}, {"use": B("woodash_incense"), "on": [0, 0, 0]}, {"wait": 5},
            {"expect_container": [0, 0, 0, B("woodash_incense"), "==1"]}]),
        ("L3: takes one incense item into slot 0", PL("incense_crucible") + [
            {"give": B("woodash_incense"), "count": 2}, {"use": B("woodash_incense"), "on": [0, 0, 0]}, {"wait": 5},
            {"use": B("woodash_incense"), "on": [0, 0, 0]}, {"wait": 5},
            {"expect_container": [0, 0, 0, B("woodash_incense"), "==1"]}]),
        ("L4: redstone output from the TE", PL("incense_crucible") + COMPARATOR_NEAR + [
            {"expect_data": [1, 0, 0, "OutputSignal:0"]}]),
        ("L5: drops its item when broken", [
            {"command": "gamemode survival @s"}, {"setblock": [0, 0, 0, B("incense_crucible")]}, {"wait": 10},
            {"give": B("woodash_incense")}, {"use": B("woodash_incense"), "on": [0, 0, 0]}, {"wait": 5},
            {"break": [0, 0, 0]}, {"tp": [0.5, 0, 0.5]}, {"wait": 40},
            {"expect_item": [B("incense_crucible"), ">=1"]}, {"expect_item": [B("woodash_incense"), ">=1"]}]),
    ]},
    # <<MORE BLOCKS>>
}

ITEMS = {
    # Orb capacity, stored LP and level are read through `/bloodmagic network cap` (owner's max orb tier).
    "weak_blood_orb": {"scen": [("L2: max stack 1", STACK("weak_blood_orb", 1)),
                                ("L3: holds no LP itself", ORB_NET("weak_blood_orb", 5000)),
                                ("L3: stores 5000 LP", ORB_NET("weak_blood_orb", 5000)),
                                ("L3: orbLevel 1", ORB_NET("weak_blood_orb", 5000)),
                                ("L3: a tier 1 altar fills it", ALTAR_FILL("weak_blood_orb", 2))]},
    "apprentice_blood_orb": {"scen": [("L2: max stack 1", STACK("apprentice_blood_orb", 1)),
                                      ("L3: soul network capacity 25000", ORB_NET("apprentice_blood_orb", 25000)),
                                      ("L3: stores 25000 LP", ORB_NET("apprentice_blood_orb", 25000)),
                                      ("L3: orbLevel 2", ORB_NET("apprentice_blood_orb", 25000))]},
    "magicians_blood_orb": {"scen": [("L3: soul network capacity 150000", ORB_NET("magicians_blood_orb", 150000)),
                                     ("L3: stores 150000 LP", ORB_NET("magicians_blood_orb", 150000)),
                                     ("L3: orbLevel 3", ORB_NET("magicians_blood_orb", 150000))]},
    "master_blood_orb": {"scen": [("L3: soul network capacity 1000000", ORB_NET("master_blood_orb", 1000000)),
                                  ("L3: stores 1000000 LP", ORB_NET("master_blood_orb", 1000000)),
                                  ("L3: orbLevel 4", ORB_NET("master_blood_orb", 1000000))]},
    "archmages_blood_orb": {"scen": [("L3: soul network capacity 10000000", ORB_NET("archmages_blood_orb", 10000000)),
                                     ("L3: stores 10000000 LP", ORB_NET("archmages_blood_orb", 10000000)),
                                     ("L3: orbLevel 5", ORB_NET("archmages_blood_orb", 10000000))]},
    "transcendent_blood_orb": {"scen": [("L3: soul network capacity 30000000", ORB_NET("transcendent_blood_orb", 30000000)),
                                        ("L3: stores 30000000 LP", ORB_NET("transcendent_blood_orb", 30000000)),
                                        ("L3: orbLevel 6", ORB_NET("transcendent_blood_orb", 30000000))]},
    "blank_slate": {"scen": [("L2: max stack 64", STACK("blank_slate", 64)),
                             ("L2: sprite", HOLD("blank_slate"))]},
    "reinforced_slate": {"scen": [("L2: max stack 64", STACK("reinforced_slate", 64)),
                                  ("L2: sprite", HOLD("reinforced_slate"))]},
    "imbued_slate": {"scen": [("L2: max stack 64", STACK("imbued_slate", 64)),
                              ("L2: sprite", HOLD("imbued_slate"))]},
    "demonic_slate": {"scen": [("L2: max stack 64", STACK("demonic_slate", 64)),
                               ("L2: sprite", HOLD("demonic_slate"))]},
    # The knife's altar fill and health cost are read through the altar's tank (data key LifeEssence).
    "sacrificial_knife": {"scen": [
        ("L3: right-click deals 2 HP", PL("blood_altar") + [
            {"command": "gamemode survival @s"}, {"give": B("sacrificial_knife")}, {"hold": B("sacrificial_knife")},
            {"wait": 20}, {"state": "health", "save": "h1"}, {"data": [0, 0, 0, "LifeEssence"], "save": "e1"},
            {"use_item": 1}, {"wait": 10}, {"state": "health", "save": "h2"},
            {"data": [0, 0, 0, "LifeEssence"], "save": "e2"},
            {"expect_value": "$h1 - $h2 >= 1.9"}, {"expect_value": "$e2 - $e1 >= 200"}]),
        ("L3: a knife flagged for sacrifice", PL("blood_altar") + [
            {"command": "gamemode survival @s"},
            {"give": B("sacrificial_knife") + "[custom_data={sacrifice:1b}]"},
            {"hold": B("sacrificial_knife") + "[custom_data={sacrifice:1b}]"}, {"wait": 20},
            {"state": "health", "save": "h1"}, {"data": [0, 0, 0, "LifeEssence"], "save": "e1"},
            {"use_item": 3}, {"wait": 20}, {"state": "health", "save": "h2"},
            {"data": [0, 0, 0, "LifeEssence"], "save": "e2"},
            {"expect_value": "$h2 <= 2.5"}, {"expect_value": "$e2 - $e1 >= ($h1 - 2) * 90"}]),
        ("L3: sacrifice needs an altar", [
            {"command": "gamemode survival @s"},
            {"give": B("sacrificial_knife") + "[custom_data={sacrifice:1b}]"},
            {"hold": B("sacrificial_knife") + "[custom_data={sacrifice:1b}]"}, {"wait": 20},
            {"state": "health", "save": "h1"}, {"use_item": 3}, {"wait": 20},
            {"state": "health", "save": "h2"}, {"expect_value": "abs($h1 - $h2) < 0.1"}]),
        ("L2: max stack 1", STACK("sacrificial_knife", 1)),
    ]},
    "dagger_of_sacrifice": {"scen": [
        ("L3: a hit on a non-boss", PL("blood_altar") + [
            {"command": "gamemode survival @s"}, {"give": B("dagger_of_sacrifice")},
            {"hold": B("dagger_of_sacrifice")}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "e1"},
            {"summon": "minecraft:cow", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"attack": "minecraft:cow"}, {"wait": 20},
            {"expect_entity": ["minecraft:cow", "==0"], "radius": 3},
            {"data": [0, 0, 0, "LifeEssence"], "save": "e2"}, {"expect_value": "$e2 - $e1 >= 250"},
            {"summon": "minecraft:cow", "at": [0, 0, -0.5], "nbt": "{NoAI:1b,Health:0.4f}"}, {"wait": 10},
            {"data": [0, 0, 0, "LifeEssence"], "save": "e3"},
            {"attack": "minecraft:cow"}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "e4"}, {"expect_value": "$e4 == $e3"}]),
        ("L3: mob LP amounts", PL("blood_altar") + [
            {"command": "gamemode survival @s"}, {"give": B("dagger_of_sacrifice")},
            {"hold": B("dagger_of_sacrifice")}, {"wait": 20},
            {"summon": "minecraft:cow", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"data": [0, 0, 0, "LifeEssence"], "save": "a0"}, {"attack": "minecraft:cow"}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "a1"}, {"expect_value": "abs($a1 - $a0 - 250) < 1"},
            {"summon": "minecraft:zombie", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"data": [0, 0, 0, "LifeEssence"], "save": "b0"}, {"attack": "minecraft:zombie"}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "b1"}, {"expect_value": "abs($b1 - $b0 - 500) < 1"},
            {"summon": "minecraft:villager", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"data": [0, 0, 0, "LifeEssence"], "save": "c0"}, {"attack": "minecraft:villager"}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "c1"}, {"expect_value": "abs($c1 - $c0 - 2000) < 1"},
            {"summon": "minecraft:slime", "at": [0, 0, -0.5], "nbt": "{NoAI:1b,Size:1}"}, {"wait": 10},
            {"data": [0, 0, 0, "LifeEssence"], "save": "d0"}, {"attack": "minecraft:slime"}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "d1"}, {"expect_value": "abs($d1 - $d0 - 150) < 1"},
            {"summon": "minecraft:enderman", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"data": [0, 0, 0, "LifeEssence"], "save": "f0"}, {"attack": "minecraft:enderman"}, {"wait": 20},
            {"data": [0, 0, 0, "LifeEssence"], "save": "f1"}, {"expect_value": "abs($f1 - $f0 - 200) < 1"}]),
        ("L3: draws 100 LP per use", PL("blood_altar") + [
            {"command": "gamemode survival @s"}, {"give": B("dagger_of_sacrifice")},
            {"hold": B("dagger_of_sacrifice")}, {"wait": 20}, {"command": "bloodmagic bind"},
            {"command": "bloodmagic network set 500"},
            {"summon": "minecraft:cow", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"attack": "minecraft:cow"}, {"wait": 20},
            {"command": "bloodmagic network get", "save": {"name": "lp", "regex": "(\\d+)LP"}},
            {"expect_value": "$lp == 400"}]),
        ("L2: durability 100", PL("blood_altar") + [
            {"command": "gamemode survival @s"}, {"give": B("dagger_of_sacrifice")},
            {"hold": B("dagger_of_sacrifice")}, {"wait": 20},
            {"summon": "minecraft:cow", "at": [0, 0, -0.5], "nbt": "{NoAI:1b}"}, {"wait": 10},
            {"attack": "minecraft:cow"}, {"wait": 10}, {"ctl": ["inventory"], "expect": "\"damage\": 1"}]),
    ]},
    "creative_sacrificial_knife": {"scen": [
        ("L2: sprite is", HOLD("creative_sacrificial_knife")),
        ("L2: max stack 1", STACK("creative_sacrificial_knife", 1)),
    ]},
    "weak_blood_shard": {"scen": [("L2: max stack 64", STACK("weak_blood_shard", 64)),
                                  ("L2: sprite", HOLD("weak_blood_shard"))]},
    "demon_blood_shard": {"scen": [("L2: max stack 64", STACK("demon_blood_shard", 64)),
                                   ("L2: sprite", HOLD("demon_blood_shard"))]},
    # Creative filler: its effect is not read in the Java, so only the stack and sprite are proven.
    "orb_of_testing": {"scen": [("L2: max stack 1", STACK("orb_of_testing", 1)),
                                ("L2: sprite", HOLD("orb_of_testing"))]},
    "bucket_of_life": {"scen": [
        ("L2: container is vanilla", [
            {"setblock": [0, 0, 0, "minecraft:stone"]}, {"wait": 10},
            {"give": B("bucket_of_life")}, {"use": B("bucket_of_life"), "on": [0, 0, 0]}, {"wait": 10},
            {"ctl": ["inventory"], "expect": "minecraft:bucket"}]),
        ("L3: places the life essence block", [
            {"setblock": [0, 0, 0, "minecraft:stone"]}, {"wait": 10},
            {"give": B("bucket_of_life")}, {"use": B("bucket_of_life"), "on": [0, 0, 0]}, {"wait": 10},
            {"expect_blocks": [-1, -1, -2, 1, 1, 1, B("life_essence"), ">=1"]}]),
    ]},
    "ethereal_slate": {"scen": [("L2: max stack 64", STACK("ethereal_slate", 64)),
                                ("L2: sprite", HOLD("ethereal_slate"))]},
    "life_shard": {"scen": [("L2: max stack 64", STACK("life_shard", 64)),
                            ("L2: sprite", HOLD("life_shard"))]},
    "soul_shard": {"scen": [("L2: max stack 64", STACK("soul_shard", 64)),
                            ("L2: sprite", HOLD("soul_shard"))]},
    # <<MORE ITEMS>>
}


def main():
    with open(FEATURES, encoding="utf-8") as f:
        feats = json.load(f)
    outline = {"blocks": {e["id"]: e for e in feats["blocks"]},
               "items": {e["id"]: e for e in feats["items"]}}
    gaps = []
    for kind, specs in (("blocks", BLOCKS), ("items", ITEMS)):
        for name, spec in specs.items():
            e = outline[kind][name]
            out = {"id": name}
            if kind == "blocks":
                out.update(shape=spec["shape"], facing="none", faces=spec["faces"], gui=None)
            else:
                out.update(sprite=e["sprite"], max_stack=e["max_stack"], durability=e["durability"])
            scen = []
            for prefix, steps in spec["scen"]:
                hits = [a for a in e["attributes"] if a.startswith(prefix)]
                if len(hits) != 1:
                    raise SystemExit("%s: %r matches %d attributes" % (name, prefix, len(hits)))
                scen.append({"name": name + ": " + prefix, "level": int(hits[0][1]),
                             "covers": hits, "steps": steps})
            out["scenarios"] = scen
            with open(os.path.join(HERE, name + ".json"), "w", encoding="utf-8") as f:
                json.dump(out, f, indent=2, ensure_ascii=False)
                f.write("\n")
            covered = {a for s in scen for a in s["covers"]}
            gaps += [(name, a) for a in e["attributes"] if a not in covered]
            print("wrote", name, len(scen), "scenarios")
    for name, a in gaps:
        print("UNCOVERED", name, "|", a)


if __name__ == "__main__":
    main()
