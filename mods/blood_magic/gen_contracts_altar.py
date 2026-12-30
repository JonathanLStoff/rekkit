#!/usr/bin/env python3
"""Writes planning/mods/blood_magic.contract/<id>.json for the altar-side ids (writer a).

Usage: python mods/blood_magic/gen_contracts_altar.py <batch 1-7>
Batches of six ids in ticket order; each run saves only its batch. A contract that
exists was merged and corrected by hand since: only its tp steps are put on whole
blocks, nothing else in it changes. Covers are
fragments of an attribute's text; the generator expands each to the full text
and fails if a fragment matches zero or several attributes, or the scenario
level differs from the attribute's level (L3: -> 3).
"""
import json
import math
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
OUT = os.path.join(ROOT, "planning", "mods", "blood_magic.contract")
NS = "blood_magic"
AW = "AlchemicalWizardry:"


def sc(name, level, covers, steps):
    return {"name": name, "level": level, "covers": covers, "steps": steps}


def blk(bid, name, java, faces, attrs, scen, shape="full", gui=None, energy=None):
    return {"kind": "block", "id": bid, "name": name, "java": java, "shape": shape, "facing": "none",
            "faces": faces, "gui": gui, "energy": energy, "attributes": attrs, "scenarios": scen}


def itm(iid, name, java, sprite, attrs, scen, max_stack=1, durability=None, use=""):
    return {"kind": "item", "id": iid, "name": name, "java": java, "sprite": sprite,
            "max_stack": max_stack, "durability": durability, "use": use, "attributes": attrs,
            "scenarios": scen}


def pb(bid, covers):
    """Place, break, drop: a player mines it and picks it up."""
    rid = f"{NS}:{bid}"
    return sc(f"{bid} places, breaks and drops itself", 1, covers, [
        {"setblock": [0, 0, 0, rid]}, {"expect_block": [0, 0, 0, rid]},
        {"break": [0, 0, 0]}, {"tp": [0, 1, 0]}, {"wait": 40}, {"expect_item": [rid, ">=1"]}])


def art(bid, covers, drop=True):
    """Placed and then acted on (mined, or removed for a fluid); the art itself is pixel-checked by contract-check."""
    rid = f"{NS}:{bid}"
    acts = ([{"break": [0, 0, 0]}, {"tp": [0, 1, 0]}, {"wait": 40}, {"expect_item": [rid, ">=1"]}] if drop
            else [{"remove": [0, 0, 0]}, {"expect_block": [0, 0, 0, "minecraft:air"]}])
    return sc(f"{bid} is placed with its art", 2, covers,
              [{"setblock": [0, 0, 0, rid]}, {"expect_block": [0, 0, 0, rid]}] + acts)


def slot(iid, n, covers, level=2):
    """Max stack: n given, slot 0 holds the whole stack only if the stack size allows it."""
    rid = f"{NS}:{iid}"
    return sc(f"{iid} holds {n} to a slot", level, covers, [
        {"give": rid, "count": n}, {"wait": 5}, {"expect_slot": [0, rid, f"=={n}"]}])


SLATE_TIP = 'L2: tooltip reads "Infused stone inside of" then "a blood altar"'


def slate_tip(iid, name):
    """The two tooltip lines: the hovered slate is drawn with more than a paper of the same name."""
    hover = [{"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"ctl": ["scroll-at", "141", "187", "1"]}, {"wait": 5}]
    return sc(f"{iid} shows its two tooltip lines, paper of the same name does not", 2, SLATE_TIP, [
        {"command": "gamemode survival"}, {"command": "clear @s"}, {"wait": 10},
        {"command": f'item replace entity @s hotbar.0 with minecraft:paper[item_name="{name}"]'}, *hover,
        {"photo": "name_only"}, {"ctl": ["close"]}, {"wait": 5},
        {"command": f"item replace entity @s hotbar.0 with {NS}:{iid}"}, *hover,
        {"expect_photo": {"name": "slate_lines", "diff_from": "name_only", "region": [0.36, 0.78, 0.62, 0.86],
                          "min_changed": 600}},
        {"ctl": ["close"]}, {"command": "gamemode creative"}])


ENTRIES = [
    blk("blood_altar", "Blood Altar",
        "BlockAltar meta 0 (registry \"Altar\"); TEAltar; TESR draws it, no bounds set",
        {"top": AW + "BloodAltar_Top", "bottom": AW + "BloodAltar_Bottom", "side": AW + "BloodAltar_SideType2"},
        ["L3: accepts one item in its single slot and crafts it into a result when the recipe matches and the altar tier is at least the recipe minimum",
         "L3: tier 1 is the bare block; tiers 2 to 6 need blood runes and glowstone, beacon or crystal as the layout requires",
         "L3: holds up to 10000 LP in its main tank, scaled by altar-capacity and better-capacity runes (buffers 1000 each)",
         "L3: fills from LP fluid on any side up to its input buffer and syphons into the main tank",
         "L3: outputs a comparator signal 0 to 15 from the held blood orb's owner network essence",
         "L3: right-clicking with an empty hand returns the held item; shift-right-click does nothing",
         "L1: places, breaks and drops its contents",
         "L3: right-click with a Divination or Seer sigil prints its state in chat; empty hand takes out the item; an item in hand goes in",
         "L4: a comparator reads the blood orb level 0-15"],
        [pb("blood_altar", "L1: places, breaks"),
         sc("altar takes a held item and gives it back to an empty hand", 3, "L3: right-clicking with an empty hand",
            [{"setblock": [0, 0, 0, NS + ":blood_altar"]}, {"give": "minecraft:stone", "count": 1},
             {"use": "minecraft:stone", "on": [0, 0, 0]},
             {"expect_container": [0, 0, 0, "minecraft:stone", ">=1"]},
             {"interact": [0, 0, 0]}, {"expect_item": ["minecraft:stone", ">=1"]}]),
         sc("divination sigil prints the altar state in chat", 3, "L3: right-click with a Divination",
            [{"setblock": [0, 0, 0, NS + ":blood_altar"]}, {"give": NS + ":divination_sigil", "count": 1},
             {"use": NS + ":divination_sigil", "on": [0, 0, 0]},
             {"expect_message": "(?i)tier|essence|LP"}]),
         ],
        shape="full", gui=None),
    blk("blood_rune", "Blood Rune",
        "BloodRune meta 0-5 (registry \"AlchemicalWizardry\"+name, ItemBloodRuneBlock); meta 0 is the blank rune; the other metas are the rune_of_* ids",
        {"all": AW + "BlankRune"},
        ["L3: metas 1 to 5 are altar-capacity, dislocation, orb-capacity, better-capacity and acceleration runes that upgrade the altar when placed in its layout",
         "L3: any blood rune meta counts for tier validity; the meta only changes the upgrade",
         "L2: each meta shows its own rune art on every face",
         "L4: the altar reads the rune's effect number via getRuneEffect (meta 0-5 -> 0,5,6,7,8,9)"],
        [art("blood_rune", "L2: each meta shows")]),
    blk("rune_of_augmented_capacity", "Rune of Augmented Capacity",
        "BloodRune meta 1 (ItemBloodRuneBlock)",
        {"all": AW + "AltarCapacityRune"},
        ["L2: each meta shows its own rune art on every face",
         "L4: the altar reads the rune's effect number via getRuneEffect (meta 0-5 -> 0,5,6,7,8,9)"],
        [art("rune_of_augmented_capacity", "L2: each meta shows")]),
    blk("rune_of_dislocation", "Rune of Dislocation",
        "BloodRune meta 2 (ItemBloodRuneBlock)",
        {"all": AW + "DislocationRune"},
        ["L2: each meta shows its own rune art on every face",
         "L4: the altar reads the rune's effect number via getRuneEffect (meta 0-5 -> 0,5,6,7,8,9)"],
        [art("rune_of_dislocation", "L2: each meta shows")]),
    blk("rune_of_the_orb", "Rune of the Orb",
        "BloodRune meta 3 (ItemBloodRuneBlock)",
        {"all": AW + "OrbCapacityRune"},
        ["L2: each meta shows its own rune art on every face",
         "L4: the altar reads the rune's effect number via getRuneEffect (meta 0-5 -> 0,5,6,7,8,9)"],
        [art("rune_of_the_orb", "L2: each meta shows")]),
    blk("rune_of_superior_capacity", "Rune of Superior Capacity",
        "BloodRune meta 4 (ItemBloodRuneBlock)",
        {"all": AW + "BetterCapacityRune"},
        ["L2: each meta shows its own rune art on every face",
         "L4: the altar reads the rune's effect number via getRuneEffect (meta 0-5 -> 0,5,6,7,8,9)"],
        [art("rune_of_superior_capacity", "L2: each meta shows")]),

    blk("rune_of_acceleration", "Rune of Acceleration",
        "BloodRune meta 5 (ItemBloodRuneBlock)",
        {"all": AW + "AccelerationRune"},
        ["L2: each meta shows its own rune art on every face",
         "L4: the altar reads the rune's effect number via getRuneEffect (meta 0-5 -> 0,5,6,7,8,9)"],
        [art("rune_of_acceleration", "L2: each meta shows")]),
    blk("life_essence", "Life Essence",
        "LifeEssenceBlock (BlockFluidClassic), fluid LifeEssence, density 2000, viscosity 2000, colour 15658734",
        {"all": AW + "lifeEssenceStill"},
        ["L1: flows and is placed as a fluid block",
         "L2: draws with the lifeEssenceStill sprite, colour 15658734",
         "L3: displaces only blocks whose material is not solid (canDisplace)"],
        [sc("life essence places as a fluid block", 1, "L1: flows and is placed",
            [{"setblock": [0, 0, 0, NS + ":life_essence"]},
             {"expect_block": [0, 0, 0, NS + ":life_essence"]}])],
        shape="fluid"),
    blk("speed_rune", "Speed Rune",
        "SpeedRune extends BloodRune meta 0 (registry \"speedRune\")",
        {"all": AW + "SpeedRune"},
        ["L2: shows the Speed Rune on every face",
         "L4: getRuneEffect is 1 for the altar",
         "L3: getRuneEffect returns 1; use in ritual logic not read"],
        [art("speed_rune", "L2: shows the Speed Rune")]),
    blk("efficiency_rune", "Efficiency Rune",
        "EfficiencyRune extends BloodRune meta 0 (registry \"efficiencyRune\")",
        {"all": AW + "EfficiencyRune"},
        ["L2: shows the Efficiency Rune on every face",
         "L4: getRuneEffect is 2 for the altar",
         "L3: getRuneEffect returns 2; use in ritual logic not read"],
        [art("efficiency_rune", "L2: shows the Efficiency Rune")]),
    blk("rune_of_sacrifice", "Rune of Sacrifice",
        "RuneOfSacrifice extends BloodRune meta 0 (registry \"runeOfSacrifice\")",
        {"all": AW + "RuneOfSacrifice"},
        ["L2: shows the Rune of Sacrifice on every face",
         "L4: getRuneEffect is 3 for the altar",
         "L3: getRuneEffect returns 3; use in ritual logic not read"],
        [art("rune_of_sacrifice", "L2: shows the Rune of Sacrifice")]),
    blk("rune_of_self_sacrifice", "Rune of Self-Sacrifice",
        "RuneOfSelfSacrifice extends BloodRune meta 0 (registry \"runeOfSelfSacrifice\")",
        {"all": AW + "RuneOfSelfSacrifice"},
        ["L2: shows the Rune of Self-Sacrifice on every face",
         "L4: getRuneEffect is 4 for the altar",
         "L3: getRuneEffect returns 4; use in ritual logic not read"],
        [art("rune_of_self_sacrifice", "L2: shows the Rune of Self-Sacrifice")]),

    blk("bloodstone_brick", "Bloodstone Brick",
        "BloodStoneBrick (registry \"bloodStoneBrick\")",
        {"all": AW + "BloodStoneBrick"},
        ["L1: places and breaks as a plain brick",
         "L2: full cube with the BloodStoneBrick sprite"],
        [pb("bloodstone_brick", "L1: places and breaks"),
         art("bloodstone_brick", "L2: full cube")]),
    blk("large_bloodstone_brick", "Large Bloodstone Brick",
        "LargeBloodStoneBrick (registry \"largeBloodStoneBrick\")",
        {"all": AW + "LargeBloodStoneBrick"},
        ["L1: places and breaks as a plain brick",
         "L2: full cube with the LargeBloodStoneBrick sprite",
         "L4: the schematic saver uses it as its target block"],
        [pb("large_bloodstone_brick", "L1: places and breaks"),
         art("large_bloodstone_brick", "L2: full cube")]),
    blk("crystal_cluster", "Crystal Cluster",
        "BlockCrystal meta 0 (registry \"blockCrystal\", ItemCrystalBlock); meta 1 is crystal_cluster_brick",
        {"all": AW + "ShardCluster"},
        ["L1: places two variants by meta (creative tab lists both)",
         "L2: two sprites by meta"],
        [pb("crystal_cluster", "L1: places two variants"),
         art("crystal_cluster", "L2: two sprites")]),
    blk("crystal_cluster_brick", "Crystal Cluster Brick",
        "BlockCrystal meta 1 (registry \"blockCrystal\", ItemCrystalBlock)",
        {"all": AW + "ShardClusterBrick"},
        ["L1: places two variants by meta (creative tab lists both)",
         "L2: two sprites by meta"],
        [pb("crystal_cluster_brick", "L1: places two variants"),
         art("crystal_cluster_brick", "L2: two sprites")]),
    blk("incense_crucible", "Incense Crucible",
        "BlockCrucible (registry \"blockCrucible\"); TECrucible; bounds [5,0,5,11,10,11], not opaque",
        {"top": AW + "Crucible_Top", "side": AW + "Crucible_Side", "bottom": AW + "Crucible_Bottom"},
        ["L3: right-click with an incense item (IIncense) puts one in the slot; no GUI",
         "L2: emits client particles on random tick (spawnClientParticle)",
         "L4: redstone output from the TE",
         "L5: drops its item when broken",
         "L3: takes one incense item into slot 0 and burns it for its duration, one per use",
         "L3: raises each player within radius 5 by min(tickRate, max - value) while value is at least min and below max",
         "L4: state is 2 while incense is flowing and 1 when all players are at max (redstone output not read)",
         "L3: self_sacrifice_incense: five metas (Woodash, Byrrus, Livens, Viridis, Purpura) with level ranges 0-200, 200-600, 600-1200, 1200-2000, 2000-3000",
         "L3: self_sacrifice_incense: incense above 0 lets a flagged sacrificial knife take self-sacrifice; the LP scales by 1 + incense x 0.001"],
        [sc("crucible takes an incense item and no GUI opens", 3, "L3: right-click with an incense item",
            [{"setblock": [0, 0, 0, NS + ":incense_crucible"]}, {"give": NS + ":incense", "count": 1},
             {"use": NS + ":incense", "on": [0, 0, 0]},
             {"expect_container": [0, 0, 0, NS + ":incense", ">=1"]}]),
         sc("crucible burns its incense for the duration", 3, "L3: takes one incense item",
            [{"setblock": [0, 0, 0, NS + ":incense_crucible"]}, {"give": NS + ":incense", "count": 1},
             {"use": NS + ":incense", "on": [0, 0, 0]}, {"wait": 1100},
             {"expect_container": [0, 0, 0, NS + ":incense", "==0"]}]),
         sc("crucible drops its incense when broken", 5, "L5: drops its item",
            [{"setblock": [0, 0, 0, NS + ":incense_crucible"]}, {"expect_block": [0, 0, 0, NS + ":incense_crucible"]},
             {"insert": [0, 0, 0, NS + ":incense", 1]}, {"break": [0, 0, 0]},
             {"tp": [0, 1, 0]}, {"wait": 40}, {"expect_item": [NS + ":incense", ">=1"]}])],
        shape=[5, 0, 5, 11, 10, 11]),
    itm("weak_blood_orb", "Weak Blood Orb", "EnergyBattery(5000)", AW + "EnergyBattery",
        ["L3: holds no LP itself, drawn from its owner's soul network, capacity 5000",
         "L3: a tier 1 altar fills it from the altar's LP at 2 per tick",
         "L3: orbLevel 1; sets owner's max orb when setMaxOrbToMax runs",
         "L2: max stack 1",
         "L3: stores 5000 LP"],
        [slot("weak_blood_orb", 2, "L2: max stack 1")]),
    itm("apprentice_blood_orb", "Apprentice Blood Orb", "ApprenticeBloodOrb(25000)", AW + "ApprenticeBloodOrb",
        ["L3: soul network capacity 25000 for its owner",
         "L3: a tier 2 altar fills it at 5 per tick",
         "L3: orbLevel 2; sets owner's max orb when setMaxOrbToMax runs",
         "L2: max stack 1 (EnergyBattery base)",
         "L3: stores 25000 LP"],
        [slot("apprentice_blood_orb", 2, "L2: max stack 1")]),
    itm("magicians_blood_orb", "Magician's Blood Orb", "MagicianBloodOrb(150000)", AW + "MagicianBloodOrb",
        ["L3: soul network capacity 150000 for its owner",
         "L3: a tier 3 altar fills it at 15 per tick",
         "L3: orbLevel 3; sets owner's max orb when setMaxOrbToMax runs",
         "L3: stores 150000 LP"],
        []),
    itm("master_blood_orb", "Master Blood Orb", "MasterBloodOrb(1000000)", AW + "MasterBloodOrb",
        ["L3: soul network capacity 1000000 for its owner",
         "L3: a tier 4 altar fills it at 25 per tick",
         "L3: orbLevel 4; sets owner's max orb when setMaxOrbToMax runs",
         "L3: stores 1000000 LP"],
        []),
    itm("archmages_blood_orb", "Archmage's Blood Orb", "ArchmageBloodOrb(10000000)", AW + "ArchmageBloodOrb",
        ["L3: soul network capacity 10000000 for its owner",
         "L3: a tier 5 altar fills it at 50 per tick",
         "L3: orbLevel 5; sets owner's max orb when setMaxOrbToMax runs",
         "L3: stores 10000000 LP"],
        []),
    itm("transcendent_blood_orb", "Transcendent Blood Orb", "TranscendentBloodOrb(30000000)", AW + "TranscendentBloodOrb",
        ["L3: soul network capacity 30000000 for its owner",
         "L3: a tier 6 altar fills it at 100 per tick",
         "L3: orbLevel 6; sets owner's max orb when setMaxOrbToMax runs",
         "L3: stores 30000000 LP"],
        []),
    itm("blank_slate", "Blank Slate", "AWBaseItems", AW + "BlankSlate",
        ["L2: max stack 64", "L2: sprite BlankSlate", SLATE_TIP],
        [slot("blank_slate", 64, "L2: max stack 64"), slate_tip("blank_slate", "Blank Slate")], max_stack=64),
]

ENTRIES += [
    itm("reinforced_slate", "Reinforced Slate", "AWBaseItems", AW + "ReinforcedSlate",
        ["L2: max stack 64", "L2: sprite ReinforcedSlate", SLATE_TIP],
        [slot("reinforced_slate", 64, "L2: max stack 64"), slate_tip("reinforced_slate", "Reinforced Slate")], max_stack=64),
    itm("imbued_slate", "Imbued Slate", "AWBaseItems", AW + "InfusedSlate",
        ["L2: max stack 64", "L2: sprite InfusedSlate", SLATE_TIP],
        [slot("imbued_slate", 64, "L2: max stack 64"), slate_tip("imbued_slate", "Imbued Slate")], max_stack=64),
    itm("demonic_slate", "Demonic Slate", "AWBaseItems", AW + "DemonSlate",
        ["L2: max stack 64", "L2: sprite DemonSlate", SLATE_TIP],
        [slot("demonic_slate", 64, "L2: max stack 64"), slate_tip("demonic_slate", "Demonic Slate")], max_stack=64),
    itm("sacrificial_knife", "Sacrificial Knife", "SacrificialDagger (field sacrificialDagger)", AW + "SacrificialDagger",
        ["L3: right-click deals 2 HP to the player (not in creative) and fills the altar with 200 LP, or 20 LP while soul fray is active",
         "L3: a knife flagged for sacrifice is held, and on finish takes (health - max/10) HP as LP (x100, x incense modifier) and sets health to max/10",
         "L3: sacrifice needs an altar within 2 blocks sideways and 2 below to 1 above the player, else nothing happens",
         "L2: max stack 1",
         "L3: sacrifice dagger (use not read)"],
        [sc("knife costs 2 HP and fills the altar with 200 LP", 3, "L3: right-click deals 2 HP",
            [{"setblock": [1, 0, 0, NS + ":blood_altar"]}, {"give": NS + ":sacrificial_knife", "count": 1},
             {"state": "health", "save": "h1"}, {"use_item": 1}, {"wait": 5},
             {"state": "health", "save": "h2"},
             {"data": [1, 0, 0, "LifeEssence"], "save": "le"},
             {"expect_value": "$h1 - $h2 >= 1.5"}, {"expect_value": "$le >= 200"}]),
         slot("sacrificial_knife", 2, "L2: max stack 1")],
        durability=None),
    itm("dagger_of_sacrifice", "Dagger of Sacrifice", "DaggerOfSacrifice (extends EnergyItems)", AW + "DaggerOfSacrifice",
        ["L3: a hit on a non-boss, non-player, adult mob below 0.5 HP does not kill it; a hit at or above 0.5 HP kills it into an altar in range",
         "L3: mob LP amounts: 500 default, villager 2000, slime 150, enderman 200, animal 250",
         "L3: LP goes into the altar's main tank with the sacrifice multiplier (1 + 0.1 per sacrifice upgrade)",
         "L2: durability 100",
         "L3: draws 100 LP per use"],
        [sc("dagger kills a zombie into an altar in range", 3, "a hit at or above 0.5 HP kills",
            [{"setblock": [1, 0, 1, NS + ":blood_altar"]},
             {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b}"},
             {"give": NS + ":dagger_of_sacrifice", "count": 1}, {"hold": NS + ":dagger_of_sacrifice"},
             {"wait": 20}, {"attack": "minecraft:zombie"}, {"wait": 10},
             {"expect_entity": ["minecraft:zombie", "==0"], "radius": 5},
             {"data": [1, 0, 1, "LifeEssence"], "save": "le"},
             {"expect_value": "$le >= 500"}])],
        durability=100, use="hit a mob to sacrifice it into a nearby altar's tank"),
    itm("creative_sacrificial_knife", "Creative Sacrificial Knife", "CreativeDagger", AW + "SacrificialDagger",
        ["L2: sprite is SacrificialDagger", "L2: max stack 1"],
        [slot("creative_sacrificial_knife", 2, "L2: max stack 1")]),
]

ENTRIES += [
    itm("weak_blood_shard", "Weak Blood Shard", "BloodShard", AW + "WeakBloodShard",
        ["L2: max stack 64", "L2: sprite WeakBloodShard"],
        [slot("weak_blood_shard", 64, "L2: max stack 64")], max_stack=64),
    itm("demon_blood_shard", "Demon Blood Shard", "BloodShard", AW + "DemonBloodShard",
        ["L2: max stack 64", "L2: sprite DemonBloodShard"],
        [slot("demon_blood_shard", 64, "L2: max stack 64")], max_stack=64),
    itm("orb_of_testing", "Orb of Testing", "CheatyItem (unlocalized cheatyItem, creativeFiller)", AW + "EnergyBattery",
        ["L2: max stack 1", "L2: sprite EnergyBattery (shared with weak orb)",
         "L3: creative filler (effect not read)"],
        [slot("orb_of_testing", 2, "L2: max stack 1")]),
    itm("bucket_of_life", "Bucket of Life", "LifeBucket(ModBlocks.blockLifeEssence)", AW + "LifeBucket",
        ["L2: container is vanilla empty bucket",
         "L3: places the life essence block (block not mine)"],
        [sc("bucket of life places life essence and returns an empty bucket", 2,
            "L2: container is vanilla empty bucket",
            [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"give": NS + ":bucket_of_life", "count": 1},
             {"use": NS + ":bucket_of_life", "on": [0, 0, 0]},
             {"expect_block": [0, 1, 0, NS + ":life_essence"]},
             {"expect_item": ["minecraft:bucket", ">=1"]}])],
        use="right-click a block to place the life essence fluid; the bucket returns empty"),
    itm("ethereal_slate", "Ethereal Slate", "bloodMagicBaseItems meta 27", AW + "baseItemEtherealSlate",
        ["L2: sprite baseItemEtherealSlate", "L2: max stack 64"],
        [slot("ethereal_slate", 64, "L2: max stack 64")], max_stack=64, use="crafting component"),
    itm("life_shard", "Life Shard", "bloodMagicBaseItems meta 28", AW + "baseItemLifeShard",
        ["L2: sprite baseItemLifeShard", "L2: max stack 64"],
        [slot("life_shard", 64, "L2: max stack 64")], max_stack=64, use="crafting component"),
    itm("soul_shard", "Soul Shard", "bloodMagicBaseItems meta 29", AW + "baseItemSoulShard",
        ["L2: sprite baseItemSoulShard", "L2: max stack 64"],
        [slot("soul_shard", 64, "L2: max stack 64")], max_stack=64, use="crafting component"),
]

# ---- altar test interface (tmp/qa/bm_ticket_plan.md, "Test interface"): LP through /bloodmagic network,
# ---- binding through /bloodmagic bind, altar data keys LifeEssence, Tier, Capacity, Progress.
KNIFE = NS + ":sacrificial_knife"
DAGGER = NS + ":dagger_of_sacrifice"
ALT = NS + ":blood_altar"
INC = NS + ":self_sacrifice_incense"
CRUCIBLE = NS + ":incense_crucible"
HEAL = "effect give @p minecraft:instant_health 1 5"
FLAG = KNIFE + "[custom_data={sacrifice:1b}]"


def cells(tier, edge=None):
    """Layout cells of tier N (cumulative), from the spec's Tiers and multiblock offsets; air is no requirement."""
    rune, c = NS + ":blood_rune", {}
    if tier >= 2:
        for x in (-1, 0, 1):
            for z in (-1, 0, 1):
                if (x, z) != (0, 0):
                    c[(x, -1, z)] = rune
        if edge:
            c[(0, -1, -1)] = NS + ":" + edge
    if tier >= 3:
        for s in (-3, 3):
            for t in (-3, 3):
                c[(s, 1, t)] = "minecraft:glowstone"
                c[(s, -1, t)] = "minecraft:cobblestone"  # pillar: any block but air
                c[(s, 0, t)] = "minecraft:cobblestone"
            for i in range(-2, 3):
                c[(s, -2, i)] = rune
                c[(i, -2, s)] = rune
    if tier >= 4:
        for s in (-5, 5):
            for t in (-5, 5):
                c[(s, 2, t)] = NS + ":large_bloodstone_brick"
                for y in range(-2, 2):
                    c[(s, y, t)] = "minecraft:cobblestone"
            for i in range(-3, 4):
                c[(s, -3, i)] = rune
                c[(i, -3, s)] = rune
    if tier >= 5:
        for s in (-8, 8):
            for t in (-8, 8):
                c[(s, -3, t)] = "minecraft:beacon"
            for i in range(-6, 7):
                c[(s, -4, i)] = rune
                c[(i, -4, s)] = rune
    if tier >= 6:
        for s in (-11, 11):
            for t in (-11, 11):
                c[(s, 3, t)] = NS + ":crystal_cluster"
                for y in range(-4, 3):
                    c[(s, y, t)] = "minecraft:cobblestone"
            for i in range(-9, 10):
                c[(s, -5, i)] = rune
                c[(i, -5, s)] = rune
    return [[x, y, z, b] for (x, y, z), b in sorted(c.items())]


def setup(tier=1, edge=None):
    steps = [{"setblock": [0, 0, 0, ALT]}, {"tp": [0, 0, 1]}]
    if tier > 1 or edge:
        steps.append({"build": cells(tier, edge)})
    return steps


def clicks(n):
    """Each right-click of the knife adds 200 LP and costs 2 HP; a heal keeps the player alive."""
    out = [{"give": KNIFE, "count": 1}, {"hold": KNIFE}]
    for _ in range(n):
        out += [{"use_item": 1}, {"command": HEAL}]
    return out


def use_on(item):
    return [{"give": item, "count": 1}, {"use": item, "on": [0, 0, 0]}]


def bound_orb(orb):
    rid = NS + ":" + orb
    return [{"give": rid, "count": 1}, {"hold": rid}, {"command": "bloodmagic bind"}, {"use": rid, "on": [0, 0, 0]}]


def net(name):
    return [{"command": "bloodmagic network get @p", "save": {"name": name, "regex": "(\\d+)LP"}}]


def le(name):
    return [{"data": [0, 0, 0, "LifeEssence"], "save": name}]


def tier_read(name):
    return [{"data": [0, 0, 0, "Tier"], "save": name}]


def cap_pair(name, level, covers, edge_item, want):
    """Same altar, bare ring then with the rune in the edge slot: Capacity 10000 -> want."""
    return sc(name, level, covers, setup(2) + clicks(1) + [{"wait": 2}, {"data": [0, 0, 0, "Capacity"], "save": "bare"},
              {"setblock": [0, -1, -1, NS + ":" + edge_item]}] + clicks(1) + [{"wait": 2},
              {"data": [0, 0, 0, "Capacity"], "save": "with_rune"}, {"expect_value": "$bare == 10000"},
              {"expect_value": f"$with_rune == {want}"}])


def orb_rune_scen():
    return sc("rune of the orb raises the orb fill cap by 2 percent", 4, "L4: the altar reads", setup(2) + bound_orb("weak_blood_orb")
              + clicks(3) + [{"command": "bloodmagic network set @p 4900"}, {"wait": 100}] + net("n1") + [
              {"command": "bloodmagic network set @p 4900"}, {"setblock": [0, -1, -1, NS + ":rune_of_the_orb"]}]
              + clicks(1) + [{"wait": 100}] + net("n2") + [{"expect_value": "$n1 == 5000"}, {"expect_value": "$n2 == 5100"}])


def sac_scen(name, level, covers):
    """A mob sacrifice with the sacrifice rune in the edge slot: the second kill gives 1.1 times the first."""
    return sc(name, level, covers, setup(2) + [{"give": DAGGER, "count": 1}, {"hold": DAGGER},
              {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 20},
              {"attack": "minecraft:zombie"}, {"wait": 10}] + le("l1") + [
              {"setblock": [0, -1, -1, NS + ":rune_of_sacrifice"]},
              {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 20},
              {"attack": "minecraft:zombie"}, {"wait": 10}] + le("l2") + [
              {"expect_value": "abs($l2 - $l1 - $l1 * 1.1) <= 2"}])


def speed_scen():
    return sc("speed rune raises the consumption by 20 percent", 4, "L4: getRuneEffect is 1", setup(2) + use_on("minecraft:glass")
              + clicks(5) + [{"wait": 10}, {"data": [0, 0, 0, "Progress"], "save": "p1"},
              {"setblock": [0, -1, -1, NS + ":speed_rune"]}] + clicks(1) + [{"wait": 10},
              {"data": [0, 0, 0, "Progress"], "save": "p2"}, {"expect_value": "$p1 > 0"},
              {"expect_value": "$p2 - $p1 > $p1 * 1.1"}])


def craft(name, tier_n, inp, out, n, wait):
    return sc(name, 3, "L3: accepts one item", setup(tier_n) + use_on(inp) + clicks(n) + [{"wait": wait},
              {"expect_container": [0, 0, 0, out, ">=1"]}])


ALTAR = [
    pb("blood_altar", "L1: places, breaks"),
    sc("altar returns a held item to an empty hand", 3, "L3: right-clicking with an empty hand", [
        {"setblock": [0, 0, 0, ALT]}, {"give": "minecraft:stone", "count": 1},
        {"use": "minecraft:stone", "on": [0, 0, 0]},
        {"expect_container": [0, 0, 0, "minecraft:stone", ">=1"]},
        {"interact": [0, 0, 0]}, {"expect_item": ["minecraft:stone", ">=1"]}]),
    sc("divination sigil prints the altar state in chat", 3, "L3: right-click with a Divination", [
        {"setblock": [0, 0, 0, ALT]}, {"give": NS + ":divination_sigil", "count": 1},
        {"use": NS + ":divination_sigil", "on": [0, 0, 0]}, {"expect_message": "(?i)tier|essence|LP"}]),
    sc("altar holds 10000 LP and stops at the cap", 3, "holds up to 10000 LP",
       setup(1) + clicks(55) + le("le") + [{"expect_value": "$le == 10000"}]),
    cap_pair("augmented capacity rune adds altar capacity", 3, "scaled by altar-capacity",
             "rune_of_augmented_capacity", 12000),
    craft("blank slate crafts from stone at tier 1", 1, "minecraft:stone", NS + ":blank_slate", 5, 240),
    craft("reinforced slate crafts from blank slate at tier 2", 2, NS + ":blank_slate", NS + ":reinforced_slate", 10, 440),
    craft("imbued slate crafts from reinforced slate at tier 3", 3, NS + ":reinforced_slate", NS + ":imbued_slate", 25, 360),
    sc("reinforced slate is refused at tier 1 and the LP is kept", 3, "L3: accepts one item", setup(1)
       + use_on(NS + ":blank_slate") + clicks(10) + [{"wait": 60}, {"expect_container": [0, 0, 0, NS + ":blank_slate", ">=1"]}]
       + le("le") + [{"expect_value": "$le == 2000"}]),
    sc("blank slate craft stops when the LP runs dry", 3, "L3: accepts one item", setup(1)
       + use_on("minecraft:stone") + clicks(2) + [{"wait": 120}, {"expect_container": [0, 0, 0, "minecraft:stone", ">=1"]}]
       + le("le") + [{"expect_value": "$le == 0"}, {"data": [0, 0, 0, "Progress"], "save": "p"}, {"expect_value": "$p > 0"}]),
    sc("altar comparator signal follows the orb level", 3, "L3: outputs a comparator signal", setup(1)
       + [{"setblock": [-1, 0, 0, "minecraft:comparator[facing=west]"]}, {"setblock": [-2, 0, 0, "minecraft:redstone_wire"]}]
       + bound_orb("weak_blood_orb") + [{"wait": 5}, {"expect_block": [-2, 0, 0, "power=0"]},
       {"command": "bloodmagic network cap @p"}, {"wait": 20}, {"expect_block": [-2, 0, 0, "power=15"]}]),
    sc("altar comparator reads the orb level 0-15", 4, "L4: a comparator reads", setup(1)
       + [{"setblock": [-1, 0, 0, "minecraft:comparator[facing=west]"]}, {"setblock": [-2, 0, 0, "minecraft:redstone_wire"]}]
       + bound_orb("weak_blood_orb") + [{"wait": 5}, {"expect_block": [-2, 0, 0, "power=0"]},
       {"command": "bloodmagic network cap @p"}, {"wait": 20}, {"expect_block": [-2, 0, 0, "power=15"]}]),
]
for _n in range(1, 7):
    ALTAR.append(sc(f"tier {_n} layout forms tier {_n}", 3, "tier 1 is the bare block",
                    setup(_n) + clicks(1) + [{"wait": 2}] + tier_read("t") + [{"expect_value": f"$t == {_n}"}]))
    if _n > 1:
        ALTAR.append(sc(f"tier {_n} layout with one block missing is not tier {_n}", 3, "tier 1 is the bare block",
                        setup(_n) + [{"remove": [-1, -1, -1]}] + clicks(1) + [{"wait": 2}] + tier_read("t")
                        + [{"expect_value": f"$t < {_n}"}]))


def orb_cap(orb, want, frag):
    rid = NS + ":" + orb
    return sc(f"{orb} holds {want} LP in its owner network", 3, frag, [
        {"give": rid, "count": 1}, {"hold": rid}, {"command": "bloodmagic bind"},
        {"command": "bloodmagic network cap @p"}, {"wait": 2}] + net("n") + [{"expect_value": f"$n == {want}"}])


def orb_fill(orb, tier_n, rate, n, frag):
    return sc(f"{orb} fills at {rate} LP a tick", 3, frag, setup(tier_n) + bound_orb(orb) + clicks(n)
              + [{"command": "bloodmagic network set @p 0"}] + net("n0") + [{"wait": 40}] + net("n1") + [
              {"expect_value": f"$n1 - $n0 >= {rate * 40 * 0.9}"}, {"expect_value": f"$n1 - $n0 <= {rate * 40 * 1.1}"}])


def mob_scen(name, mob, want, covers):
    return sc(name, 3, covers, setup(1) + [{"give": DAGGER, "count": 1}, {"hold": DAGGER},
              {"summon": mob, "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 20}, {"attack": mob}, {"wait": 10}]
              + le("l") + [{"expect_value": f"$l == {want}"}])


W = NS + ":weak_blood_orb"
OVR = {
    "blood_altar": ALTAR,
    "incense_crucible": [
        sc("crucible takes an incense item and no GUI opens", 3, "L3: right-click with an incense item", [
            {"setblock": [0, 0, 0, CRUCIBLE]}, {"give": INC, "count": 1}, {"use": INC, "on": [0, 0, 0]},
            {"expect_container": [0, 0, 0, INC, ">=1"]}]),
        sc("crucible burns its incense for the duration", 3, "L3: takes one incense item", [
            {"setblock": [0, 0, 0, CRUCIBLE]}, {"give": INC, "count": 1}, {"use": INC, "on": [0, 0, 0]},
            {"wait": 1100}, {"expect_container": [0, 0, 0, INC, "==0"]}]),
        sc("crucible drops its incense when broken", 5, "L5: drops its item", [
            {"setblock": [0, 0, 0, CRUCIBLE]}, {"expect_block": [0, 0, 0, CRUCIBLE]},
            {"insert": [0, 0, 0, INC, 1]}, {"break": [0, 0, 0]}, {"tp": [0, 1, 0]}, {"wait": 40},
            {"expect_item": [INC, ">=1"]}]),
        sc("crucible raises a player within 5 blocks", 3, "raises each player within radius 5", setup(1)
           + [{"setblock": [3, 0, 3, CRUCIBLE]}, {"insert": [3, 0, 3, INC, 1]}, {"wait": 60},
              {"give": FLAG, "count": 1}, {"hold": FLAG}, {"state": "health", "save": "h1"}, {"use_item": 2},
              {"wait": 5}, {"state": "health", "save": "h2"}] + le("le")
           + [{"expect_value": "$h2 <= 2.5"}, {"expect_value": "$le >= 1800"}]),
        sc("crucible does not raise a player 14 blocks away", 3, "raises each player within radius 5", setup(1)
           + [{"setblock": [14, 0, 14, CRUCIBLE]}, {"insert": [14, 0, 14, INC, 1]}, {"wait": 60},
              {"give": FLAG, "count": 1}, {"hold": FLAG}, {"use_item": 2}, {"wait": 5},
              {"state": "health", "save": "h2"}, {"expect_value": "$h2 >= 19"}]),
    ],
    "sacrificial_knife": [
        sc("knife costs 2 HP and fills the altar with 200 LP", 3, "L3: right-click deals 2 HP", setup(1) + [
            {"give": KNIFE, "count": 1}, {"hold": KNIFE}, {"state": "health", "save": "h1"}, {"use_item": 1},
            {"wait": 5}, {"state": "health", "save": "h2"}] + le("le")
            + [{"expect_value": "$h1 - $h2 >= 1.5"}, {"expect_value": "$le >= 200"}]),
        slot("sacrificial_knife", 2, "L2: max stack 1"),
        sc("flagged knife self-sacrifices with incense in reach", 3, "a knife flagged for sacrifice is held", setup(1) + [
            {"setblock": [3, 0, 3, CRUCIBLE]}, {"give": INC, "count": 1}, {"use": INC, "on": [3, 0, 3]}, {"wait": 60},
            {"give": FLAG, "count": 1}, {"hold": FLAG}, {"use_item": 2}, {"wait": 5},
            {"state": "health", "save": "h2"}] + le("le")
            + [{"expect_value": "$h2 <= 2.5"}, {"expect_value": "$le >= 1800"}]),
        sc("flagged knife does nothing without incense", 3, "a knife flagged for sacrifice is held", setup(1) + [
            {"give": FLAG, "count": 1}, {"hold": FLAG}, {"use_item": 2}, {"wait": 5},
            {"state": "health", "save": "h"}] + le("le") + [{"expect_value": "$h >= 19"}, {"expect_value": "$le == 0"}]),
        sc("flagged knife needs an altar in reach", 3, "sacrifice needs an altar within", [
            {"tp": [0, 0, 1]}, {"setblock": [3, 0, 3, CRUCIBLE]}, {"give": INC, "count": 1},
            {"use": INC, "on": [3, 0, 3]}, {"wait": 60}, {"give": FLAG, "count": 1}, {"hold": FLAG},
            {"use_item": 2}, {"wait": 5}, {"state": "health", "save": "h"}, {"expect_value": "$h >= 19"}]),
    ],
    "dagger_of_sacrifice": [
        mob_scen("dagger sacrifices a zombie for 500 LP into the altar", "minecraft:zombie", 500,
                 ["a hit at or above 0.5 HP kills", "mob LP amounts"]),
        mob_scen("dagger sacrifices a villager for 2000 LP", "minecraft:villager", 2000, ["mob LP amounts"]),
        mob_scen("dagger sacrifices a cow for 250 LP", "minecraft:cow", 250, ["mob LP amounts"]),
        mob_scen("dagger sacrifices an enderman for 200 LP", "minecraft:enderman", 200, ["mob LP amounts"]),
        sc("dagger does not sacrifice a mob below 0.5 HP", 3, "does not kill it", setup(1) + [
            {"give": DAGGER, "count": 1}, {"hold": DAGGER},
            {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 2},
            {"command": "data merge entity @e[type=zombie,limit=1] {Health:0.3f}"}, {"wait": 2},
            {"attack": "minecraft:zombie"}, {"wait": 10}] + le("l") + [{"expect_value": "$l == 0"}]),
        sac_scen("dagger LP carries the sacrifice multiplier", 3, "LP goes into the altar's main tank"),
        sc("dagger draws 100 LP from the owner network per hit", 3, "L3: draws 100 LP per use", setup(1) + [
            {"command": "bloodmagic network set @p 1000"}, {"give": DAGGER, "count": 1}, {"hold": DAGGER},
            {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 20},
            {"attack": "minecraft:zombie"}, {"wait": 10}] + net("n") + [{"expect_value": "$n == 900"}]),
        sc("dagger loses 1 durability per sacrifice", 2, "L2: durability 100", setup(1) + [
            {"command": "bloodmagic network set @p 1000"}, {"give": DAGGER, "count": 1}, {"hold": DAGGER},
            {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 20},
            {"attack": "minecraft:zombie"}, {"wait": 10}, {"ctl": ["inventory"], "expect": "\"damage\": 1"}]),
    ],
    "weak_blood_orb": [
        slot("weak_blood_orb", 2, "L2: max stack 1"),
        orb_cap("weak_blood_orb", 5000, "stores 5000 LP"),
        orb_fill("weak_blood_orb", 1, 2, 5, "a tier 1 altar fills it"),
        sc("network LP survives a chunk reload", 3, "stores 5000 LP", setup(1) + bound_orb("weak_blood_orb") + clicks(5)
           + [{"command": "bloodmagic network set @p 0"}, {"wait": 40}] + net("n0") + [{"reload_chunk": True}]
           + net("n1") + [{"expect_value": "$n0 > 0"}, {"expect_value": "$n1 == $n0"}]),
        sc("unbound orb takes no LP from the altar", 3, "holds no LP itself", setup(1)
           + [{"give": W, "count": 1}, {"hold": W}, {"use": W, "on": [0, 0, 0]}] + clicks(5) + le("l0")
           + [{"wait": 40}] + le("l1") + [{"expect_value": "$l1 == $l0"}]),
    ],
    "apprentice_blood_orb": [
        slot("apprentice_blood_orb", 2, "L2: max stack 1"),
        orb_cap("apprentice_blood_orb", 25000, "stores 25000 LP"),
        orb_fill("apprentice_blood_orb", 2, 5, 3, "a tier 2 altar fills it"),
    ],
    "magicians_blood_orb": [
        orb_cap("magicians_blood_orb", 150000, "stores 150000 LP"),
        orb_fill("magicians_blood_orb", 3, 15, 4, "a tier 3 altar fills it"),
    ],
    "master_blood_orb": [
        orb_cap("master_blood_orb", 1000000, "stores 1000000 LP"),
        orb_fill("master_blood_orb", 4, 25, 6, "a tier 4 altar fills it"),
    ],
    "archmages_blood_orb": [
        orb_cap("archmages_blood_orb", 10000000, "stores 10000000 LP"),
        orb_fill("archmages_blood_orb", 5, 50, 11, "a tier 5 altar fills it"),
    ],
    "transcendent_blood_orb": [
        orb_cap("transcendent_blood_orb", 30000000, "stores 30000000 LP"),
        orb_fill("transcendent_blood_orb", 6, 100, 21, "a tier 6 altar fills it"),
    ],
}
APPEND = {
    "blood_rune": [cap_pair("blood_rune: a rune of any meta counts and upgrades the altar", 3,
                            ["any blood rune meta counts", "metas 1 to 5"], "rune_of_augmented_capacity", 12000)],
    "rune_of_augmented_capacity": [cap_pair("augmented capacity rune raises the altar capacity to 12000", 4,
                                            "L4: the altar reads", "rune_of_augmented_capacity", 12000)],
    "rune_of_superior_capacity": [cap_pair("superior capacity rune raises the altar capacity to 11000", 4,
                                           "L4: the altar reads", "rune_of_superior_capacity", 11000)],
    "rune_of_the_orb": [orb_rune_scen()],
    "rune_of_sacrifice": [sac_scen("sacrifice rune adds 10 percent to a mob sacrifice", 4, "L4: getRuneEffect is 3")],
    "speed_rune": [speed_scen()],
}
for _e in ENTRIES:
    if _e["id"] in OVR:
        _e["scenarios"] = OVR[_e["id"]]
    _e["scenarios"] = _e["scenarios"] + APPEND.get(_e["id"], [])

BATCH = 6


def expand(entry):
    """Turn each scenario's cover fragments into the attribute's full text; check levels and uniqueness."""
    attrs = entry["attributes"]
    levels = {}
    for a in attrs:
        m = re.match(r"L(\d)\b", a)
        levels[a] = int(m.group(1)) if m else None
    covered = set()
    for s in entry["scenarios"]:
        full = []
        frags = s["covers"] if isinstance(s["covers"], list) else [s["covers"]]
        for f in frags:
            hits = [a for a in attrs if f in a]
            if len(hits) != 1:
                raise SystemExit(f"{entry['id']}: cover '{f}' matches {len(hits)} attributes")
            a = hits[0]
            if levels[a] is not None and levels[a] != s["level"]:
                raise SystemExit(f"{entry['id']}: scenario '{s['name']}' level {s['level']} != attribute level {levels[a]}")
            full.append(a)
            covered.add(a)
        s["covers"] = full
    return sorted(a for a in attrs if a not in covered)


def whole_tps(contract):
    """Whole-block x and z in every tp step: the harness adds 0.5 to both itself."""
    for s in contract["scenarios"]:
        for step in s["steps"]:
            if "tp" in step:
                x, y, z = step["tp"]
                step["tp"] = [math.floor(x), y, math.floor(z)]


def main():
    if len(sys.argv) != 2 or sys.argv[1] not in [str(i) for i in range(1, 8)]:
        raise SystemExit(__doc__)
    n = int(sys.argv[1])
    batch = ENTRIES[(n - 1) * BATCH: n * BATCH]
    os.makedirs(OUT, exist_ok=True)
    for entry in batch:
        untested = expand(entry)
        out = {k: v for k, v in entry.items() if k != "kind"}
        if entry["kind"] == "block":
            out.pop("sprite", None)
        path = os.path.join(OUT, entry["id"] + ".json")
        if os.path.exists(path):
            with open(path, encoding="utf-8") as fh:
                out = json.load(fh)
        whole_tps(out)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            json.dump(out, fh, indent=2, ensure_ascii=False)
            fh.write("\n")
        print(f"{entry['id']}: {len(entry['scenarios'])} generated scenarios; no scenario for: {len(untested)}")
        for a in untested:
            print(f"   untested: {a[:110]}")


if __name__ == "__main__":
    main()
