#!/usr/bin/env python3
"""Writes planning/mods/rustbm.contract/<id>.json for the missile items (writer a).

One function per attribute family, looped over the kinds (KINDS, SPECIALS). The attribute lines
of each id are read at run time from planning/mods/rustbm.features.json; a covers entry names one
line by a part of its text (line() fails unless exactly one line matches). A line is covered
only when the scenario's steps check all of what it says. The rest stay open; OPEN lists why.
Entities, the rocket launcher and the launcher blocks belong to other writers' files: not written here.
"""
import json
import re
from pathlib import Path

from gen_craft import RECIPES, craft
from gen_contracts_launchers import FIRE_PANEL, STORE, aim, merge, place, stone, wait

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "rustbm.contract"
FEATURES = ROOT / "planning" / "mods" / "rustbm.features.json"
NS = "rustbm:"
KIT_SPRITE = "rustbm/textures/items.png#32"
TAG = "minecraft:item_display,tag=icbm_missile"
PLATFORM = "rustbm:launcher_platform_t1"
MISSILE = "@e[type=item_display,tag=icbm_missile,limit=1,sort=nearest]"
# The landing pad: stone x 29..35, z -1..5, y -2..0 (top at y 0); the blast point is (32,0,2) on it; a pig tagged victim stands on it.
PIG_SEL = "minecraft:pig,tag=victim"
PIG = "@e[type=pig,tag=victim,limit=1]"
# The target is a block corner, so a missile strikes the block north of it, (32,0,1), at about (32.98,0.99,1.98).
GONE = [{"expect_block": [32, 0, 1, "air"]}, {"expect_blocks": [31, 0, 1, 33, 0, 3, "minecraft:stone", "<9"]}]
HOLE = [{"expect_block": [32, 0, 1, "air"]}, {"expect_block": [32, -1, 1, "air"]}]
RING = [{"expect_blocks": [30, 0, 0, 34, 0, 4, "minecraft:stone", "<25"]}]
# Wait after the redstone (the missile lands about 30 ticks after it); the big kinds take longer.
WAIT = {"thermobaric": 120, "hypersonic": 120, "anti_gravitational": 120, "nuclear": 150, "exothermic": 150,
        "endothermic": 150, "ender": 300}
# A nuclear blast clears the pad over time: its check waits long enough for the whole blast to finish.
WAIT["nuclear"] = 400
PLATFORM_KINDS = ("antimatter", "red_matter")  # refused by the cruise launcher: a tier 3 platform fires them


def pig_hurt():
    return [{"data": {"entity": PIG, "path": "Health"}, "save": "h"}, {"expect_value": "$h < 10"}]


def pig_hit():
    """Hurt or killed: no pig is left with its full 10 health."""
    return [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,nbt={{Health:10.0f}},distance=..40]"],
             "at": [32, 1, 2], "expect": "(?s)^(?!.*Count: [1-9])"}]


def pig_pulled():
    """The pig starts at (35.5,1,5.5), outside this box on both axes; only a pull towards the blast brings it in."""
    return [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,dx=10,dy=14,dz=10]"],
             "at": [24, -6, -6], "expect": "Count: [1-9]"}]


def pig_gone():
    return [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,distance=..12]"],
             "at": [32, 1, 2], "expect": "(?s)^(?!.*Count: [1-9])"}]


def pig_away(d):
    return [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,distance=..%d]" % d],
             "at": [32, 1, 2], "expect": "(?s)^(?!.*Count: [1-9])"}]


# What must be seen on the pad after the blast, per kind (EMP and rejuvenation: nothing on the pad to see, left open).
LANDING = {
    "condensed": GONE,
    "shrapnel": pig_hit(),
    "incendiary": [{"expect_block": [32, 1, 2, "fire"]}],
    "chemical": pig_hurt(),
    "anvil": pig_hit(),
    "repulsive": GONE + pig_away(4),
    "attractive": GONE + pig_pulled(),
    "fragmentation": GONE,
    "contagious": pig_gone(),
    "sonic": GONE,
    "breaching": HOLE,
    "thermobaric": GONE,
    "nuclear": GONE,
    "exothermic": RING,
    "endothermic": RING,
    "hypersonic": GONE,
    # They come some 230 ticks after the launch (the flight, then 161 ticks of blast) and teleport about at once.
    "ender": [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=enderman,distance=..40]"],
               "at": [32, 1, 2], "expect": "Count: [1-9]"}],
    "anti_gravitational": GONE,
    "antimatter": GONE,
    "red_matter": GONE,
    "emp": [{"data": [30, 1, 5, "joules"], "save": "e"}, {"expect_value": "$e == 0"}],  # the wave drains the joules of a tile in 50 blocks
    "rejuvenation": [{"expect_block": [32, 5, 2, "minecraft:air"]}],  # the chunk is regenerated: the stone placed above the pad goes
}
SECTIONS = ("entities", "items", "features", "blocks", "multiblocks")

# Kind = meta 0..21 of the ItDaoDan item; meta below 13 is fired by the hand-held launcher.
KINDS = ["condensed", "shrapnel", "incendiary", "chemical", "anvil", "repulsive",
         "attractive", "fragmentation", "contagious", "sonic", "breaching",
         "rejuvenation", "thermobaric", "nuclear", "emp", "exothermic",
         "endothermic", "anti_gravitational", "ender", "hypersonic", "antimatter",
         "red_matter"]
HAND_KINDS = 13

# (id, meta, name, java)
SPECIALS = [
    ("missile_module", 0, "Missile module", "rustbm/zhapin/daodan/ItTeBieDaoDan.java"),
    ("anti_ballistic_missile", 1, "Anti ballistic missile", "rustbm/zhapin/daodan/ItTeBieDaoDan.java"),
    ("cluster_missile", 2, "Cluster missile", "rustbm/zhapin/daodan/ItTeBieDaoDan.java"),
    ("nuclear_cluster_missile", 3, "Nuclear cluster missile", "rustbm/zhapin/daodan/ItTeBieDaoDan.java"),
    ("homing_missile", 4, "Homing missile", "rustbm/zhapin/daodan/ItTeBieDaoDan.java"),
]

# Attribute families that no step can check yet; the report names the reason for each.
OPEN = {
    "identity": "item id, ItemID and texture index: no step reads the item's model or sprite",
    "stack": "max stack 1 needs a readback of one slot; no verified slot number for the hotbar",
    "model": "the drawn model and texture: only expect_photo could show it, not used here",
    "blast": "the explosion: a landing 40 blocks away needs an absolute target; steps only offset from the origin",
    "recipe": "the recipe: contract-check compares it with the recipe files; no craft step",
    "tracker": "homing: the tracker item id is not in the features, no step can give it",
    "ban": "banned spots: no step sets the ban flags or a protected spot",
}


def feat(item_id):
    """The attribute lines of one id, as written in the features file."""
    data = json.loads(FEATURES.read_text(encoding="utf-8"))
    for sec in SECTIONS:
        v = data.get(sec)
        if isinstance(v, dict) and item_id in v:
            return v[item_id]["attributes"]
        if isinstance(v, list):
            for e in v:
                if isinstance(e, dict) and e.get("id") == item_id:
                    return e["attributes"]
    raise SystemExit("no features entry for " + item_id)


def strip(attr):
    """A covers entry is the attribute text without its level tag ("L2: ")."""
    return re.sub(r"^L\d+:\s*", "", attr)


def line(attrs, needle):
    hits = [a for a in attrs if needle in a]
    assert len(hits) == 1, (needle, hits)
    return strip(hits[0])


# The harness clears only the plot: a hill just behind it stops an upward shot (p13f: every plot that failed lay in one).
# Two boxes, a fill takes 32768 blocks at most; no hill of the test world reaches 100 above the plots.
CLIMB_CLEAR = [{"command": "execute at @s run fill ~-1 ~ ~ ~1 ~64 ~64 minecraft:air"},
               {"command": "execute at @s run fill ~-1 ~60 ~30 ~1 ~100 ~100 minecraft:air"}]


def launch_steps(item, joules=100000, survival=False, pitch=0):
    """Hold a launcher charged with joules (its saved charge), right-click it with one missile."""
    # The data step searches within 32 blocks of the origin, so the player stands near it when firing.
    return ([{"command": "gamemode survival"}] if survival else []) + [
        {"tp": [1, 1, 1]},
        {"give": NS + "rocket_launcher[custom_data={joules:%d}]" % joules, "count": 1},
        {"give": NS + item, "count": 1},
        {"hold": NS + "rocket_launcher"},
        # Along +z, whatever the scenario before looked at; a flight that goes far is fired upwards, over the hills.
        {"command": "tp @s ~ ~ ~ 0 %d" % pitch},
        {"wait": 5},
        *(CLIMB_CLEAR if -90 < pitch < 0 else []),
        {"use_item": True},
    ]


def pos_y(name, axis=1):
    """The missile's height (or its x, z: `axis`), read by a command: the harness ignores radius on data steps and turns sort=nearest into its own 32-block box."""
    return {"command": "execute at @s run data get entity @e[type=item_display,tag=icbm_missile,limit=1,distance=..400] Pos[%d]" % axis,
            "save": {"name": name, "regex": r"(-?\d+\.?\d*)[bdfsL]?\s*$"}}


def fire_steps(item):
    """Within 3 ticks of the use: the tagged missile exists and flies straight along the look; the charge is spent (5000 J); the item is used up."""
    return launch_steps(item, 100000, True, -45) + [
        {"expect_entity": [TAG, "==1"], "radius": 400},
        pos_y("y0"), pos_y("z0", 2),
        {"wait": 3},
        pos_y("y1"), pos_y("z1", 2),
        # the player looks 45 degrees up along +z, and the missile flies along the look
        {"expect_value": "$z1 > $z0 + 0.5"}, {"expect_value": "$y1 > $y0 + 0.5"},
        {"data": {"entity": "@s", "path": "SelectedItem.components.\"minecraft:custom_data\".joules"}, "save": "j"},
        {"expect_value": "$j == %d" % (100000 - 5000)},
        {"expect_item": [NS + item, "==0"]},
    ]


def refuse_steps(item):
    """A missile the hand-held launcher does not scan: no flight, and the item stays in the inventory."""
    return launch_steps(item, 100000) + [{"wait": 40}, {"expect_entity": [TAG, "==0"], "radius": 120},
                                         {"expect_item": [NS + item, "==1"]}]


def module_use_steps(item):
    """Right-click with the ingredient held: nothing is launched and the item is not used."""
    return [{"command": "clear @s " + NS + item}, {"hold": NS + item, "count": 1}, {"use_item": True}, {"wait": 40},
            {"expect_entity": [TAG, "==0"], "radius": 120}, {"expect_item": [NS + item, "==1"]}]


def fire_family(iid, attrs):
    """L2: the hand-held launcher fires a kind below 13, and the kind line says so."""
    return {"name": iid + ": the hand-held launcher fires it", "level": 2,
            "covers": [line(attrs, "L2: fired by the hand-held"), line(attrs, "right click launches a missile of kind")],
            "steps": fire_steps(iid)}


def refuse_family(iid, attrs):
    """L2: specials and kinds from 13 are not fired by the hand-held launcher."""
    hits = [a for a in attrs if "not fired by the hand-held" in a or "does not fire specials" in a]
    assert len(hits) == 1, (iid, hits)
    return {"name": iid + ": the hand-held launcher does not fire it", "level": 2,
            "covers": [strip(h) for h in hits], "steps": refuse_steps(iid)}


def persist_family(iid, attrs):
    """L5: the item id is kept in a platform's missile slot through a chunk reload."""
    return {"name": iid + ": the missile item is kept in a platform through a chunk reload", "level": 5,
            "covers": [line(attrs, "saved with the item stack")],
            "steps": [{"setblock": [2, 0, 2, PLATFORM]}, {"wait": 20},
                      {"ctl": ["command", "data merge block {x} {y} {z} {{Items:[{{Slot:0b,id:\"rustbm:%s\",count:1}}]}}" % iid],
                       "at": [2, 0, 2]},
                      {"wait": 5}, {"expect_data": [2, 0, 2, iid]},
                      {"reload_chunk": True}, {"wait": 10}, {"expect_data": [2, 0, 2, iid]}]}


# The flight runs 400 blocks along +z from the launch cell: its chunks stay loaded (x 1..2, z 1..401).


def pos_far(name, axis):
    """Like pos_y, with the selector reaching 600 blocks: the missile is far out along +z."""
    return {"command": "execute at @s run data get entity @e[type=minecraft:item_display,tag=icbm_missile,limit=1,distance=..600] Pos[%d]" % axis,
            "save": {"name": name, "regex": r"(-?\d+\.?\d*)[bdfsL]?\s*$"}}


def flight_family(iid):
    """A fired missile keeps flying beyond the loaded chunks: at 5 blocks a tick it is past z 1222 after 55 ticks."""
    return {"name": iid + ": a fired missile keeps flying beyond the loaded chunks", "level": 3, "covers": [],
            "steps": fire_steps(iid) + [{"wait": 55}, {"expect_entity": [TAG, "==1"], "radius": 600},
                                        # The missile flies along +z (launch_steps looks south), so compare z, not y.
                                        pos_far("z2", 2), {"expect_value": "$z2 > 1222"},
                                        {"wait": 3},
                                        pos_far("z3", 2),
                                        {"expect_value": "$z3 != $z2"},
                                        {"command": "kill @e[type=minecraft:item_display,tag=icbm_missile]"}]}


def stack_family(iid, attrs):
    """L1: two of it are two stacks (the inventory dump lists the id twice); empty when the id has no such line."""
    if not any("stacks to 1" in x for x in attrs):
        return []
    return [{"name": iid + ": two of it take two slots", "level": 1, "covers": [line(attrs, "stacks to 1")],
             "steps": [{"command": "clear @s " + NS + iid}, {"give": NS + iid, "count": 2}, {"wait": 5},
                       {"ctl": ["inventory"], "expect": "(?s)" + NS + iid + ".*" + NS + iid}]}]


def module_family(iid, attrs):
    """L2: the missile module is an ingredient only; using it does nothing."""
    return {"name": iid + ": using it launches nothing and keeps the item", "level": 2,
            "covers": [line(attrs, "no use; ingredient only")], "steps": module_use_steps(iid)}


# The sheet of each special's model (RDaoDan.specialModels); the nuclear cluster has the cluster's. The kinds' are in KIND_SHEETS.
SPECIAL_SHEETS = {"anti_ballistic": "AntiBallistic", "cluster": "Cluster", "nuclear_cluster": "Cluster", "homing": "Homing"}
# The kinds whose sheet has another name than the kind (RDaoDan.models).
KIND_SHEETS = {"condensed": "Conventional", "thermobaric": "Ion", "exothermic": "Conflagration", "anti_gravitational": "AntiGravity",
               "emp": "EMP"}


def sprite_of(iid):
    """A missile is drawn as a 3D model from its own sheet; the module is a flat icon."""
    if iid == "missile_module":
        return KIT_SPRITE
    kind = iid.removesuffix("_missile")
    sheet = SPECIAL_SHEETS.get(kind) or KIND_SHEETS.get(kind) or kind.title().replace("_", "")
    return "rustbm/textures/Missile%s.png" % sheet


def item_file(iid, name, java, use, meta, sc):
    attrs = feat(iid)
    return {"id": iid, "name": name, "java": java, "sprite": sprite_of(iid), "max_stack": 1, "durability": None,
            "use": use, "attributes": attrs, "scenarios": sc(iid, attrs, meta)}


def pad_steps(pig=(35, 1, 5)):
    """The player stands off to the side (creative); the pad and the pig are built before the launch."""
    # The pad's chunk is force loaded first. The fill was at literal 29..35 (not the test origin): "That position is not loaded".
    return [{"tp": [14, 4, -6]},
            {"ctl": ["command", "execute positioned {x} {y} {z} run forceload add ~ ~"], "at": [32, 0, 2]}, {"wait": 20},
            {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-3 ~-2 ~-3 ~3 ~ ~3 minecraft:stone"], "at": [32, 0, 2]},
            # A neighbour's scenario can leave blocks above the pad: those are cleared so the landing decides alone.
            {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-3 ~1 ~-3 ~3 ~3 ~3 minecraft:air"], "at": [32, 0, 2]},
            {"ctl": ["command", "summon pig {x}.5 {y} {z}.5 {{Tags:[\"victim\"]}}"], "at": list(pig)}, {"wait": 10},
            {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,distance=..12]"],
             "at": [32, 1, 2], "expect": "Count: [1-9]"}]


def flight_steps(total):
    """The launch spends the charge (the missile is in flight: the arc is 160 blocks high, so no data read reaches it)."""
    return [{"expect_entity": [TAG, "==1"], "radius": 400},
            {"data": [2, 1, 2, "joules"], "save": "jl"}, {"expect_value": "$jl < 800000"},
            {"wait": total - 15}]


def cruise_steps(iid, kind, extra=()):
    """A cruise launcher at (2,1,2) fires at the target (32,1,2), 30 blocks away. extra is set up after the pad is cleared."""
    # The flight takes 30 ticks (span 100 x 0.3): the missile is looked for right after the launch, with no wait.
    # Fragments start 0.1 under the burst, so one on the pad buries them all: those kinds burst in light blocks above the pad
    # (any block ends the flight; cobwebs would hold the fragments).
    high = kind in ("shrapnel", "anvil")
    webs = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~ ~2 ~1 minecraft:light"], "at": [31, 1, 1]}]
    # An anvil only hits what it falls on: its pig stands beside the burst. Shrapnel hits nothing in its first 5 ticks.
    return pad_steps((33, 1, 3) if kind == "anvil" else (35, 1, 5)) + (webs if high else []) + list(extra) + [{"setblock": [2, 0, 2, "minecraft:stone"]},
            {"remove": [2, 1, 2]}, {"remove": [2, 2, 2]},
            {"setblock": [2, 1, 2, NS + "cruise_launcher"]}, {"wait": 20},
            {"ctl": ["command", "data merge block {x} {y} {z} {{joules:800000}}"], "at": [2, 1, 2]},
            {"ctl": ["command", "data merge block {x} {y} {z} {{Items:[{{Slot:0b,id:\"%s%s\",count:1}}]}}" % (NS, iid)], "at": [2, 1, 2]},
            {"ctl": ["command", "execute positioned {x} {y} {z} run data merge block ~-30 ~%d ~ {{target:[I;{x},{y},{z}]}}" % (-1 if high else 0)],
             "at": [32, 2 if high else 1, 2]},
            {"ctl": ["command", "execute positioned {x} {y} {z} run forceload add ~ ~"], "at": [32, 1, 2]},
            {"wait": 20}, {"setblock": [2, 1, 3, "minecraft:redstone_block"]}, {"wait": 3}] + flight_steps(WAIT.get(kind, 80))


def platform_steps(iid):
    """A tier 3 platform with its tier 3 frame and panel, aimed at (32,0,2) on the pad (y 0 is the pad's top)."""
    return pad_steps() + [{"ctl": ["command", "execute positioned {x} {y} {z} run forceload add ~ ~"], "at": [32, 0, 2]},
                          place("launcher_support_frame_t3", 2, 0, 1), place("launcher_platform_t3", 2, 0, 2),
                          place("launcher_control_panel_t3", 2, 0, 3), wait(20),
                          # A ballistic target's y is the height above the ground to burst at: 0 is an impact.
                          {"ctl": ["command", "execute positioned {x} {y} {z} run data merge block ~-30 ~ ~1 {{target:[I;{x},0,{z}]}}"],
                           "at": [32, 0, 2]}, merge([2, 0, 3], "{{joules:%d}}" % STORE[2]),
                          merge([2, 0, 2], "{{Items:[{{Slot:0b,id:\"%s%s\",count:1}}]}}" % (NS, iid)), wait(20)] + FIRE_PANEL + \
        [{"expect_container": [2, 0, 2, NS + iid, "==0"]}, wait(400)]


def landing_family(iid, attrs, kind):
    """L3: the kind's missile flies to a point on the pad and the blast shows there (flight and blast both seen)."""
    # The EMP's victim is set up after the pad is cleared: the pad's air fill covers x 29..35, y 1..3, z -1..5.
    victim = [place("cruise_launcher", 30, 1, 5), wait(20), merge([30, 1, 5], "{{joules:800000}}")] if kind == "emp" else []
    if kind in PLATFORM_KINDS:
        steps = platform_steps(iid)
    else:
        steps = cruise_steps(iid, kind, victim)
    if kind == "ender":  # peaceful removes the endermen it spawns
        steps = [{"command": "difficulty easy"}, {"command": "time set day"}, {"command": "kill @e[type=enderman]"},
                 {"ctl": ["command", "execute positioned {x} {y} {z} unless entity @e[type=enderman,distance=..40] run say NONE"],
                  "at": [32, 1, 2], "expect": "NONE"}] + steps
    pre = {"rejuvenation": [stone(32, 5, 2)]}
    steps = pre.get(kind, []) + steps
    steps += LANDING[kind] + [{"ctl": ["command", "execute positioned {x} {y} {z} run forceload remove ~ ~"], "at": [32, 1, 2]}]
    return {"name": iid + ": a launcher fires it at the pad and the blast shows there", "level": 3,
            "covers": [line(attrs, "flies as the kind's DaoDan"), line(attrs, "explodes through ZhaPin kind " + kind)],
            "steps": steps}


def recipe_family(iid, attrs, needle):
    """The recipe line, made in a vanilla crafter from the real recipe; no scenario when it cannot be made yet."""
    scenario = craft(iid, [line(attrs, needle)])
    return [scenario] if scenario else []


def world_ban(verb, what):
    """A ban (or unban) of the whole world for one carrier word: the missile flag, or the kind's <kind>_explosives."""
    return {"command": "rustbm %s -30000000 -64 -30000000 30000000 319 30000000 %s" % (verb, what)}


def ban_family(iid, kind, meta, attrs):
    """L3: a missile in flight in a banned spot drops as its item, for the missile flag and for the kind's own flag.
    Two flights: the second is a fresh launch of the same missile (the first one is gone)."""
    hand = meta < HAND_KINDS
    item = NS + iid

    def first():
        if hand:
            return launch_steps(iid, 100000, True, -90)
        if kind in PLATFORM_KINDS:  # the platform's panel fires it; the steps before the panel are the setup
            return platform_steps(iid)[:-(len(FIRE_PANEL) + 2)] + FIRE_PANEL
        return cruise_steps(iid, kind)[:-len(flight_steps(0))]

    def again():
        if hand:
            return launch_steps(iid, 100000, True, -90)
        if kind in PLATFORM_KINDS:
            # The panel fires when its redstone comes on: the first launch's block goes first.
            return [{"setblock": [2, 1, 3, "minecraft:air"]}, wait(5), merge([2, 0, 3], "{{joules:%d}}" % STORE[2]),
                    merge([2, 0, 2], "{{Items:[{{Slot:0b,id:\"%s\",count:1}}]}}" % item), wait(20)] + FIRE_PANEL
        return [{"setblock": [2, 1, 3, "minecraft:air"]}, {"wait": 5},
                {"ctl": ["command", "data merge block {x} {y} {z} {{Items:[{{Slot:0b,id:\"%s\",count:1}}]}}" % item],
                 "at": [2, 1, 2]},
                # The first launch set the cruise launcher's charge to 0: the second one is charged again, or it never leaves its pad.
                {"ctl": ["command", "data merge block {x} {y} {z} {{joules:800000}}"], "at": [2, 1, 2]},
                {"setblock": [2, 1, 3, "minecraft:redstone_block"]}]

    return {"name": iid + ": a banned spot drops the flying missile as its item", "level": 3,
            "covers": [line(attrs, "a banned spot (missile flag or ban_%s)" % kind)],
            "steps": flight_ban(first(), "missile") + flight_ban(again(), kind + "_explosives")}


def flight_ban(launch, word):
    # A flight can be over in 30 ticks: everything slow comes before the launch, and it flies at 5 ticks a second until the ban.
    # control: a summoned item is seen by this selector; then cleared, so any item found after the ban is the one dropped
    # A blast an earlier scenario left running would break this one's launcher.
    return [{"command": "rustbm lag 1000"}] + launch[:-1] + [{"command": "kill @e[type=minecraft:item,distance=..400]"},
            {"summon": "minecraft:item", "at": [6, 2, 6], "nbt": "{Item:{id:\"minecraft:stone\",count:1}}"},
            {"expect_entity": ["minecraft:item", ">=1"], "radius": 400},
            {"command": "kill @e[type=minecraft:item,distance=..400]"},
            # A spectator cannot pick up the item that drops beside the launcher, and cannot use the item: spectator only after the fire.
            {"command": "tick rate 5"}, launch[-1], {"command": "gamemode spectator"},
            {"expect_entity": [TAG, "==1"], "radius": 400}, world_ban("ban", word), {"wait": 3}, {"command": "tick rate 60"},
            {"expect_entity": [TAG, "==0"], "radius": 400}, {"expect_entity": ["minecraft:item", ">=1"], "radius": 400},
            world_ban("unban", word), {"command": "gamemode survival"}]


def special_ban(iid, attrs):
    """L3: a special in flight in a spot banned for missiles drops as its item; a platform fires it (the cruise launcher refuses it)."""
    launch = platform_steps(iid)[:-(len(FIRE_PANEL) + 2)] + FIRE_PANEL
    return {"name": iid + ": a banned spot drops the flying missile as its item", "level": 3,
            "covers": [line(attrs, "a banned spot drops the missile back as this item")], "steps": flight_ban(launch, "missile")}


def module_entity(iid, attrs):
    """L3: a missile module in the hand makes no flight and no entity."""
    return {"name": iid + ": held and used, it makes no flight and no entity", "level": 3,
            "covers": [line(attrs, "no flight, no entity")], "steps": module_use_steps(iid)}


def module_recipes(iid, attrs):
    """L3: each missile recipe that takes a module uses it up. The recipes that need IC2 (its circuits) get a scenario that
    needs IC2; the rest run in a vanilla crafter. Both scenarios carry the attribute text."""
    text = line(attrs, "a module is consumed by each missile recipe")
    groups = {}
    for path in sorted(RECIPES.glob("*.json")):
        recipe = json.loads(path.read_text(encoding="utf-8"))
        result = recipe.get("result", {}).get("id", "")
        if not result.endswith("_missile") or "rustbm:missile_module" not in json.dumps(recipe):
            continue
        c = craft(result.split(":")[1], [])
        if c is None:
            continue
        steps = groups.setdefault(tuple(c.get("with", [])), [])
        # The redstone pulse fires the crafter only on a new edge: the last one is cleared before each recipe.
        steps += [{"setblock": [*cell, "minecraft:air"]} for cell in ((0, 0, 0), (0, 1, 0), (1, 0, 0))]
        steps += c["steps"] + [{"expect_container": [0, 0, 0, NS + "missile_module", "==0"]}]
    out = []
    for need, steps in sorted(groups.items()):
        s = {"name": "missile_module: the recipes that take one use it up (%s)" % (", ".join(need) or "no IC2"),
             "level": 3, "covers": [text], "steps": steps}
        if need:
            s["with"] = list(need)
        out.append(s)
    return out


def kind_scenarios(iid, attrs, meta):
    hand = meta < HAND_KINDS
    out = [fire_family(iid, attrs) if hand else refuse_family(iid, attrs), persist_family(iid, attrs), *stack_family(iid, attrs)]
    if hand:
        out.append(flight_family(iid))
    out += recipe_family(iid, attrs, "shapeless missile_module +")
    kind = iid[:-len("_missile")]
    out.append(ban_family(iid, kind, meta, attrs))
    if kind in LANDING:
        out.append(landing_family(iid, attrs, kind))
    if kind in EXTRA:
        out += EXTRA[kind](iid)
    return out


# ---- What a kind's blast or potion adds: Virus (contagious), Frost Bite (endothermic), anti-gravity, EMP --------
FLOOR_STONE = {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~6 ~ ~6 minecraft:stone"], "at": [0, 0, 0]}
FAR = {"tp": [40, 1, 40]}  # out of the mobs' and the blasts' reach
ABSENT = "(?s)^(?!.*Count: [1-9])"


def mob(kind, tag, at):
    """A NoAI mob with a tag, summoned at the origin offset `at`."""
    return {"summon": "minecraft:" + kind, "at": list(at), "nbt": "{NoAI:1b,Tags:[\"%s\"]}" % tag}


def sel(kind, tag):
    return "@e[type=%s,tag=%s,limit=1]" % (kind, tag)


def run(text, at=(0, 0, 0), expect=None):
    step = {"ctl": ["command", text], "at": list(at)}
    if expect:
        step["expect"] = expect
    return step


def health(entity, save):
    return {"data": {"entity": entity, "path": "Health"}, "save": save}


def effects_of(entity, expect):
    return run("data get entity %s active_effects" % entity, expect=expect)


def there(kind, at, radius=2):
    """A `Count: 1` line when an entity of `kind` stands within radius of the origin offset `at`."""
    return "execute positioned {x} {y} {z} if entity @e[type=%s,distance=..%d]" % (kind, radius), at


def virus_scenario(iid, name, kind, dst_before, dst_after):
    src, dst = sel("cow", "vsrc"), sel(kind, "vdst")
    return {"name": name, "level": 3, "covers": [],
            "steps": [{"command": "difficulty easy"}, FLOOR_STONE, FAR,
                      mob("cow", "vsrc", (2, 1, 2)), mob(kind, "vdst", (6, 1, 2)), {"wait": 10},
                      health(src, "h0"), dst_before(dst),
                      run("effect give %s rustbm:virus 30 0" % src, (2, 1, 2)), {"wait": 60},
                      health(src, "h1"), {"expect_value": "$h1 < $h0"},
                      dst_after(dst)]}


def virus_scenarios(iid):
    cow_before = lambda dst: effects_of(dst, "(?s)^(?!.*rustbm:virus)")
    cow_after = lambda dst: effects_of(dst, "(?s)(?=.*rustbm:virus)(?=.*minecraft:blindness)(?=.*minecraft:hunger)(?=.*minecraft:weakness)")
    pig_before = lambda dst: run(*there("zombified_piglin", (6, 1, 2), 12), expect=ABSENT)
    pig_after = lambda dst: run(*there("zombified_piglin", (6, 1, 2), 12), expect="Count: [1-9]")
    return [
        virus_scenario(iid, iid + ": Virus spreads to a cow within 13 blocks, with blindness, hunger and weakness; the infected loses health",
                       "cow", cow_before, cow_after),
        virus_scenario(iid, iid + ": Virus turns a pig within 13 blocks into a zombified piglin", "pig", pig_before, pig_after) | {"area": [10, 10]},
    ]


def frost_scenarios(iid):
    fire, ice, kill = sel("cow", "fbf"), sel("cow", "fbi"), sel("cow", "fbk")
    burn = {"name": iid + ": Frost Bite puts out a burning mob and the effect is gone", "level": 3, "covers": [],
            "steps": [{"command": "difficulty easy"}, FLOOR_STONE, FAR, mob("cow", "fbf", (2, 1, 2)), {"wait": 5},
                      run("attribute %s minecraft:max_health base set 40" % fire),
                      run("execute positioned {x} {y} {z} run data merge entity %s {{Health:30.0f,Fire:200s}}" % fire),
                      {"wait": 5}, {"data": {"entity": fire, "path": "Fire"}, "save": "f0"}, {"expect_value": "$f0 > 0"},
                      run("effect give %s rustbm:frost_bite 30 0" % fire, (2, 1, 2)), {"wait": 40},
                      {"data": {"entity": fire, "path": "Fire"}, "save": "f1"}, {"expect_value": "$f1 <= 0"},
                      effects_of(fire, "(?s)^(?!.*rustbm:frost_bite)")]}
    # The mob stands on ice (its feet's block is ice) and is not burning: the effect stays and it loses health.
    ice_hurt = {"name": iid + ": Frost Bite keeps on a mob that is not burning and hurts it on ice", "level": 3, "covers": [],
                "steps": [{"command": "difficulty easy"}, FLOOR_STONE, FAR, {"setblock": [3, 0, 3, "minecraft:ice"]},
                          mob("cow", "fbi", (3, 1, 3)), {"wait": 10},
                          run("attribute %s minecraft:max_health base set 100" % ice, (3, 1, 3)),
                          run("data merge entity %s {{Health:100f}}" % ice, (3, 1, 3)), {"wait": 2}, health(ice, "h0"),
                          run("effect give %s rustbm:frost_bite 30 0" % ice, (3, 1, 3)), {"wait": 25},
                          health(ice, "h1"), {"expect_value": "$h1 < $h0"},
                          effects_of(ice, "(?s)rustbm:frost_bite")]}
    # Under 6 health (3 hearts) the mob dies at Frost Bite's next act.
    dies = {"name": iid + ": Frost Bite kills a mob under 6 health", "level": 3, "covers": [],
            "steps": [{"command": "difficulty easy"}, FLOOR_STONE, FAR, mob("cow", "fbk", (5, 1, 5)), {"wait": 5},
                      run("execute positioned {x} {y} {z} run data merge entity %s {{Health:5.0f}}" % kill, (5, 1, 5)),
                      {"wait": 5}, health(kill, "k0"), {"expect_value": "$k0 < 6"},
                      run(*there("cow", (5, 1, 5), 2), expect="Count: [1-9]"),
                      run("effect give %s rustbm:frost_bite 30 0" % kill, (5, 1, 5)), {"wait": 25},
                      run(*there("cow", (5, 1, 5), 2), expect=ABSENT)]}
    return [burn, ice_hurt, dies]


def anti_gravity_scenario(iid):
    """A lit explosive on stone: its blast lifts floating blocks (tag icbm_flying_block) and they settle within 2401 calls."""
    flying = "minecraft:block_display,tag=icbm_flying_block"
    return [{"name": iid + ": the blast lifts stone as floating blocks and none floats after its 2401 ticks", "level": 3, "covers": [],
             "steps": [{"command": "difficulty easy"}, FLOOR_STONE, FAR,
                       {"setblock": [1, 1, 1, NS + "anti_gravitational_explosives"]}, {"wait": 5},
                       {"setblock": [2, 1, 1, "minecraft:redstone_block"]}, {"wait": 200},
                       {"expect_entity": [flying, ">=1"], "radius": 400},
                       {"wait": 2600},
                       # they rise past the build limit (320) before the end, so none can be seen as a block here
                       {"expect_entity": [flying, "==0"], "radius": 400}]}]


def emp_loaded_launcher(iid):
    """A cruise launcher at (2,1,2) holds the missile, charged; its target is the pad at (32,1,2)."""
    return [{"setblock": [2, 0, 2, "minecraft:stone"]}, {"remove": [2, 1, 2]}, {"remove": [2, 2, 2]},
            {"setblock": [2, 1, 2, NS + "cruise_launcher"]}, {"wait": 20}, merge([2, 1, 2], "{{joules:800000}}"),
            {"ctl": ["command", "data merge block {x} {y} {z} {{Items:[{{Slot:0b,id:\"%s%s\",count:1}}]}}" % (NS, iid)], "at": [2, 1, 2]},
            {"wait": 10}]


def emp_tower_charged(radius=50, joules=1000000):
    """An EMP tower at (1,1,1), full (1000000 J is full at 50 blocks, 2000000 J at 150); its redstone is at (0,1,1), off the launcher."""
    return [{"setblock": [1, 1, 1, NS + "emp_tower"]}, {"wait": 10}, merge([1, 1, 1], "{{joules:%d,radius:%d}}" % (joules, radius)), {"wait": 10}]


def emp_missile_scenarios(iid):
    flight = {"name": iid + ": an EMP in range of a missile in flight destroys it and drops it as an item, no crater", "level": 3,
              "covers": [],
              "steps": [FLOOR_STONE, *pad_steps(), *emp_loaded_launcher(iid), *emp_tower_charged(150, 2000000),
                        # Radius 150: the missile is 60 blocks out before the pulse can be fired.
                        {"ctl": ["command", "execute positioned {x} {y} {z} run kill @e[type=minecraft:item,distance=..40]"], "at": [17, 1, 2]},
                        {"ctl": ["command", "execute positioned {x} {y} {z} run data merge block ~-230 ~0 ~ {{target:[I;{x},{y},{z}]}}"], "at": [232, 1, 2]}, {"wait": 20},
                        {"setblock": [2, 1, 3, "minecraft:redstone_block"]}, {"wait": 6},
                        # A waiting missile has the same display, so the empty slot is what proves the launch.
                        {"expect_container": [2, 1, 2, NS + iid, "==0"]},
                        {"expect_entity": [TAG, "==1"], "radius": 400},
                        {"setblock": [0, 1, 1, "minecraft:redstone_block"]}, {"wait": 20},
                        {"expect_entity": [TAG, "==0"], "radius": 400},
                        {"expect_entity": ['minecraft:item,nbt={Item:{id:"%s%s"}}' % (NS, iid), "==1"], "radius": 400},
                        {"expect_block": [32, 0, 1, "minecraft:stone"]}]}
    kept = {"name": iid + ": a missile waiting in a launcher within 50 blocks of an EMP stays in its slot", "level": 3, "covers": [],
            # the loaded launcher shows its missile as a waiting body
            "steps": [FLOOR_STONE, *pad_steps(), *emp_loaded_launcher(iid), *emp_tower_charged(),
                      {"expect_container": [2, 1, 2, NS + iid, "==1"]}, {"expect_entity": [TAG, "==1"], "radius": 400},
                      {"setblock": [0, 1, 1, "minecraft:redstone_block"]}, {"wait": 20},
                      {"expect_container": [2, 1, 2, NS + iid, "==1"]}, {"expect_entity": [TAG, "==1"], "radius": 400}]}
    return [flight, kept]


def emp_discharge_scenario(iid):
    """The EMP empties the joules of the player's items in range: the held launcher and the one in the off hand."""
    held = "SelectedItem.components.\"minecraft:custom_data\".joules"
    off = "equipment.offhand.components.\"minecraft:custom_data\".joules"
    return [{"name": iid + ": an EMP in range empties the joules of the held and the off-hand rocket launcher", "level": 3, "covers": [],
             "steps": [FLOOR_STONE, {"tp": [4, 1, 4]}, {"command": "gamemode survival"},
                       {"setblock": [1, 1, 1, NS + "emp_tower"]}, {"wait": 10}, merge([1, 1, 1], "{{joules:1000000,radius:50}}"),
                       {"give": NS + "rocket_launcher[custom_data={joules:100000}]", "count": 1},
                       {"hold": NS + "rocket_launcher"},
                       {"command": "item replace entity @s weapon.offhand from entity @s weapon.mainhand"}, {"wait": 5},
                       {"data": {"entity": "@s", "path": held}, "save": "j0"}, {"expect_value": "$j0 == 100000"},
                       {"data": {"entity": "@s", "path": off}, "save": "o0"}, {"expect_value": "$o0 == 100000"},
                       {"setblock": [0, 1, 1, "minecraft:redstone_block"]}, {"wait": 20},
                       {"data": {"entity": "@s", "path": held}, "save": "j1"}, {"expect_value": "$j1 == 0"},
                       {"data": {"entity": "@s", "path": off}, "save": "o1"}, {"expect_value": "$o1 == 0"}]}]


EXTRA = {
    "contagious": virus_scenarios,
    "endothermic": frost_scenarios,
    "anti_gravitational": anti_gravity_scenario,
    "emp": lambda iid: emp_missile_scenarios(iid) + emp_discharge_scenario(iid),
}

CHILDREN_CAP = {"cluster_missile": 12, "nuclear_cluster_missile": 4}


def children_scenario(iid, attrs):
    """L3: the platform fires a cluster; its children are counted in the air while the parent is gone, never more than the cap.
    The children are out by the first sample (the descent tick varies, so the later samples check only the cap and the parent).
    A nuclear child is killed at the end, so no nuclear blast runs."""
    child_id = {"cluster_missile": "rustbm:condensed_missile", "nuclear_cluster_missile": "rustbm:nuclear_missile"}[iid]
    child = 'minecraft:item_display,tag=icbm_missile,nbt={item:{id:"%s"}}' % child_id
    parent = 'minecraft:item_display,tag=icbm_missile,nbt={item:{id:"%s%s"}}' % (NS, iid)
    cap = CHILDREN_CAP[iid]
    steps = platform_steps(iid)[:-(len(FIRE_PANEL) + 2)]
    # The split lasts a few ticks at a tick that varies, so the most children seen in any sample is what counts.
    steps += [{"command": "scoreboard objectives add icbm_c dummy"}, {"command": "scoreboard players set #most icbm_c 0"}] + FIRE_PANEL
    for _ in range(12):
        steps += [{"wait": 5}, {"command": "execute at @s store result score #now icbm_c if entity @e[type=%s,distance=..400]" % child},
                  {"command": "scoreboard players operation #most icbm_c > #now icbm_c"}]
    steps += [{"expect_entity": [parent, "==0"], "radius": 400},
              {"command": "scoreboard players get #most icbm_c", "save": {"name": "most", "regex": "has (\\d+)"}},
              {"expect_value": "$most >= 2"}, {"expect_value": "$most <= %d" % cap}]
    if iid == "nuclear_cluster_missile":
        steps += [{"ctl": ["command", "execute positioned {x} {y} {z} run kill @e[type=minecraft:item_display,tag=icbm_missile,distance=..400]"],
                   "at": [32, 1, 2]}, {"wait": 5}, {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==0"], "radius": 400}]
    return {"name": iid + ": on descent it releases children and vanishes silently, never more than the cap",
            "level": 3, "covers": [line(attrs, "then vanishes silently")], "steps": steps}


def tracker_lock(iid):
    """A missile waiting in a cruise launcher; a tracker that holds a pig sets the target, and the missile stays on its pad."""
    return {"name": iid + ": right-click with a tracker that holds a target sets the target while unlaunched", "level": 4,
            "covers": ["right-click with a tracker (ItGenZongQi) that holds a target sets the target while unlaunched"],
            "steps": pad_steps() + [
                # The pig is clicked first: it wanders off within the few dozen ticks the launcher takes to build.
                {"tp": [34, 1, 4]}, {"give": "rustbm:tracker[custom_data={joules:100000}]", "count": 1},
                {"hold": "rustbm:tracker"}, {"attack": "minecraft:pig", "radius": 4}, {"expect_message": "Now tracking"},
                {"setblock": [2, 0, 2, "minecraft:stone"]}, {"remove": [2, 1, 2]}, {"remove": [2, 2, 2]},
                {"tp": [1, 1, 3]}, {"setblock": [2, 1, 2, NS + "cruise_launcher"]}, {"wait": 20},
                {"ctl": ["command", "data merge block {x} {y} {z} {{joules:800000}}"], "at": [2, 1, 2]},
                {"ctl": ["command", "data merge block {x} {y} {z} {{Items:[{{Slot:0b,id:\"%s%s\",count:1}}]}}" % (NS, iid)], "at": [2, 1, 2]},
                {"wait": 10}, {"use": "rustbm:tracker", "on": [2, 1, 2]}, {"wait": 10},
                {"expect_message": "Missile target locked to:"}, {"expect_container": [2, 1, 2, NS + iid, "==1"]},
                {"expect_entity": [TAG, "==0"], "radius": 400}]}


def ab_setup(iid):
    """Two tier 3 platforms in line on the pad's side: the target (condensed) at z 2, the anti-ballistic at z 6, both aimed at the pad (32,0,2)."""
    aim = "execute positioned {x} {y} {z} run data merge block ~-30 ~ ~%d {{target:[I;{x},0,{z}]}}"
    return pad_steps() + [
        {"ctl": ["command", "execute positioned {x} {y} {z} run forceload add ~ ~"], "at": [32, 0, 2]},
        place("launcher_support_frame_t3", 2, 0, 1), place("launcher_platform_t3", 2, 0, 2), place("launcher_control_panel_t3", 2, 0, 3),
        place("launcher_support_frame_t3", 2, 0, 5), place("launcher_platform_t3", 2, 0, 6), place("launcher_control_panel_t3", 2, 0, 7),
        wait(20),
        {"ctl": ["command", aim % 1], "at": [32, 0, 2]}, {"ctl": ["command", aim % 5], "at": [32, 0, 2]},
        merge([2, 0, 3], "{{joules:%d}}" % STORE[2]), merge([2, 0, 7], "{{joules:%d}}" % STORE[2]),
        merge([2, 0, 2], "{{Items:[{{Slot:0b,id:\"%s%s\",count:1}}]}}" % (NS, "condensed_missile")),
        merge([2, 0, 6], "{{Items:[{{Slot:0b,id:\"%s%s\",count:1}}]}}" % (NS, iid)), wait(20),
    ]


def ab_control():
    """Without the anti-ballistic: the condensed missile flies from its platform and lands on the pad (the blast removes the stone)."""
    return {"name": "anti_ballistic_missile: control, a lone condensed missile from a platform lands on the pad", "level": 3, "covers": [],
            "steps": platform_steps("condensed_missile") + GONE}


def ab_intercept(iid):
    """With the anti-ballistic fired 4 ticks after the target: both are gone, the pad keeps its stone and the pig keeps its health."""
    return {"name": "anti_ballistic_missile: hunts the target missile within 30 blocks and both are gone with no blast on the pad", "level": 3, "area": [16, 16],
            "covers": ["hunts missiles within 30 blocks and detonates at 6.0 (see Missiles: anti-ballistic)"],
            "steps": ab_setup(iid) + [{"setblock": [2, 1, 3, "minecraft:redstone_block"]}, {"wait": 4},
                                      {"setblock": [2, 1, 7, "minecraft:redstone_block"]}, {"wait": 400},
                                      {"expect_block": [32, 0, 1, "minecraft:stone"]},
                                      {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,nbt={{Health:10.0f}},distance=..40]"],
                                       "at": [32, 1, 2], "expect": "Count: [1-9]"},
                                      # Only this test's own sky, pads to target: another test's missile may stand on its pad nearby.
                                      {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=minecraft:item_display,tag=icbm_missile,dx=60,dy=400,dz=60]"],
                                       "at": [-2, -2, -20], "expect": "Test failed"}]}


def special_scenarios(iid, attrs, meta):
    if iid == "missile_module":
        return [module_family(iid, attrs), module_entity(iid, attrs), *module_recipes(iid, attrs), *stack_family(iid, attrs)] + recipe_family(iid, attrs, "crafted as")
    children = [children_scenario(iid, attrs)] if iid in CHILDREN_CAP else []
    lock = [tracker_lock(iid)] if iid == "homing_missile" else []
    ab = [ab_control(), ab_intercept(iid)] if iid == "anti_ballistic_missile" else []
    return ([refuse_family(iid, attrs), persist_family(iid, attrs), special_ban(iid, attrs), *stack_family(iid, attrs)]
            + children + recipe_family(iid, attrs, "crafted as") + lock + ab)


def build():
    files = []
    for meta, kind in enumerate(KINDS):
        iid = kind + "_missile"
        use = ("right-click with the hand-held rocket launcher: launches a %s missile" % kind) if meta < HAND_KINDS else \
            "right-click does nothing: launched by platforms and cruise launchers only"
        files.append(item_file(iid, kind.replace("_", " ").capitalize() + " missile",
                               "rustbm/zhapin/daodan/ItDaoDan.java (meta %d)" % meta, use, meta, kind_scenarios))
    for iid, meta, name, java in SPECIALS:
        use = "ingredient only; no use" if iid == "missile_module" else "not fired by the hand-held launcher; see attributes"
        files.append(item_file(iid, name, java + " (meta %d)" % meta, use, meta, special_scenarios))
    return files


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    files = build()
    n_attr = n_cov = n_scen = 0
    for f in files:
        for s in f["scenarios"]:
            s.setdefault("for", [f["id"]])
        covered = {c for s in f["scenarios"] for c in s["covers"]}
        assert covered <= {strip(a) for a in f["attributes"]}, f["id"]
        n_attr += len(f["attributes"])
        n_cov += len(covered)
        n_scen += len(f["scenarios"])
        (OUT / f"{f['id']}.json").write_text(json.dumps(f, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"files {len(files)} attributes {n_attr} covered {n_cov} scenarios {n_scen}")


if __name__ == "__main__":
    main()
