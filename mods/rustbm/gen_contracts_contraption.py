#!/usr/bin/env python3
"""Writes planning/mods/rustbm.contract/<id>.json for the contraption group (writer a).

Facts come from planning/mods/rustbm.parts/{contraption,base,registry}.md and the Java they cite.
A field the spec does not give is left out, and named in the report.
Run: python mods/rustbm/gen_contracts_contraption.py
"""
import json
import pathlib
from gen_craft import craft, tag_item

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "rustbm.contract"
BLOCKS = "rustbm/textures/blocks.png"
ITEMS = "rustbm/textures/items.png"

PLATE = [
    "L1: a flat transparent plate on the floor, hardness 0.3, resistance 1.0, drops nothing",
    "L3: pressed by any living entity (EnumMobType.everything); output lasts 10 ticks (tickRate r_)",
    "L5: no saved state",
]
BUTTON = [
    "L1: a transparent full cube, drops nothing",
    "L3: pressed by a click and by an arrow (sensible = true); press time is the BlockButton tickRate (value not read here)",
]
SPIKE = [
    "L1: placed on a solid face or beside a piston block; half-high outline, no collision (walk-through)",
    "L2: item form IBZha, metadata 0 (plain)",
    "L3: each touch by a living entity deals 1 damage",
    "L4: breaks into its item when the support is removed",
    "L5: metadata only",
]
POISON = [
    "L1: as spikes, metadata 1",
    "L2: item form IBZha, metadata 1",
    "L3: each touch deals 1 damage and poisons for 140 ticks (Potion.poison)",
    "L4: breaks into its item when the support is removed",
    "L5: metadata only",
]
FLAME = [
    "L1: as spikes, metadata 2",
    "L2: item form IBZha, metadata 2",
    "L3: each touch deals 1 damage and sets the entity on fire for 7 s",
    "L4: breaks into its item when the support is removed",
    "L5: metadata only",
]
PROX = [
    "L1: one block, one creative item, not opaque",
    "L3: while powered (8 W per check), every 20 ticks it scans a box around itself for players and mobs and outputs redstone on all sides",
    "L4: right-click opens the detector screen (GUI id 4); wrench toggles Include or Exclude",
    "L5: saves frequency, mode, inverted flag and the scan box",
    "L6: redstone power on all six sides while something is detected",
    "L4: a player carrying a signal disrupter of the same frequency counts as detected only in Include mode",
]
CAMO = [
    "L1: a non-opaque cube, hardness 0.3, resistance 1.0",
    "L2: right-click with a full-cube block copies its id and metadata; the stack is kept",
    "L3: looks like the copied block on every face, grass colour for grass; collision can be turned off (walk-through)",
    "L4: wrench toggles one face's look; sneak wrench toggles collision",
    "L5: saves the copied block, the six face flags and the collision flag",
    "L6: no sides, no energy, no items",
    "L4: an EMP clears the copy and all face flags",
    "L4: no copy hides faces against the same block",
]
DISRUPT = [
    "L1: an item, stack size 1 (it has NBT)",
    "L2: right-click opens the frequency screen (GUI id 5); tooltip shows its frequency",
    "L3: holds up to 80000 J at 25 V, can discharge, drains 1 J per server tick while in any inventory",
    "L4: frequency typed in the screen",
    "L4: frequency clamped to 0 to 9999",
    "L5: frequency kept in the stack's NBT",
    "L4: a proximity detector of the same frequency sees a player who carries it",
]
FREQ = [
    "L2: a frequency is a number 0 to 9999 typed in the screen",
    "L5: stored in the disrupter's NBT and in the detector's saved state",
    "L4: a disrupter and a detector with the same number are paired",
]
ORE = [
    "L1: placed from sulfur_ore, cube, hardness 3.0, pickaxe level 1 (BLiu ctor)",
    "L3: breaks into sulfur 3 to 5 (a(Random) = 3 + rand 3), fortune adds rand(level+1)",
    "L4: smelts to sulfur x4 (rcp-sulfur-smelt)",
    "L1: generates in stone only next to lava (sulfur ore generation)",
]
SULFUR = [
    "L1: item sulfur, texture 1, unlocalised sulfur",
    "L4: smelting output of sulfur_ore",
    "L4: input of rcp-gunpowder-coal",
    "L4: input of rcp-flammable-spikes",
]
POWDER = [
    "L1: item poison_powder, texture 0, unlocalised poisonPowder",
    "L4: shapeless input of rcp-poison-powder inputs",
    "L4: input of rcp-poison-spikes",
]
ANTIDOTE = [
    "L1: item antidote, texture 2, stack 32, drink action",
    "L2: right click consumes it and clears the player's potion effects (ItYao#b)",
    "L4: crafted as rcp-antidote-x6 or rcp-antidote",
]
FILLER = [
    "L1: placed only by a multiblock's onCreate through makeFakeBlock; hitbox and collision are the full cube; no model is drawn (render -1, not opaque)",
    "L2: no item in hand; a middle-click pick returns the main block's item at the main position",
    "L3: hardness 0.8; breaking it drops nothing and calls the main block's onDestroy first",
    "L4: right click (or wrench) on any filler cell is the main block's onActivated; the result is returned as is; with no main, nothing happens",
    "L5: saves mainBlockPosition (Vector3) in the tile NBT; the Java crashes when saving a filler with no main (fixed: skip when unset)",
    "L6: no sides, no inventory, no power, no ticking (canUpdate false)",
    "L4: the radar (3x3 top layer) and launcher platforms place fillers; a filler from one machine never acts on another",
]


RADIO = [
    "L1: placed from the 'Radioactive Block' config id (default BlockRadioactive.RECOMMENDED_ID, value not found), cube, hardness 0.2, resistance 0.1, texture 4 of blocks.png (BlockRadioactive ctor)",
    "L4: the decay blast (decayLand, id 29) sets stone (3%) to it (blasts_waves decay blast)",
    "L4: the decay blast (decayLand, id 29) sets grass or sand (10%) and tilled field to it (blasts_waves decay blast)",
]


def level_of(attr):
    return int(attr[1])


def scn(name, bid, covers, steps, area=None, level=None):
    """One scenario; its level is the attribute level (all covers share one level) unless given (L7 has no test level)."""
    levels = {level_of(c) for c in covers}
    assert level is not None or len(levels) == 1, (name, levels)
    out = {"name": name, "for": [bid], "level": level or levels.pop(),
           "covers": [c.split(": ", 1)[1] for c in covers], "steps": steps}
    if area:
        out["area"] = area
    return out


def ground(x=1, y=1, z=1):
    """Stone under the cell so a block can stand on the floor."""
    return {"setblock": [x, y - 1, z, "minecraft:stone"]}


def place(bid, x=1, y=1, z=1):
    return {"setblock": [x, y, z, f"rustbm:{bid}"]}


def expect(regex, x=1, y=1, z=1):
    return {"expect_block": [x, y, z, regex]}


def one(bid):
    """Counts the block in the patch: one placed block, not air."""
    return {"expect_blocks": [1, 1, 1, 1, 1, 1, f"rustbm:{bid}", "==1"]}


def pig(x=1, y=2, z=1):
    # Dropped in with its AI on: a body that never moves is not told what it stands in.
    return {"summon": "minecraft:pig", "at": [x, y, z], "nbt": "{Silent:1b,Tags:[\"icbm_probe\"]}"}


def pig_health(save):
    return {"data": {"entity": "@e[tag=icbm_probe,limit=1]", "path": "Health"}, "save": save}


def spike_scenarios(bid, attrs, label):
    """Placement, item form, support break and persistence, shared by the three spikes."""
    meta_block = f"rustbm:{bid}"
    return [
        scn(f"{bid}: {label} placed on stone, walk-through (no collision)", bid, [attrs[0]], [
            ground(), {"tp": [1, 1, 1]}, {"wait": 20}, {"state": "position.1", "save": "y0"},
            place(bid), {"wait": 20}, {"tp": [1, 1, 1]}, {"wait": 20},
            {"state": "position.1", "save": "y1"}, {"expect_value": "$y1 <= $y0 + 0.01"},
            expect(meta_block),
        ]),
        scn(f"{bid}: {label} item places it when used on stone", bid, [attrs[1]], [
            ground(), {"give": meta_block, "count": 1}, {"use": meta_block, "on": [1, 0, 1], "face": "up"},
            {"wait": 5}, one(bid),
        ]),
        scn(f"{bid}: {label} breaks into exactly one item when its support is removed", bid, [attrs[3]], [
            {"command": "gamemode survival"}, ground(), place(bid), one(bid), {"break": [1, 0, 1]}, {"command": "gamemode spectator"}, {"wait": 20},
            expect("air"), {"expect_entity": [f"minecraft:item,nbt={{Item:{{id:\"rustbm:{bid}\"}}}}", "==1"], "radius": 8},
        ]),
        scn(f"{bid}: {label} stays on a full face on its side", bid, [attrs[0]], [
            {"setblock": [0, 1, 1, "minecraft:stone"]}, place(bid), {"wait": 20}, expect(meta_block),
        ]),
        scn(f"{bid}: {label} is held by a piston and breaks when the piston is removed", bid, [attrs[0]], [
            {"command": "gamemode survival"}, {"setblock": [0, 1, 1, "minecraft:piston[facing=east]"]}, place(bid),
            {"wait": 20}, expect(meta_block), {"break": [0, 1, 1]}, {"command": "gamemode spectator"}, {"wait": 20}, expect("air"),
            {"expect_entity": [f"minecraft:item,nbt={{Item:{{id:\"rustbm:{bid}\"}}}}", "==1"], "radius": 8},
        ]),
        scn(f"{bid}: {label} is not held by a torch beside it", bid, [attrs[3]], [
            {"setblock": [3, 1, 1, "minecraft:stone"]}, place(bid), {"wait": 5}, expect(meta_block),
            {"setblock": [2, 1, 1, "minecraft:wall_torch[facing=west]"]}, {"wait": 20}, expect("air"),
            {"expect_entity": [f"minecraft:item,nbt={{Item:{{id:\"rustbm:{bid}\"}}}}", "==1"], "radius": 8},
        ]),
        scn(f"{bid}: {label} keeps only its metadata across a reload", bid, [attrs[4]], [
            ground(), place(bid), one(bid), {"reload_chunk": True}, one(bid), expect(meta_block),
        ]),
    ]


def block_entry(bid, name, java, shape, facing, faces, gui, energy, attrs, scenarios):
    entry = {"id": bid, "name": name, "java": java, "facing": facing,
             "faces": faces, "gui": gui, "energy": energy, "attributes": attrs, "scenarios": scenarios}
    if shape is not None:
        entry["shape"] = shape
    return entry


def item_entry(iid, name, java, sprite, use, attrs, scenarios, max_stack=None, extra=None):
    entry = {"id": iid, "name": name, "java": java, "sprite": sprite, "use": use,
             "attributes": attrs, "scenarios": scenarios}
    if max_stack is not None:
        entry["max_stack"] = max_stack
    if extra:
        entry.update(extra)
    return entry


PD_T = [3, 1, 3]
PD_START = [{"build": {"layers": [["SSSSSSS"] * 7], "key": {"S": "minecraft:stone"}, "at": [0, 0, 0]}}, {"tp": [3, 1, 5]}]


def merge(p, nbt):
    return {"ctl": ["command", "data merge block {x} {y} {z} " + nbt], "at": p}


def keep_powered(nbt, ticks=80):
    """Steady power: a detector clears its joules at each check, so merge again every 10 ticks."""
    return [step for _ in range(ticks // 10) for step in (merge(PD_T, nbt), {"wait": 10})]


def floor_button():
    """A glass button on the stone floor: the stock button's face is set, so the click hits its top."""
    return {"setblock": [1, 1, 1, "rustbm:glass_button[face=floor,facing=north]"]}


def lamp_lit(p):
    return {"expect_block": p + ["lit[^a-z]+true"]}


def lamp_unlit(p):
    return {"expect_block": p + ["lit[^a-z]+false"]}


def lamp_beside(x, y, z):
    """A redstone lamp on its own stone: its lit state shows the signal."""
    return [{"setblock": [x, y - 1, z, "minecraft:stone"]}, {"setblock": [x, y, z, "minecraft:redstone_lamp"]}]


def with_ic2(s):
    """The wrench exists only with the other mod."""
    s["with"] = ["inrustrialcraft_2"]
    return s


def scn_for(name, bids, covers, steps, level=None):
    d = scn(name, bids[0], covers, steps, level=level)
    d["for"] = bids
    return d


def build():
    out = {}

    # glass pressure plate: BBuoLiPan extends BlockPressurePlate; unpressed bounds (1/16, 0, 1/16)-(15/16, 1/16, 15/16) = [1,0,1,15,1,15].
    out["glass_pressure_plate"] = block_entry(
        "glass_pressure_plate", "Glass Pressure Plate", "BBuoLiPan", [1, 0, 1, 15, 1, 15], "none",
        {"all": f"{BLOCKS}#0"}, None, None, PLATE, [
            scn("glass plate lies on a floor and drops nothing", "glass_pressure_plate", [PLATE[0]], [
                {"command": "gamemode survival"}, ground(), place("glass_pressure_plate"), expect("glass_pressure_plate"),
                {"break": [1, 1, 1]}, {"wait": 5}, {"expect_entity": ["minecraft:item", "==0"], "radius": 3},
                {"expect_item": ["rustbm:glass_pressure_plate", "==0"]},
            ]),
            scn("glass plate is pressed by a mob and releases 10 ticks later", "glass_pressure_plate", [PLATE[1]], [
                ground(), place("glass_pressure_plate"), *lamp_beside(2, 1, 1), {"summon": "minecraft:pig", "at": [1, 2, 1]},
                {"wait": 30}, lamp_lit([2, 1, 1]), {"command": "kill @e[type=minecraft:pig]"},
                {"command": "kill @e[type=minecraft:item,distance=..40]"},  # its meat would hold the plate down
                {"wait": 5}, lamp_lit([2, 1, 1]), {"wait": 30}, lamp_unlit([2, 1, 1]),
            ]),
            scn("glass plate keeps no state across a reload", "glass_pressure_plate", [PLATE[2]], [
                ground(), place("glass_pressure_plate"), one("glass_pressure_plate"), {"reload_chunk": True},
                one("glass_pressure_plate"),
            ]),
        ])

    out["glass_button"] = block_entry(
        "glass_button", "Glass Button", "BEnNiu", [5, 0, 6, 11, 2, 10], "none",
        {"all": f"{BLOCKS}#0"}, None, None, BUTTON, [
            scn("glass button is a transparent cube that drops nothing", "glass_button", [BUTTON[0]], [
                {"command": "gamemode survival"}, ground(), place("glass_button"), expect("glass_button"),
                {"break": [1, 1, 1]}, {"wait": 5}, {"expect_entity": ["minecraft:item", "==0"], "radius": 3},
                {"expect_item": ["rustbm:glass_button", "==0"]},
            ]),
            scn("glass button is pressed by a click and releases after its press time", "glass_button", [BUTTON[1]], [
                ground(), floor_button(), *lamp_beside(2, 1, 1),
                {"ctl": ["look-at", "{x}.5", "{y}.1", "{z}.5"], "at": [1, 1, 1]}, {"wait": 5},
                {"ctl": ["mouse", "right", "click"]}, {"wait": 5},
                {"expect_block": [1, 1, 1, "powered[^a-z]+true"]}, lamp_lit([2, 1, 1]), {"wait": 80},
                {"expect_block": [1, 1, 1, "powered[^a-z]+false"]}, lamp_unlit([2, 1, 1]),
            ]),
            scn("glass button is pressed by an arrow", "glass_button", [BUTTON[1]], [
                ground(), floor_button(), *lamp_beside(2, 1, 1),
                {"summon": "minecraft:arrow", "at": [1, 3, 1], "nbt": "{Motion:[0.0d,-0.5d,0.0d]}"},
                {"wait": 5}, {"expect_block": [1, 1, 1, "powered[^a-z]+true"]},
                {"wait": 5}, lamp_lit([2, 1, 1]),
            ]),
        ])

    out["spikes"] = block_entry(
        "spikes", "Spikes", "BZha meta 0", [0, 0, 0, 16, 8, 16], "none",
        {"all": f"{BLOCKS}#1"}, None, None, SPIKE,
        spike_scenarios("spikes", SPIKE, "spikes") + [
            scn("spikes hurt a mob that stands in them", "spikes", [SPIKE[2]], [
                ground(), place("spikes"), pig(), pig_health("h1"), {"wait": 20},
                pig_health("h2"), {"expect_value": "$h1 > $h2"},
            ]),
        ])

    out["poison_spikes"] = block_entry(
        "poison_spikes", "Poison Spikes", "BZha meta 1", [0, 0, 0, 16, 8, 16], "none",
        {"all": f"{BLOCKS}#2"}, None, None, POISON,
        spike_scenarios("poison_spikes", POISON, "poison spikes") + [
            scn("poison spikes poison the player who steps in them", "poison_spikes", [POISON[2]], [
                ground(), place("poison_spikes"), {"tp": [1, 1, 1]}, {"wait": 20}, {"expect_effect": "poison"},
            ]),
            scn("poison spikes poison a mob that stands in them", "poison_spikes", [POISON[2]], [
                ground(), place("poison_spikes"), pig(), {"wait": 20},
                {"ctl": ["command", "data get entity @e[tag=icbm_probe,limit=1]"], "expect": "poison"},
            ]),
        ])

    out["flammable_spikes"] = block_entry(
        "flammable_spikes", "Flammable Spikes", "BZha meta 2", [0, 0, 0, 16, 8, 16], "none",
        {"all": f"{BLOCKS}#3"}, None, None, FLAME,
        spike_scenarios("flammable_spikes", FLAME, "flammable spikes") + [
            scn("flammable spikes set a mob on fire for 7 s", "flammable_spikes", [FLAME[2]], [
                ground(), place("flammable_spikes"), pig(),
                {"wait": 10}, {"data": {"entity": "@e[tag=icbm_probe,limit=1]", "path": "Fire"}, "save": "f"},
                {"expect_value": "$f >= 100"},
            ]),
        ])

    # proximity detector: machine cube; faces from Textures (bottom 7, top 8, four sides 9). Sizes and the
    # power side are not in the spec (GuiBase xSize/ySize, base class), so gui.size and energy.in are left out.
    out["proximity_detector"] = block_entry(
        "proximity_detector", "Proximity Detector", "BYinGanQi", "full", "none",
        {"top": f"{BLOCKS}#8", "bottom": f"{BLOCKS}#7", "side": f"{BLOCKS}#9"},
        {"title": "Proximity Detector", "slots": [], "gauges": []},
        {"role": "consumer", "out": []}, PROX, [
            scn("proximity detector is one placeable block", "proximity_detector", [PROX[0]], [
                ground(), place("proximity_detector"), expect("proximity_detector"),
            ]),
            scn("proximity detector right-click opens its screen", "proximity_detector", [PROX[2]], [
                ground(), place("proximity_detector"), {"photo": "before"}, {"interact": [1, 1, 1]}, {"wait": 10},
                {"ctl": ["state"], "at": [0, 0, 0], "expect": '"screen": "container"'},
                {"expect_photo": {"name": "open", "diff_from": "before", "region": [0, 0, 1, 1]}},
            ]),
            scn("proximity detector mode button changes the mode it saves", "proximity_detector", [PROX[3]], [
                ground(), place("proximity_detector"), {"interact": [1, 1, 1]}, {"wait": 10},
                {"click_at": [95, 125], "size": [176, 166]}, {"wait": 5},
                {"expect_data": [1, 1, 1, "mode\\D+1\\b"]}, {"reload_chunk": True},
                {"expect_data": [1, 1, 1, "mode\\D+1\\b"]},
            ]),
            scn("proximity detector powered, outputs redstone when a mob is in its box", "proximity_detector", [PROX[1]],
                PD_START + [{"setblock": PD_T + ["rustbm:proximity_detector"]}, merge(PD_T, "{{joules:400000}}"),
                            *lamp_beside(4, 1, 3),
                            {"summon": "minecraft:pig", "at": [3, 4, 3]}, *keep_powered("{{joules:400000}}"), lamp_lit([4, 1, 3])]),
            scn("proximity detector powers the blocks on both sides while something is detected", "proximity_detector", [PROX[4]],
                PD_START + [{"setblock": PD_T + ["rustbm:proximity_detector"]}, merge(PD_T, "{{joules:400000}}"),
                            *lamp_beside(4, 1, 3), *lamp_beside(2, 1, 3),
                            {"summon": "minecraft:pig", "at": [3, 4, 3]},
                            *keep_powered("{{joules:400000}}"), lamp_lit([4, 1, 3]), lamp_lit([2, 1, 3])]),
            scn("proximity detector keeps its frequency across a reload", "proximity_detector", [PROX[3]],
                PD_START + [{"setblock": PD_T + ["rustbm:proximity_detector"]}, merge(PD_T, "{{frequency:1234}}"),
                            {"reload_chunk": True}, {"expect_data": [3, 1, 3, "frequency\\D+1234"]}]),
            scn("proximity detector does not light for a disrupter of another frequency", "proximity_detector", [PROX[5]],
                PD_START + [{"setblock": PD_T + ["rustbm:proximity_detector"]}, merge(PD_T, "{{joules:400000,frequency:1234}}"),
                            *lamp_beside(4, 1, 3),
                            {"give": "rustbm:signal_disrupter[custom_data={frequency:9999,joules:500}]", "count": 1},
                            {"wait": 80}, lamp_unlit([4, 1, 3])], level=4),
            scn_for("proximity detector in include mode detects a carrier of its frequency", ["proximity_detector", "signal_disrupter"],
                    [PROX[5], FREQ[2]], PD_START + [{"setblock": PD_T + ["rustbm:proximity_detector"]}, merge(PD_T, "{{joules:400000,frequency:1234}}"),
                *lamp_beside(4, 1, 3),
                {"give": "rustbm:signal_disrupter[custom_data={frequency:1234,joules:500}]", "count": 1},
                *keep_powered("{{joules:400000,frequency:1234,inverted:1b}}"), lamp_lit([4, 1, 3])], level=4),
        ])

    out["camouflage"] = block_entry(
        "camouflage", "Camouflage", "BYinXing", "full", "none",
        {"all": f"{BLOCKS}#11"}, None, None, CAMO, [
            scn("camouflage is a placeable non-opaque cube", "camouflage", [CAMO[0]], [
                ground(), place("camouflage"), expect("camouflage"),
            ]),
            scn("camouflage copies the stone it is clicked with and keeps the stack", "camouflage", [CAMO[1]], [
                {"command": "gamemode survival"}, ground(), place("camouflage"), {"give": "minecraft:stone", "count": 1},
                {"use": "minecraft:stone", "on": [1, 1, 1]}, {"wait": 5},
                {"expect_data": [1, 1, 1, "copied_block.{0,4}minecraft:stone"]},
                # The server's stack: the client shows its own guess until the next inventory update.
                {"data": {"entity": "@s", "path": "SelectedItem.count"}, "save": "n"}, {"expect_value": "$n == 1"},
            ]),
            scn("camouflage is not copied from glass or a slab", "camouflage", [CAMO[1]], [
                ground(), place("camouflage"), {"give": "minecraft:glass", "count": 1},
                {"use": "minecraft:glass", "on": [1, 1, 1]}, {"give": "minecraft:smooth_stone_slab", "count": 1},
                {"use": "minecraft:smooth_stone_slab", "on": [1, 1, 1]}, {"wait": 5},
                {"ctl": ["command", "data get block {x} {y} {z}"], "at": [1, 1, 1], "expect": "(?s)^(?!.*(glass|slab)).*$"},
            ]),
            scn("camouflage copying stone looks unlike its own picture", "camouflage", [CAMO[2]], [
                *PD_START, {"setblock": PD_T + ["rustbm:camouflage"]},
                {"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": PD_T}, {"wait": 10}, {"photo": "own"},
                {"give": "minecraft:stone", "count": 1}, {"use": "minecraft:stone", "on": PD_T}, {"wait": 10},
                {"expect_photo": {"name": "copy", "diff_from": "own", "region": [0.3, 0.3, 0.7, 0.7]}},
            ]),
            with_ic2(scn("camouflage wrench turns the clicked face to glass and back", "camouflage", [CAMO[3]], [
                ground(), place("camouflage"), {"setblock": [0, 0, 1, "minecraft:stone"]}, {"tp": [0, 1, 1]}, {"wait": 10},
                {"give": "inrustrialcraft_2:wrench", "count": 1}, {"hold": "inrustrialcraft_2:wrench"},
                {"use": "inrustrialcraft_2:wrench", "on": [1, 1, 1], "face": "up"}, {"wait": 5},
                {"expect_data": [1, 1, 1, "glass_up\\D+1"]},
                {"use": "inrustrialcraft_2:wrench", "on": [1, 1, 1], "face": "up"}, {"wait": 5},
                {"expect_data": [1, 1, 1, "glass_up\\D+0"]},
            ])),
            with_ic2(scn("camouflage sneak wrench turns its collision off, the player falls through, and back", "camouflage", [CAMO[3]], [
                *PD_START, {"setblock": PD_T + ["rustbm:camouflage"]},
                {"give": "inrustrialcraft_2:wrench", "count": 1}, {"hold": "inrustrialcraft_2:wrench"},
                {"tp": [3, 2, 3]}, {"wait": 20}, {"state": "position.1", "save": "s0"}, {"expect_value": "$s0 > 1.5"},
                {"tp": [3, 1, 4]}, {"key": "shift", "action": "down"}, {"use": "inrustrialcraft_2:wrench", "on": PD_T, "face": "up"},
                {"key": "shift", "action": "up"}, {"wait": 5}, {"expect_block": PD_T + ["solid[^a-z]+false"]},
                {"tp": [3, 2, 3]}, {"wait": 20}, {"state": "position.1", "save": "s1"}, {"expect_value": "$s1 < 1.5"},
                {"tp": [3, 1, 4]}, {"key": "shift", "action": "down"}, {"use": "inrustrialcraft_2:wrench", "on": PD_T, "face": "up"},
                {"key": "shift", "action": "up"}, {"wait": 5}, {"expect_block": PD_T + ["solid[^a-z]+true"]},
            ])),
            with_ic2(scn("camouflage keeps its copy, face flags and collision across a reload", "camouflage", [CAMO[4]], [
                ground(), place("camouflage"), {"give": "minecraft:stone", "count": 1},
                {"use": "minecraft:stone", "on": [1, 1, 1]}, {"setblock": [0, 0, 1, "minecraft:stone"]}, {"tp": [0, 1, 1]}, {"wait": 10},
                {"give": "inrustrialcraft_2:wrench", "count": 1},
                {"hold": "inrustrialcraft_2:wrench"}, {"use": "inrustrialcraft_2:wrench", "on": [1, 1, 1], "face": "up"},
                {"key": "shift", "action": "down"}, {"use": "inrustrialcraft_2:wrench", "on": [1, 1, 1], "face": "up"},
                {"key": "shift", "action": "up"}, {"wait": 5}, {"reload_chunk": True},
                {"expect_data": [1, 1, 1, "copied_block.{0,4}minecraft:stone"]}, {"expect_data": [1, 1, 1, "glass_up\\D+1"]},
                {"expect_block": [1, 1, 1, "solid[^a-z]+false"]},
            ])),
            scn("camouflage has no inventory", "camouflage", [CAMO[5]], [
                ground(), place("camouflage"), {"setblock": [1, 2, 1, "minecraft:hopper[facing=down]"]},
                {"insert": [1, 2, 1, "minecraft:stone", 1]}, {"wait": 20}, {"expect_container": [1, 2, 1, "minecraft:stone", "==1"]},
            ]),
        ])

    out["multiblock_filler"] = block_entry(
        "multiblock_filler", "MultiBlock filler", "bJia", "full", "none", {}, None, None, FILLER, [
            scn("multiblock filler is placed as a block", "multiblock_filler", [FILLER[0]], [
                ground(), place("multiblock_filler"), expect("multiblock_filler"),
            ]),
            scn("breaking a multiblock filler drops nothing", "multiblock_filler", [FILLER[2]], [
                {"command": "gamemode survival"}, ground(), place("multiblock_filler"), {"break": [1, 1, 1]}, {"wait": 5},
                {"expect_entity": ["minecraft:item", "==0"], "radius": 3},
                {"expect_item": ["rustbm:multiblock_filler", "==0"]},
            ]),
            scn("right click on a filler with no main block does nothing", "multiblock_filler", [FILLER[3]], [
                ground(), place("multiblock_filler"), {"interact": [1, 1, 1]}, {"wait": 5},
                one("multiblock_filler"),
            ]),
            scn("multiblock filler holds no inventory", "multiblock_filler", [FILLER[5]], [
                ground(), place("multiblock_filler"), {"setblock": [1, 2, 1, "minecraft:hopper[facing=down]"]},
                {"insert": [1, 2, 1, "minecraft:stone", 1]}, {"wait": 20}, {"expect_container": [1, 2, 1, "minecraft:stone", "==1"]},
            ]),
            scn("breaking a filler breaks its launcher platform and all its cells", "multiblock_filler", [FILLER[2]], [
                {"setblock": [2, -1, 2, "minecraft:stone"]}, place("launcher_platform_t1", 2, 0, 2), {"wait": 10},
                {"command": "gamemode survival"}, {"break": [1, 1, 2]}, {"command": "gamemode spectator"}, {"wait": 5},
                {"expect_blocks": [1, 0, 1, 3, 2, 3, "rustbm:launcher_platform_t1", "==0"]},
                {"expect_blocks": [1, 0, 1, 3, 2, 3, "rustbm:multiblock_filler", "==0"]},
                {"expect_entity": ["minecraft:item,nbt={Item:{id:\"rustbm:launcher_platform_t1\"}}", "==1"], "radius": 8},
            ]),
            scn("right click on a filler opens its launcher platform's screen", "multiblock_filler", [FILLER[3]], [
                {"setblock": [2, -1, 2, "minecraft:stone"]}, place("multiblock_filler", 1, 1, 2), place("launcher_platform_t1", 2, 0, 2), {"wait": 10},
                {"expect_block": [1, 1, 2, "rustbm:multiblock_filler"]},
                {"photo": "closed"}, {"interact": [1, 1, 2]}, {"wait": 10},
                {"expect_photo": {"name": "open", "diff_from": "closed", "region": [0.3, 0.2, 0.7, 0.8]}},
            ]),
            scn("a filler's main survives a reload; a lone filler with no main survives too", "multiblock_filler", [FILLER[4]], [
                {"setblock": [2, -1, 2, "minecraft:stone"]}, place("multiblock_filler", 1, 1, 2), place("launcher_platform_t1", 2, 0, 2), {"wait": 10},
                ground(5, 1, 5), place("multiblock_filler", 5, 1, 5), {"wait": 5},
                {"reload_chunk": True}, {"wait": 10},
                expect("multiblock_filler", 5, 1, 5),
                {"photo": "closed"}, {"interact": [1, 1, 2]}, {"wait": 10},
                {"expect_photo": {"name": "open", "diff_from": "closed", "region": [0.3, 0.2, 0.7, 0.8]}},
            ]),
            scn("breaking one of two side-by-side platforms leaves the other whole", "multiblock_filler", [FILLER[6]], [
                {"setblock": [2, -1, 2, "minecraft:stone"]}, place("launcher_platform_t1", 2, 0, 2),
                # The second one's cells lie past the test floor, in the terrain: a platform needs them all free.
                {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~ ~-1 ~1 ~2 ~1 minecraft:air"], "at": [6, 0, 2]},
                {"setblock": [6, -1, 2, "minecraft:stone"]}, place("launcher_platform_t1", 6, 0, 2), {"wait": 10},
                {"break": [1, 1, 2]}, {"wait": 5},
                {"expect_block": [6, 0, 2, "rustbm:launcher_platform_t1"]},
                {"expect_blocks": [5, 0, 2, 7, 2, 2, "rustbm:multiblock_filler", "==6"]},
            ], level=4),
        ])

    out["sulfur_ore"] = block_entry(
        "sulfur_ore", "Sulfur Ore", "BLiu", "full", "none", {"all": f"{BLOCKS}#10"}, None, None, ORE, [
            scn("sulfur ore is placed as a cube", "sulfur_ore", [ORE[0]], [
                ground(), place("sulfur_ore"), expect("sulfur_ore"),
            ]),
            scn("sulfur ore smelts to 4 sulfur in a furnace", "sulfur_ore", [ORE[2], SULFUR[1]], [
                ground(), {"setblock": [1, 1, 1, "minecraft:furnace[facing=north]"]},
                {"insert": [1, 1, 1, "rustbm:sulfur_ore", 1]}, {"insert": [1, 1, 1, "minecraft:coal", 1]},
                {"wait": 300}, {"expect_container": [1, 1, 1, "rustbm:sulfur", "==4"]},
            ]),
            scn("sulfur ore breaks into 3 to 5 sulfur with a pickaxe", "sulfur_ore", [ORE[1]], [
                {"command": "gamemode survival"}, ground(), place("sulfur_ore"), {"hold": "minecraft:iron_pickaxe"},
                {"break": [1, 1, 1]}, {"wait": 5}, {"expect_item": ["rustbm:sulfur", ">=3"]},
            ]),
        ])

    out["sulfur"] = item_entry(
        "sulfur", "Sulfur", "ItemID1 3901", f"{ITEMS}#1", None, SULFUR, [
            scn("sulfur is an item", "sulfur", [SULFUR[0]], [
                {"give": "rustbm:sulfur", "count": 1}, {"expect_item": ["rustbm:sulfur", ">=1"]},
            ]),
        ], max_stack=64)

    out["poison_powder"] = item_entry(
        "poison_powder", "Poison Powder", "ItemID2 3900", f"{ITEMS}#0", None, POWDER, [
            scn("poison powder is an item", "poison_powder", [POWDER[0]], [
                {"give": "rustbm:poison_powder", "count": 1}, {"expect_item": ["rustbm:poison_powder", ">=1"]},
            ]),
        ], max_stack=64)

    out["antidote"] = item_entry(
        "antidote", "Antidote", "ItemID3 3902", f"{ITEMS}#2", "drink: clears the player's potion effects",
        ANTIDOTE, [
            scn("antidote is an item", "antidote", [ANTIDOTE[0]], [
                {"give": "rustbm:antidote", "count": 1}, {"expect_item": ["rustbm:antidote", ">=1"]},
            ]),
            *[s for s in [craft("antidote", [ANTIDOTE[2].split(": ", 1)[1]])] if s],
            scn("drinking an antidote clears poison", "antidote", [ANTIDOTE[1]], [
                {"command": "effect give @s minecraft:poison 30 0"}, {"wait": 5}, {"expect_effect": "poison"},
                {"give": "rustbm:antidote", "count": 1}, {"hold": "rustbm:antidote"},
                {"ctl": ["use-item", "--hold", "1.7"], "at": [0, 0, 0]}, {"wait": 5},  # held: a tap drinks nothing
                {"expect_effect": "^(?!.*poison)"},
            ]),
        ], max_stack=32)

    out["signal_disrupter"] = item_entry(
        "signal_disrupter", "Signal Disrupter", "ItemID10 3909", f"{ITEMS}#7",
        "right-click opens the frequency screen (GUI id 5)", DISRUPT, [
            scn("two signal disrupters take two slots", "signal_disrupter", [DISRUPT[0]], [
                {"command": "clear @s rustbm:signal_disrupter"}, {"give": "rustbm:signal_disrupter", "count": 2}, {"wait": 5},
                {"ctl": ["inventory"], "expect": "(?s)rustbm:signal_disrupter.*rustbm:signal_disrupter"},
            ]),
            scn("signal disrupter right-click opens the frequency screen", "signal_disrupter", [DISRUPT[1]], [
                {"give": "rustbm:signal_disrupter", "count": 1}, {"hold": "rustbm:signal_disrupter"},
                {"photo": "before"}, {"use_item": True}, {"wait": 10},
                {"expect_photo": {"name": "open", "diff_from": "before", "region": [0, 0, 1, 1]}},
            ]),
            scn("signal disrupter holds 80000 J and drains 1 J per tick in the inventory", "signal_disrupter", [DISRUPT[2]], [
                {"give": "rustbm:signal_disrupter[custom_data={joules:80000}]", "count": 1},
                {"hold": "rustbm:signal_disrupter"},
                {"command": "data get entity @s SelectedItem", "save": {"name": "j0", "regex": "joules\\D+(\\d+)"}},
                {"expect_value": "$j0 >= 79000"}, {"wait": 100},
                {"command": "data get entity @s SelectedItem", "save": {"name": "j1", "regex": "joules\\D+(\\d+)"}},
                {"expect_value": "$j0 - $j1 >= 50"},
            ]),
            scn("signal disrupter keeps its frequency in the stack NBT", "signal_disrupter", [DISRUPT[5]], [
                {"give": "rustbm:signal_disrupter[custom_data={frequency:1234}]", "count": 1},
                {"hold": "rustbm:signal_disrupter"},
                {"command": "data get entity @s SelectedItem", "save": {"name": "f", "regex": "frequency\\W+(\\d+)"}},
                {"expect_value": "$f == 1234"},
            ]),
            scn_for("signal disrupter of a detector's frequency is detected by it", ["proximity_detector", "signal_disrupter"],
                    [DISRUPT[6], FREQ[2]], PD_START + [{"setblock": PD_T + ["rustbm:proximity_detector"]}, merge(PD_T, "{{joules:400000,frequency:1234}}"),
                *lamp_beside(4, 1, 3),
                {"give": "rustbm:signal_disrupter[custom_data={frequency:1234,joules:500}]", "count": 1},
                # Exclude mode (the default) leaves the carrier of its frequency alone; Include mode sees only that carrier.
                *keep_powered("{{joules:400000,frequency:1234}}"), lamp_unlit([4, 1, 3]),
                *keep_powered("{{joules:400000,frequency:1234,inverted:1b}}"), lamp_lit([4, 1, 3])], level=4),
        ], max_stack=1, extra={"energy": "IC2 electric item, 25 V, 80000 J max",
                               "features": [{"id": "frequency_key", "attributes": FREQ}]})

    out["radioactive_block"] = block_entry(
        "radioactive_block", "Radioactive Block", "ZhuYao#init; atomicscience/api/BlockRadioactive", "full", "none",
        {"all": f"{BLOCKS}#4"}, None, None, RADIO, [
            scn("radioactive block is placed as a cube", "radioactive_block", [RADIO[0]], [
                ground(), place("radioactive_block"), expect("radioactive_block"),
            ]),
            scn("radioactive block drops itself as one item when broken", "radioactive_block", [RADIO[0]], [
                {"command": "gamemode survival"}, ground(), place("radioactive_block"), {"hold": "minecraft:iron_pickaxe"},
                {"break": [1, 1, 1]}, {"tp": [1, 1, 1]}, {"wait": 20}, {"expect_item": ["rustbm:radioactive_block", "==1"]},
            ]),
        ])

    # the decay stage of a nuclear blast (nuclear.rs) sets stone to radioactive block; a 81 x 81 floor gives the ring beyond it
    decay = scn("radioactive block: the decay of a nuclear explosive sets stone to it", "radioactive_block",
                ["L4: the decay blast (decayLand, id 29) sets stone (3%) to it (blasts_waves decay blast)"], [
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-40 ~ ~-40 ~40 ~ ~40 minecraft:stone"], "at": [0, 0, 0]},
        {"remove": [1, 1, 1]}, {"setblock": [1, 1, 1, "rustbm:nuclear_explosives"]}, {"wait": 5},
        {"give": "minecraft:flint_and_steel", "count": 1}, {"use": "minecraft:flint_and_steel", "on": [1, 1, 1]},
        {"wait": 600}, {"expect_blocks": [-40, 0, -40, 40, 0, 40, "rustbm:radioactive_block", ">=1"]},
    ], level=4)
    out["radioactive_block"]["scenarios"].append(decay)

    # the same blast over three floors with no stone: grass (west), sand (north-east), tilled field (south-east);
    # each quadrant must get a radioactive block, so only the grass, sand and field rules can have set one
    floors = scn("radioactive block: the decay of a nuclear explosive sets grass, sand and tilled field to it", "radioactive_block",
                 [RADIO[2]], [
        # stone under it, or the sand falls
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-40 ~-1 ~-40 ~40 ~-1 ~40 minecraft:stone"], "at": [0, 0, 0]},
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-40 ~ ~-40 ~-1 ~ ~40 minecraft:grass_block"], "at": [0, 0, 0]},
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~-40 ~40 ~ ~-1 minecraft:sand"], "at": [0, 0, 0]},
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~40 ~ ~40 minecraft:farmland"], "at": [0, 0, 0]},
        {"tp": [3, 1, 3]},
        {"remove": [1, 1, 1]}, {"setblock": [1, 1, 1, "rustbm:nuclear_explosives"]}, {"wait": 5},
        {"expect_blocks": [-40, 0, -40, -1, 0, 40, "minecraft:grass_block", ">=1"]},
        {"give": "minecraft:flint_and_steel", "count": 1}, {"use": "minecraft:flint_and_steel", "on": [1, 1, 1]},
        {"wait": 600}, {"expect_blocks": [-40, 0, -40, -1, 0, 40, "rustbm:radioactive_block", ">=1"]},
        {"expect_blocks": [0, 0, -40, 40, 0, -1, "rustbm:radioactive_block", ">=1"]},
        {"expect_blocks": [0, 0, 0, 40, 0, 40, "rustbm:radioactive_block", ">=1"]},
    ], level=4)
    out["radioactive_block"]["scenarios"].append(floors)

    # worldgen: two stone beds with an air column between; only the one with lava above it may get sulfur ore
    ore_lava = {"name": "sulfur_ore: generates in stone only next to lava (place feature in a lava bed and a bed without)",
                "level": 1, "covers": ["generates in stone only next to lava (sulfur ore generation)"],
                "steps": [{"build": {"layers": [["SSSSSSS"] * 7], "key": {"S": "minecraft:stone"}, "at": [0, 0, 0]}},
                          {"build": {"layers": [["SSSSSSS"] * 7], "key": {"S": "minecraft:stone"}, "at": [8, 0, 0]}},
                          {"setblock": [3, 1, 3, "minecraft:lava"]}, {"wait": 5},
                          {"ctl": ["command", "place feature rustbm:ore_sulfur {x} {y} {z}"], "at": [3, 0, 3]},
                          {"ctl": ["command", "place feature rustbm:ore_sulfur {x} {y} {z}"], "at": [11, 0, 3]},
                          {"wait": 5}, {"expect_blocks": [0, 0, 0, 6, 0, 6, "rustbm:sulfur_ore", ">=1"]},
                          {"expect_blocks": [8, 0, 0, 14, 0, 6, "rustbm:sulfur_ore", "==0"]}]}
    out["sulfur_ore"]["scenarios"].append(ore_lava)

    # EMP part only: a copied camouflage with a face flag, an EMP tower pulsed beside it, then no copy and no flags.
    # Part two (no copy hides faces against the same block) is its own attribute and stays uncovered: no photo step compares two blocks.
    emp_camo = {"name": "camouflage: an EMP pulse clears a camouflage's copy and face flags", "level": 4,
                "covers": ["an EMP clears the copy and all face flags"],
                "steps": [{"command": "gamemode survival"}, ground(), place("camouflage"),
                          {"ctl": ["command", "data merge block {x} {y} {z} {glass_up:1b}"], "at": [1, 1, 1]},
                          {"give": "minecraft:stone", "count": 1}, {"use": "minecraft:stone", "on": [1, 1, 1]}, {"wait": 5},
                          {"expect_data": [1, 1, 1, "copied_block.{0,4}minecraft:stone"]},
                          {"setblock": [4, 1, 1, "rustbm:emp_tower"]}, {"wait": 10},
                          {"ctl": ["command", "data merge block {x} {y} {z} {joules:1000000,radius:10}"], "at": [4, 1, 1]},
                          {"wait": 5},
                          # the copy and the flag are there before the pulse, so the cleared check cannot pass on nothing
                          {"ctl": ["command", "data get block {x} {y} {z}"], "at": [1, 1, 1], "expect": "copied_block"},
                          {"ctl": ["command", "data get block {x} {y} {z}"], "at": [1, 1, 1], "expect": "glass_up\\D+1"},
                          {"setblock": [3, 1, 1, "minecraft:redstone_block"]}, {"wait": 20}, {"setblock": [3, 1, 1, "minecraft:air"]},
                          {"wait": 5},
                          # absent or 0b: the pulse clears the copy and the flags, 0b is the cleared flag
                          {"ctl": ["command", "data get block {x} {y} {z}"], "at": [1, 1, 1],
                           "expect": "(?s)^(?!.*copied_block)(?!.*glass_up:1b).*$"}]}
    out["camouflage"]["scenarios"].append(emp_camo)
    # middle-click pick on a filler: the hand is empty, so the item in the hand after the pick can only come from the pick
    pick = scn("multiblock filler: a middle-click pick on a filler gives the main block's item", "multiblock_filler", [FILLER[1]], [
        {"command": "gamemode creative"}, {"command": "clear @s"}, {"tp": [1, 1, 0]},
        {"setblock": [2, -1, 2, "minecraft:stone"]}, place("multiblock_filler", 1, 1, 2), place("launcher_platform_t1", 2, 0, 2), {"wait": 10},
        {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [1, 1, 2]}, {"wait": 5},
        {"ctl": ["mouse", "middle", "click"], "at": [0, 0, 0]}, {"wait": 10},
        {"expect_item": ["rustbm:launcher_platform_t1", "==1"]}, {"expect_item": ["rustbm:multiblock_filler", "==0"]},
    ])
    out["multiblock_filler"]["scenarios"].append(pick)

    # smelting: the sulfur item's own copy of the furnace scenario that the sulfur ore's file holds
    smelt = next(s for s in out["sulfur_ore"]["scenarios"] if SULFUR[1].split(": ", 1)[1] in s["covers"])
    out["sulfur"]["scenarios"].append({**smelt, "for": ["sulfur"], "covers": [SULFUR[1].split(": ", 1)[1]],
                                       "name": "sulfur: smelting output of sulfur_ore"})
    if flame := craft("flammable_spikes", SULFUR[3].split(": ", 1)[1]):
        out["sulfur"]["scenarios"].append({**flame, "for": ["sulfur"]})
    # craft() only matches rustbm:<id> results, and gunpowder_coal makes minecraft:gunpowder: its steps are written here
    sulfur_item = tag_item("c:dusts/sulfur")
    if sulfur_item:
        coal_cells = {slot: sulfur_item for slot in range(9) if slot != 4} | {4: "minecraft:coal"}
        coal_steps = [{"setblock": [0, 0, 0, "minecraft:crafter[orientation=up_north]"]}, {"setblock": [0, 1, 0, "minecraft:chest"]}]
        coal_steps += [{"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {item}"], "at": [0, 0, 0]}
                       for slot, item in sorted(coal_cells.items())]
        coal_steps += [{"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"wait": 20},
                       {"expect_container": [0, 1, 0, "minecraft:gunpowder", "==3"]}]
        others = sorted({sulfur_item.split(":")[0]} - {"rustbm", "minecraft"})
        coal = {"for": ["sulfur"], "name": "sulfur: gunpowder_coal crafted from its recipe", "level": 4,
                "covers": [SULFUR[2].split(": ", 1)[1]], "steps": coal_steps} | ({"with": others} if others else {})
        out["sulfur"]["scenarios"].append(coal)
    if shaped := craft("poison_powder", POWDER[1].split(": ", 1)[1]):
        out["poison_powder"]["scenarios"].append(shaped)
    if spikes := craft("poison_spikes", POWDER[2].split(": ", 1)[1]):
        out["poison_powder"]["scenarios"].append({**spikes, "for": ["poison_powder"]})

    typed = scn("signal disrupter frequency typed in its screen is kept in the stack", "signal_disrupter", [DISRUPT[3]], [
        {"give": "rustbm:signal_disrupter", "count": 1}, {"hold": "rustbm:signal_disrupter"},
        {"use_item": True}, {"wait": 10}, {"click_at": [100, 56], "size": [176, 166]}, {"wait": 5},
        {"ctl": ["type", "1234"], "at": [0, 0, 0]}, {"wait": 5}, {"key": "escape"}, {"wait": 5},
        {"command": "data get entity @s SelectedItem", "save": {"name": "f", "regex": "frequency\\W+(\\d+)"}},
        {"expect_value": "$f == 1234"},
    ])
    out["signal_disrupter"]["scenarios"].append(typed)
    # The field takes four characters, so a fifth digit is dropped, and a minus is not a digit.
    clamp = {"name": "signal disrupter frequency keeps at most four digits, never above 9999", "level": 4,
             "covers": ["frequency clamped to 0 to 9999"],
             "steps": [{"give": "rustbm:signal_disrupter", "count": 1}, {"hold": "rustbm:signal_disrupter"},
                       {"use_item": True}, {"wait": 10}, {"click_at": [100, 56], "size": [176, 166]}, {"wait": 5},
                       {"ctl": ["type", "-12345"], "at": [0, 0, 0]}, {"wait": 5}, {"key": "escape"}, {"wait": 5},
                       {"command": "data get entity @s SelectedItem", "save": {"name": "f", "regex": "frequency\\W+(\\d+)"}},
                       {"expect_value": "$f == 1234"}]}
    out["signal_disrupter"]["scenarios"].append(clamp)

    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    data = build()
    for bid, entry in data.items():
        (OUT / f"{bid}.json").write_text(json.dumps(entry, indent=2) + "\n", encoding="utf-8")
        print(bid, len(entry["attributes"]), len(entry["scenarios"]))


if __name__ == "__main__":
    main()
