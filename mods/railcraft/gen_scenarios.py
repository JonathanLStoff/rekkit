"""Adds to the contract files of Railcraft what a player finds each thing doing, and the scenarios that prove it; the
rest of a file is from gen_contract.py. `python mods/railcraft/gen_scenarios.py`

Tracks are tried on a line from west to east between two walls, with the game's detector rail at both ends: a cart that
stands there keeps its rail lit, so the lit end tells where the cart went."""

import importlib
import json
from pathlib import Path

MOD = "railcraft"
FOLDER = Path(__file__).resolve().parents[2] / "planning" / "mods" / f"{MOD}.contract"
LINE = [10, 6]
WEST, MIDDLE, EAST = 1, 4, 7
CART, STONE, POWER = "minecraft:minecart", "minecraft:stone", "minecraft:redstone_block"
RAIL = "minecraft:rail[shape=east_west]"
RIDING = '%s,nbt={Passengers:[{id:"minecraft:pig"}]}' % CART


def full(name):
    return name if name.split("[")[0].split("{")[0].count(":") else f"{MOD}:{name}"


def flat(steps):
    steps = [steps] if isinstance(steps, dict) else steps
    return [one for step in steps for one in (flat(step) if isinstance(step, (list, tuple)) else [step])]


def test(level, covers, *steps, area=None):
    made = {"name": f"{covers} ({level})", "level": level, "covers": [covers], "steps": flat(steps)}
    return {**made, "area": area} if area else made


def wait(ticks):
    return {"wait": ticks}


def put(x, y, z, block):
    return {"setblock": [x, y, z, full(block)]}


def is_block(x, y, z, regex):
    return {"expect_block": [x, y, z, regex]}


def command(x, y, z, line):
    return {"ctl": ["command", line], "at": [x, y, z]}


def cart(x, speed=0.0, kind=CART, more=""):
    """A cart on the line, going east at `speed`."""
    return command(x, 1, 0, f"summon {kind} {{x}}.5 {{y}}.1 {{z}}.5 {{Motion:[{speed}d,0d,0d]{more}}}")


def fill(x, y, z, x2, y2, z2, block):
    """Fills the box from (x, y, z) to (x2, y2, z2) with one command. The corner is the step's position; the second
    corner is relative to it (`execute positioned` makes ~ the corner, so ~dx ~dy ~dz is the other corner)."""
    return command(x, y, z, f"execute positioned {{x}} {{y}} {{z}} run fill ~ ~ ~ ~{x2 - x} ~{y2 - y} ~{z2 - z} {full(block)}")


def set_block(x, y, z, block):
    return command(x, y, z, f"execute positioned {{x}} {{y}} {{z}} run setblock ~ ~ ~ {full(block)}")


def line(track, *, z=0):
    """The line: stone below, both walls, both detectors, and this track in the middle. Everything but the track is laid
    with commands (no wait after each block); the track under test is a put, placed last."""
    floor = [fill(0, 0, z, 8, 0, z, STONE)]
    walls = [fill(0, 1, z, 0, 2, z, STONE), fill(8, 1, z, 8, 2, z, STONE)]
    ends = [set_block(x, 1, z, "minecraft:detector_rail[shape=east_west]") for x in (WEST, EAST)]
    plain = [fill(2, 1, z, 3, 1, z, RAIL), fill(5, 1, z, 6, 1, z, RAIL)]
    return [floor, walls, ends, plain, put(MIDDLE, 1, z, on(track))]


def on(track, **more):
    states = "".join(f",{key}={value}" for key, value in more.items())
    name, _, rest = track.partition("[")
    return f"{name}[shape=east_west{states}{',' + rest if rest else ']'}"


def power(there=True):
    """Redstone under the middle of the line."""
    return [put(MIDDLE, 0, 0, POWER if there else STONE), wait(3)]


def at(x):
    """The cart stands at this end."""
    return is_block(x, 1, 0, "powered[^a-z]+true")


def not_at(x):
    return is_block(x, 1, 0, "powered[^a-z]+false")


def goes(covers, track, start, speed, end, *, powered=False, ticks=70):
    """A cart ends at one end of the line and not at the other."""
    return test(3, covers, line(track), power() if powered else [], cart(start, speed), wait(ticks), at(end),
                not_at(EAST if end == WEST else WEST), area=LINE)


def stays(covers, track, start, speed, *, powered=False):
    return test(3, covers, line(track), power() if powered else [], cart(start, speed), wait(70), not_at(EAST), not_at(WEST),
                area=LINE)


def holds(track, *more):
    """Holds a cart that comes from the west; lets it go with redstone, east."""
    return [test(3, "holds a cart until it gets redstone", line(track), cart(2, 0.3), wait(40), not_at(EAST), not_at(WEST),
                 power(), wait(60), at(EAST), area=LINE), *more]


def booster(track):
    return [goes("speeds a cart up with redstone", track, 3, 0.08, EAST, powered=True),
            stays("stops a cart without redstone", track, 2, 0.12)]


def spreads(track, tiles):
    """Redstone at one end of a row of the same track reaches `tiles` further, and no more."""
    row = [fill(0, 0, 0, tiles + 2, 0, 0, STONE), [put(x, 1, 0, on(track)) for x in range(tiles + 3)]]
    return test(3, f"hands redstone on along {tiles} tracks", row, put(0, 0, 0, POWER), wait(5),
                is_block(tiles, 1, 0, "powered[^a-z]+true"), is_block(tiles + 1, 1, 0, "powered[^a-z]+false"),
                put(0, 0, 0, STONE), wait(5), is_block(tiles, 1, 0, "powered[^a-z]+false"), area=[tiles + 4, 4])


def pig(x, more=""):
    return command(x, 1, 0, f"summon {CART} {{x}}.5 {{y}}.1 {{z}}.5 {{Passengers:[{{id:\"minecraft:pig\",NoAI:1b}}]{more}}}")


BLOCKS = {
    "control_track": [
        goes("pushes a cart forward", "control_track", MIDDLE, 0, EAST),
        goes("pushes it back with redstone", "control_track", MIDDLE, 0, WEST, powered=True),
        goes("pushes the other way when it is turned", "control_track[reversed=true]", MIDDLE, 0, WEST),
        spreads("control_track", 16)],
    "oneway_track": [
        goes("sends a cart back with redstone", "oneway_track", 6, -0.35, EAST, powered=True),
        goes("lets a cart through without redstone", "oneway_track", 6, -0.35, WEST),
        goes("lets a cart through forward", "oneway_track", 2, 0.35, EAST, powered=True)],
    "boarding_track": holds("boarding_track",
                            goes("sends a cart its own way", "boarding_track[reversed=true]", MIDDLE, 0, WEST, powered=True)),
    "boarding_train_track": holds("boarding_train_track"),
    "holding_track": holds("holding_track", test(
        3, "sends a cart on the way it came", line("holding_track"), cart(6, -0.3), wait(40), not_at(WEST), power(), wait(60),
        at(WEST), area=LINE)),
    "holding_train_track": holds("holding_train_track"),
    "lockdown_track": [stays("holds a cart", "lockdown_track", 2, 0.3),
                       goes("lets a cart through with redstone", "lockdown_track", 2, 0.35, EAST, powered=True)],
    "lockdown_train_track": [stays("holds a cart", "lockdown_train_track", 2, 0.3),
                             goes("lets a cart through with redstone", "lockdown_train_track", 2, 0.35, EAST, powered=True)],
    "slow_boost_track": [*booster("slow_boost_track"), spreads("slow_boost_track", 8)],
    "reinforced_boost_track": [*booster("reinforced_boost_track"), spreads("reinforced_boost_track", 8)],
    "speed_boost_track": [goes("speeds a cart up with redstone", "speed_boost_track", 3, 0.08, EAST, powered=True),
                          spreads("speed_boost_track", 16)],
    "speed_transition_track": [
        goes("speeds a cart up with redstone", "speed_transition_track", 3, 0.08, EAST, powered=True),
        spreads("speed_transition_track", 16)],
    "disembarking_track": [
        test(3, "puts the rider out with redstone", line("disembarking_track"), pig(MIDDLE), wait(10),
             {"expect_entity": [RIDING, "==1"]}, power(), wait(5), {"expect_entity": [RIDING, "==0"]},
             {"expect_entity": ["minecraft:pig", ">=1"]}, area=LINE)],
    "disposal_track": [
        test(3, "drops the rider through", line("disposal_track"), put(MIDDLE, 0, 0, "minecraft:air"), pig(3, ",Motion:[0.2d,0d,0d]"),
             wait(30), {"expect_entity": [RIDING, "==0"]}, {"expect_entity": [CART, ">=1"]}, area=LINE)],
    "suspended_track": [
        test(3, "hangs over a hole from the track beside it", line("suspended_track"),
             put(MIDDLE, 0, 0, "minecraft:air"), wait(5), is_block(MIDDLE, 1, 0, r"suspended_track\["),
             [put(x, 1, 0, "minecraft:air") for x in (3, 5)], wait(5),
             is_block(MIDDLE, 1, 0, "^((?!suspended).)*$"), area=LINE)],
    "embarking_track": [
        test(3, "takes a creature in with redstone", line("embarking_track"), cart(MIDDLE), put(MIDDLE, 1, 2, STONE),
             {"summon": "minecraft:pig", "at": [MIDDLE, 1, 1], "nbt": "{NoAI:1b}"}, wait(10), {"expect_entity": [RIDING, "==0"]},
             power(), wait(10), {"expect_entity": [RIDING, "==1"]}, area=LINE)],
    "launcher_track": [
        test(3, "throws a cart with redstone", line("launcher_track"), power(), put(8, 1, 0, "minecraft:air"),
             put(8, 2, 0, "minecraft:air"), put(1, 2, 0, "minecraft:redstone_lamp[lit=false]"), cart(3, 0.3), wait(4),
             # look 1 (4 ticks): the lamp lights if the cart is in the flight box, a column from the lamp up
             command(1, 2, 0, f"execute positioned {{x}} {{y}} {{z}} if entity @e[type={CART},dx=16,dy=8,dz=0] run setblock {{x}} {{y}} {{z}} minecraft:redstone_lamp[lit=true]"),
             wait(2),
             # look 2 (6 ticks): the lamp goes out if the cart has left the box, so it stays lit only if both looks found it
             command(1, 2, 0, f"execute positioned {{x}} {{y}} {{z}} unless entity @e[type={CART},dx=16,dy=8,dz=0] run setblock {{x}} {{y}} {{z}} minecraft:redstone_lamp[lit=false]"),
             wait(1), is_block(1, 2, 0, "lit[^a-z]+true"), area=[18, 10])],
    "priming_track": [
        test(3, "lights a TNT cart with redstone", line("priming_track"), cart(MIDDLE, 0, "minecraft:tnt_minecart"), wait(10),
             {"expect_entity": ["minecraft:tnt_minecart,nbt={fuse:-1}", "==1"]}, power(), wait(5),
             {"expect_entity": ["minecraft:tnt_minecart,nbt={fuse:-1}", "==0"]}, {"expect_entity": ["minecraft:tnt_minecart", "==1"]},
             {"command": "kill @e[type=minecraft:tnt_minecart,distance=..20]"}, area=LINE)],
    "detector_direction_track": [
        test(3, "gives a signal when a cart passes forward", line("detector_direction_track"),
             put(MIDDLE, 1, 1, "minecraft:copper_bulb"), cart(2, 0.35), wait(60), at(EAST), is_block(MIDDLE, 1, 1, "[[,]lit=true"),
             is_block(MIDDLE, 1, 0, "powered[^a-z]+false"), area=LINE),
        test(3, "gives none when a cart passes back", line("detector_direction_track"), put(MIDDLE, 1, 1, "minecraft:copper_bulb"),
             cart(6, -0.35), wait(60), at(WEST), is_block(MIDDLE, 1, 1, "[[,]lit=false"), area=LINE)],
    "gated_track": [stays("stops a cart while it is shut", "gated_track", 2, 0.35),
                    goes("lets a cart through with redstone", "gated_track", 2, 0.35, EAST, powered=True)],
    "gated_oneway_track": [stays("stops a cart while it is shut", "gated_oneway_track", 2, 0.35),
                           goes("sends every cart its way while it is open", "gated_oneway_track", 5, -0.3, EAST, powered=True)],
    "junction_track": [
        goes("leads straight on", "junction_track", 2, 0.35, EAST),
        test(3, "leads straight on the other way too", fill(0, 0, 0, 0, 0, 5, STONE), fill(0, 1, 1, 0, 1, 1, "minecraft:rail[shape=north_south]"),
             fill(0, 1, 3, 0, 1, 4, "minecraft:rail[shape=north_south]"), set_block(0, 1, 5, "minecraft:detector_rail[shape=north_south]"),
             fill(0, 1, 6, 0, 1, 6, STONE), fill(0, 1, 0, 0, 1, 0, STONE), put(0, 1, 2, "junction_track[shape=east_west]"),
             command(0, 1, 1, f"summon {CART} {{x}}.5 {{y}}.1 {{z}}.5 {{Motion:[0d,0d,0.35d]}}"), wait(60),
             is_block(0, 1, 5, "powered[^a-z]+true"), area=[4, 9])],
}
for name in ("coupler", "decoupler", "whistle", "locomotive", "limiter"):
    BLOCKS.setdefault(f"{name}_track", []).append(spreads(f"{name}_track", 8))
# Multiblock layouts from src/structure.rs: layers (y), rows (x), characters (z). `O` is outside, `A` air,
# `D` a gap that accepts any block; the others are members, mapped to a block per machine below.
COKE_LAYERS = [["OOOOO"] * 5, ["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"],
               ["OOOOO", "OBWBO", "OWAWO", "OBWBO", "OOOOO"], ["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"], ["OOOOO"] * 5]
BLAST_LAYERS = [["OOOOO"] * 5, ["OOOOO", "OBWBO", "OWBWO", "OBWBO", "OOOOO"], ["OOOOO", "OBBBO", "OBABO", "OBBBO", "OOOOO"],
                ["OOOOO", "OBBBO", "OBABO", "OBBBO", "OOOOO"], ["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"], ["OOOOO"] * 5]
STEAM_LAYERS = [["OOO"] * 3, ["OOO", "OBB", "OBB"], ["OOO", "OBB", "OBB"]]
CRUSHER_LAYERS = [["OOOO"] * 3, ["OOOO", "OBDB", "OBDB"], ["OOOO", "OBBB", "OBBB"]]
WATER_LAYERS = [["OOOOO"] * 5, ["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"], ["OOOOO", "OBBBO", "OBABO", "OBBBO", "OOOOO"],
                ["OOOOO", "OBBBO", "OBBBO", "OBBBO", "OOOOO"], ["OOOOO"] * 5]


def iron_layers(n, h):
    """iron_tank(n, h) from structure.rs: a hollow tank, centre bottom gauge (M), centre top valve (T)."""
    c, last, layers = (n - 1) // 2, n - 1, []
    for y in range(h):
        layer = []
        for x in range(n):
            row = ""
            for z in range(n):
                ring = x in (0, last) or z in (0, last)
                corner = x in (0, last) and z in (0, last)
                centre = x == c and z == c
                if y == 0:
                    row += "B" if ring else ("M" if centre else "W")
                elif y == h - 1:
                    row += "B" if ring else ("T" if centre else "W")
                else:
                    row += "B" if corner else ("W" if ring else "A")
            layer.append(row)
        layers.append(layer)
    return layers


PATTERNS = {"coke_oven": COKE_LAYERS, "blast_furnace": BLAST_LAYERS, "steam_oven": STEAM_LAYERS,
            "rock_crusher": CRUSHER_LAYERS, "tank_water": WATER_LAYERS, "iron_tank": iron_layers(3, 4)}
MEMBERS = {"coke_oven": {"B": "coke_oven", "W": "coke_oven"}, "blast_furnace": {"B": "blast_furnace", "W": "blast_furnace"},
           "steam_oven": {"B": "steam_oven"}, "rock_crusher": {"B": "rock_crusher", "D": None},
           "tank_water": {"B": "tank_water"}, "iron_tank": {"B": "tank_iron_wall", "W": "tank_iron_wall",
                                                           "M": "tank_iron_gauge", "T": "tank_iron_valve"}}


def structure(kind, ox=1, oz=1):
    """The whole multiblock of `kind`, its lowest corner at (ox, 0, oz) in the patch: one `build` step."""
    cells = []
    for y, layer in enumerate(PATTERNS[kind]):
        for x, row in enumerate(layer):
            for z, mark in enumerate(row):
                block = MEMBERS[kind].get(mark)
                if block:
                    cells.append([ox + x, y, oz + z, full(block)])
    return {"build": cells}


def sprint(ticks):
    """Lets the game run this many ticks as fast as it can, and waits for them."""
    return [{"ctl": ["command", f"tick sprint {ticks}"], "at": [0, 0, 0]}, wait(ticks + 5)]


def insert(x, y, z, item, n=1):
    return {"insert": [x, y, z, item, n]}


def screen(x, y, z, item, slot=300):
    """Opens the machine with `item` in its first input slot, then reads the menu: the screen shows the slot."""
    return [insert(x, y, z, item), {"interact": [x, y, z], "keep": True}, {"expect_slot": [slot, item, "==1"]}]


def machine_block(x, y, z, block):
    return {"setblock": [x, y, z, full(block)]}


MACHINES = {
    "coke_oven": [
        test(2, "forms: window walls turn to part=wall", structure("coke_oven"), wait(5),
             is_block(2, 2, 3, "part[^a-z]+wall"), area=[8, 8]),
        test(3, "coal becomes coke and creosote", structure("coke_oven"), insert(2, 1, 2, "minecraft:coal", 1), sprint(3100),
             {"expect_container": [2, 1, 2, "railcraft:coal_coke", ">=1"]}, {"expect_data": [2, 1, 2, "creosote"]},
             area=[8, 8]),
        test(3, "an empty bucket in slot 3 with 1000 mB in the tank becomes a creosote bucket", structure("coke_oven"),
             insert(2, 1, 2, "minecraft:coal", 3), sprint(6200),  # a bucket in hand would drain the tank on the click
             {"interact": [2, 1, 2], "keep": True}, {"give": "minecraft:bucket", "count": 1}, {"click_slot": 0}, {"click_slot": 303}, wait(10),
             {"expect_container": [2, 1, 2, "railcraft:creosote_bucket", ">=1"]}, area=[8, 8]),
        test(3, "breaking a formed oven drops its items once and resets the window to part=none",
             structure("coke_oven"), insert(2, 1, 2, "minecraft:coal", 1), wait(10), {"break": [3, 1, 2]}, wait(5),
             {"command": "tp @e[type=item,distance=..12] @s"}, wait(30),
             {"expect_item": ["minecraft:coal", "==1"]}, is_block(2, 2, 3, "part[^a-z]+none"), area=[8, 8]),
        test(5, "keeps its coal through a chunk reload", structure("coke_oven"), insert(2, 1, 2, "minecraft:coal", 1), wait(5),
             {"reload_chunk": True}, wait(5), {"expect_container": [2, 1, 2, "minecraft:coal", "==1"]}, area=[8, 8]),
        test(3, "screen shows the coal in its input slot", structure("coke_oven"), *screen(2, 1, 2, "minecraft:coal"),
             area=[8, 8]),
    ],
    "blast_furnace": [
        test(3, "iron with charcoal fuel becomes steel and the furnace is lit while it cooks", structure("blast_furnace"),
             insert(2, 1, 2, "minecraft:iron_ingot", 1), insert(2, 1, 2, "minecraft:charcoal", 8), wait(60),
             is_block(2, 1, 3, "lit[^a-z]+true"), sprint(1300),
             {"expect_container": [2, 1, 2, "railcraft:steel_ingot", ">=1"]}, area=[8, 8]),
        test(5, "keeps its iron through a chunk reload", structure("blast_furnace"), insert(2, 1, 2, "minecraft:iron_ingot", 1),
             wait(5), {"reload_chunk": True}, wait(5), {"expect_container": [2, 1, 2, "minecraft:iron_ingot", "==1"]}, area=[8, 8]),
        test(3, "screen shows the iron in its input slot", structure("blast_furnace"),
             *screen(2, 1, 2, "minecraft:iron_ingot"), area=[8, 8]),
    ],
    "steam_oven": [
        test(3, "screen shows the item in its first input slot", structure("steam_oven"),
             *screen(2, 1, 2, "minecraft:iron_ingot")),
    ],
    "rock_crusher": [
        test(3, "obsidian is crushed while the crusher has MJ", structure("rock_crusher"),
             command(2, 1, 2, "data merge block {x} {y} {z} {mj:\"1600.0\"}"), insert(2, 1, 2, "minecraft:obsidian", 1),
             wait(120), {"expect_container": [2, 1, 2, "railcraft:crushed_obsidian", ">=1"]}),
        test(3, "nothing is crushed without MJ", structure("rock_crusher"), insert(2, 1, 2, "minecraft:obsidian", 1),
             wait(120), {"expect_container": [2, 1, 2, "minecraft:obsidian", "==1"]}),
        test(3, "screen shows the obsidian in its first input slot", structure("rock_crusher"),
             *screen(2, 1, 2, "minecraft:obsidian")),
    ],
    "rolling_machine": [
        test(3, "four iron ingots in the 2x2 grid roll into plates while the machine has MJ", machine_block(2, 1, 2, "rolling_machine"),
             command(2, 1, 2, "data merge block {x} {y} {z} {mj:\"500.0\"}"), {"give": "minecraft:iron_ingot", "count": 4},
             {"interact": [2, 1, 2], "keep": True}, {"click_slot": 0}, {"click_slot": 305, "right": True},
             {"click_slot": 306, "right": True}, {"click_slot": 308, "right": True}, {"click_slot": 309, "right": True},
             wait(120), {"expect_container": [2, 1, 2, "railcraft:iron_plate", ">=1"]}),
        test(3, "the grid does not roll without MJ", machine_block(2, 1, 2, "rolling_machine"),
             {"give": "minecraft:iron_ingot", "count": 4}, {"interact": [2, 1, 2], "keep": True}, {"click_slot": 0},
             {"click_slot": 305, "right": True}, {"click_slot": 306, "right": True}, {"click_slot": 308, "right": True},
             {"click_slot": 309, "right": True}, wait(120),
             {"expect_container": [2, 1, 2, "minecraft:iron_ingot", "==4"]}),
        test(3, "screen shows the ingot in its first grid slot", machine_block(2, 1, 2, "rolling_machine"),
             *screen(2, 1, 2, "minecraft:iron_ingot")),
    ],
    "tank_water": [
        test(3, "a water bucket click adds 1000 mB and gives back the empty bucket", structure("tank_water"),
             {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 1, 2]}, wait(5),
             {"expect_item": ["minecraft:bucket", "==1"]}, {"expect_data": [2, 1, 2, "water"]}, area=[8, 8]),
    ],
    "tank_iron_wall": [
        test(3, "the smallest iron tank forms and a lava bucket click fills it, giving back the empty bucket",
             structure("iron_tank"), {"give": "minecraft:lava_bucket", "count": 1},
             {"use": "minecraft:lava_bucket", "on": [1, 1, 1]}, wait(5), {"expect_item": ["minecraft:bucket", "==1"]},
             {"expect_data": [2, 0, 2, "lava"]}),
    ],
}
BLOCKS.update(MACHINES)
ITEMS = {}


# Detectors: a cart in the detector's own cell (2,1,0) powers it or not. Riders go in Passengers, items in Items.
PIG = '{Passengers:[{id:"minecraft:pig",NoAI:1b}]}'


def spawn(entity, nbt=""):
    """Summons `entity` on top of the detector (it looks into its six neighbours, not into itself)."""
    return command(2, 2, 0, f"summon {entity} {{x}}.5 {{y}}.1 {{z}}.5 {nbt}")


def detector(kind, covers, seen, *, sees, first=()):
    """One scenario: `seen` is the spawn that the detector must (sees) or must not (not) see."""
    expect = "powered[^a-z]+true" if sees else "powered[^a-z]+false"
    steps = [*first, put(2, 0, 0, STONE), put(2, 1, 0, f"detector_{kind}"), *([seen] if seen else []), wait(20),
             is_block(2, 1, 0, expect)]
    return test(3, covers, *steps)


DETECTORS = {
    "detector_any": [detector("any", "sees a cart", spawn(CART), sees=True),
                     detector("any", "does not see without a cart", None, sees=False)],
    "detector_empty": [detector("empty", "sees an empty cart", spawn(CART), sees=True),
                       detector("empty", "does not see a cart with a rider", spawn(CART, PIG), sees=False)],
    "detector_mob": [detector("mob", "sees a hostile rider", spawn(CART, '{Passengers:[{id:"minecraft:zombie",NoAI:1b}]}'), sees=True,
                              first=[{"command": "difficulty easy"}]),
                     detector("mob", "does not see a passive rider", spawn(CART, PIG), sees=False)],
    "detector_powered": [detector("powered", "sees a powered cart", spawn("minecraft:furnace_minecart", "{Fuel:600s}"), sees=True),
                         detector("powered", "does not see an unpowered cart", spawn("minecraft:furnace_minecart"), sees=False)],
    "detector_player": [detector("player", "does not see a passive rider", spawn(CART, PIG), sees=False)],
    "detector_explosive": [detector("explosive", "sees a TNT cart", spawn("minecraft:tnt_minecart"), sees=True),
                           detector("explosive", "does not see an empty cart", spawn(CART), sees=False)],
    "detector_age": [detector("age", "sees an adult rider", spawn(CART, '{Passengers:[{id:"minecraft:pig",NoAI:1b,Age:0}]}'), sees=True),
                     detector("age", "does not see a baby rider", spawn(CART, '{Passengers:[{id:"minecraft:pig",NoAI:1b,Age:-24000}]}'), sees=False)],
    "detector_animal": [detector("animal", "sees a chicken rider", spawn(CART, '{Passengers:[{id:"minecraft:chicken",NoAI:1b}]}'), sees=True),
                        detector("animal", "sees a pig rider: all seven buttons are on at first", spawn(CART, PIG), sees=True),
                        detector("animal", "does not see a villager rider", spawn(CART, '{Passengers:[{id:"minecraft:villager",NoAI:1b}]}'), sees=False),
                        test(3, "with the pig button off it no longer sees a pig rider", put(2, 0, 0, STONE), put(2, 1, 0, "detector_animal"),
                             {"interact": [2, 1, 0], "keep": True}, {"click_at": [158, 35], "size": [256, 166]}, wait(5), {"ctl": ["close"]}, wait(3),
                             spawn(CART, PIG), wait(20), is_block(2, 1, 0, "powered[^a-z]+false"))],
    "detector_sheep": [detector("sheep", "sees a sheep rider", spawn(CART, '{Passengers:[{id:"minecraft:sheep",NoAI:1b}]}'), sees=True),
                       detector("sheep", "does not see a pig rider", spawn(CART, PIG), sees=False)],
    "detector_train": [
        detector("train", "does not see a single cart: it wants five", spawn(CART), sees=False),
        test(3, "set down to one, it sees a single cart", put(2, 0, 0, STONE), put(2, 1, 0, "detector_train"),
             {"interact": [2, 1, 0], "keep": True}, {"click_at": [28, 60], "size": [176, 166]}, wait(5), {"ctl": ["close"]}, wait(3),
             spawn(CART), wait(20), is_block(2, 1, 0, "powered[^a-z]+true"))],
    "detector_villager": [detector("villager", "sees a villager with a profession",
                                   spawn(CART, '{Passengers:[{id:"minecraft:villager",NoAI:1b,VillagerData:{profession:"minecraft:farmer",level:1,type:"minecraft:plains"}}]}'), sees=True),
                          detector("villager", "does not see a pig rider", spawn(CART, PIG), sees=False)],
    "detector_item": [detector("item", "sees a chest cart with an item", spawn("minecraft:chest_minecart",
                                   '{Items:[{Slot:0b,id:"minecraft:stone",Count:1b}]}'), sees=True),
                      detector("item", "does not see a cart without a chest", spawn(CART), sees=False)],
    # Advanced filters are set by its screen, which is not built yet, so with no filter it sees nothing.
    "detector_advanced": [detector("advanced", "does not see a cart with no filter", spawn(CART), sees=False)],
}
BLOCKS.update(DETECTORS)

# Crowbar and carts. Wear is read from the inventory reply before and after, so no durability maximum is needed.
def wear(name):
    return {"ctl": ["inventory"], "save": {"name": name, "regex": r'"durability_left": (\d+)'}}


def on_cart(x, button="right"):
    """Clicks the cart on the rail or floor at (x, 1, 0). The test tool lists no minecarts, so it aims by position."""
    return [{"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": [x, 1, 0]}, wait(20),
            {"ctl": ["mouse", button, "click"]}, wait(2)]


def tp_beside(x):
    """Stands on the floor just in front of the cart at (x, 1, 0), so the click has a free line."""
    return {"tp": [x, 1, 1.5]}


def sneak_click(x):
    return [tp_beside(x), {"ctl": ["key", "shift", "down"], "at": [0, 0, 0]}, wait(2),
            *on_cart(x), {"ctl": ["key", "shift", "up"], "at": [0, 0, 0]}]


def plain_click(x):
    return [tp_beside(x), *on_cart(x)]


def crowbar_test(title, covers, *steps):
    return {**test(2, covers, fill(0, 0, 0, 8, 0, 1, STONE), {"command": "gamemode survival"},
                   {"give": "railcraft:crowbar", "count": 1}, {"hold": "railcraft:crowbar"}, *steps), "name": title}


WRENCH = "wrenches a block and links a cart when sneaking, 1 durability each"
BOOST = "boosts a cart for 3 durability"
TWO_CARTS = [cart(2, 0.0), cart(4, 0.0)]
ITEMS.update({
    "crowbar": [
        crowbar_test("a crowbar turns a reversible track round and loses one durability", WRENCH,
                     put(1, 1, 0, "control_track"), wear("before"), {"interact": [1, 1, 0], "keep": True}, wait(2),
                     is_block(1, 1, 0, "reversed[^a-z]+true"), wear("after"), {"expect_value": "$before - $after == 1"}),
        crowbar_test("sneak-clicking two carts 2 blocks apart links them and loses one durability", WRENCH,
                     TWO_CARTS, wear("before"), sneak_click(2), sneak_click(4), wait(5),
                     {"expect_message": "Link Created"}, wear("after"), {"expect_value": "$before - $after == 1"}),
        crowbar_test("a second sneak pair on linked carts breaks the link", WRENCH,
                     TWO_CARTS, wear("before"), sneak_click(2), sneak_click(4), sneak_click(2), sneak_click(4), wait(5),
                     {"expect_message": "Link Broken"}, wear("after"), {"expect_value": "$before - $after == 2"}),
        crowbar_test("carts 3 blocks apart do not link and lose no durability", WRENCH,
                     cart(2, 0.0), cart(5, 0.0), wear("before"), sneak_click(2), sneak_click(5), wait(5),
                     {"expect_message": "Link Failed"}, wear("after"), {"expect_value": "$before - $after == 0"}),
        crowbar_test("a click without sneaking costs 3 durability", BOOST,
                     cart(2, 0.0), wear("before"), plain_click(2), wait(5), wear("after"),
                     {"expect_value": "$before - $after == 3"}),
    ],
})

RAIL_LINE = [fill(0, 0, 0, 8, 0, 1, STONE), put(2, 1, 0, RAIL)]
TANK_CART, BATBOX_CART = "railcraft:tank_cart", "railcraft:batbox_cart"
def dropped(item):
    """One of our cart items lies there, no plain minecart item, and the cart itself is gone."""
    lying = lambda one: f'minecraft:item,nbt={{Item:{{id:"{one}"}}}}'
    return [{"expect_entity": [lying(item), "==1"], "radius": 8}, {"expect_entity": [lying("minecraft:minecart"), "==0"], "radius": 8},
            {"expect_entity": ["minecraft:minecart", "==0"], "radius": 8}]


def over(detector, item):
    """A detector with a rail on it, and one of our carts placed there by hand (they are no entities of their own)."""
    return [put(2, 0, 0, STONE), put(2, 1, 0, detector), put(2, 2, 0, "minecraft:rail[shape=east_west]"),
            {"give": item, "count": 1}, {"use": item, "on": [2, 2, 0]}]


ITEMS.update({
    "tank_cart": [
        test(2, "placed on a rail in survival, uses one item and gives one cart", RAIL_LINE,
             {"command": "gamemode survival"}, {"give": TANK_CART, "count": 1},
             {"use": TANK_CART, "on": [2, 1, 0]}, wait(10), {"expect_item": [TANK_CART, "==0"]},
             {"expect_entity": ["minecraft:minecart", "==1"], "radius": 8}),
        test(3, "a water bucket click takes the bucket and gives back an empty one", RAIL_LINE,
             {"give": TANK_CART, "count": 1}, {"use": TANK_CART, "on": [2, 1, 0]}, wait(5),
             {"hold": "minecraft:water_bucket"},
             tp_beside(2), *on_cart(2), wait(5),
             {"expect_item": ["minecraft:water_bucket", "==0"]}, {"expect_item": ["minecraft:bucket", "==1"]}),
        test(2, "broken, it drops one tank cart and no minecart", RAIL_LINE, {"command": "gamemode survival"},
             tp_beside(2), {"give": TANK_CART, "count": 1}, {"use": TANK_CART, "on": [2, 1, 0]}, wait(5),
             # One strong blow: a cart forgets a point of damage each tick, and breaks above 40 (4 blows of a fist).
             # A sword just taken in hand hits weakly for 13 client ticks: 40 server ticks at the harness's 60 a second.
             {"hold": "minecraft:diamond_sword"},
             # The player leaves on the blow's tick: a drop at his feet is picked up into his inventory.
             tp_beside(2), {"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": [2, 1, 0]}, wait(60),
             {"ctl": ["mouse", "left", "click"]}, {"tp": [7, 1, 0.5]}, wait(10),
             *dropped(TANK_CART)),
        test(2, "an explosion drops one tank cart and no minecart", RAIL_LINE, {"command": "gamemode survival"},
             tp_beside(2), {"give": TANK_CART, "count": 1}, {"use": TANK_CART, "on": [2, 1, 0]}, wait(5),
             command(2, 1, 0, "summon minecraft:tnt {x}.5 {y}.1 {z}.5 {fuse:1s}"), wait(40),
             *dropped(TANK_CART)),
    ],
    "batbox_cart": [
        test(2, "placed on a rail in survival, uses one item and gives one batbox cart", RAIL_LINE,
             {"command": "gamemode survival"}, {"give": BATBOX_CART, "count": 1},
             {"use": BATBOX_CART, "on": [2, 1, 0]}, wait(10), {"expect_item": [BATBOX_CART, "==0"]},
             {"expect_entity": ["minecraft:minecart", "==1"], "radius": 8}),
    ],
})

BLOCKS.update({
    "detector_tank": [
        test(3, "sees a tank cart", *over("detector_tank", TANK_CART), wait(20),
             is_block(2, 1, 0, "powered[^a-z]+true")),
        test(3, "does not see without a cart", put(2, 0, 0, STONE), put(2, 1, 0, "detector_tank"), wait(20),
             is_block(2, 1, 0, "powered[^a-z]+false")),
    ],
    "detector_energy": [
        test(3, "sees a batbox cart", *over("detector_energy", BATBOX_CART), wait(20),
             is_block(2, 1, 0, "powered[^a-z]+true")),
        test(3, "does not see without a cart", put(2, 0, 0, STONE), put(2, 1, 0, "detector_energy"), wait(20),
             is_block(2, 1, 0, "powered[^a-z]+false")),
    ],
})

# Anchors, sentinel, feed station, goggles (src glue/anchors.rs, feeder.rs, tools.rs).
def pearls(x, y, z, n=1):
    return command(x, y, z, f"item replace block {{x}} {{y}} {{z}} container.0 with minecraft:ender_pearl {n}")


HOLDING, HOLDS_NONE = "held[^a-z]+[0-9]", "held[^a-z0-9]+(sentinel|owner|away|fuel|}|$)"
def by_hand(name):
    """Placed by the player (the owner) on top of the stone at (2, 0, 1): the stones before it cover its front."""
    return [fill(0, 0, 0, 4, 0, 1, STONE), {"hold": f"railcraft:{name}"}, {"use": f"railcraft:{name}", "on": [2, 0, 1]}, wait(5)]


for name in ("world_anchor", "personal_anchor"):
    BLOCKS[name] = [
        test(3, "a pearl fuels it and it holds chunks", *by_hand(name), pearls(2, 1, 1), wait(40),
             {"expect_data": [2, 1, 1, "fuel[^0-9]+86[0-9]{4}"]}, {"expect_data": [2, 1, 1, HOLDING]}),
        test(3, "redstone makes it let go of its chunks", *by_hand(name), pearls(2, 1, 1), wait(40),
             put(2, 2, 1, POWER), wait(20), {"expect_data": [2, 1, 1, HOLDS_NONE]}),
        test(5, "keeps its fuel through a chunk reload", *by_hand(name), pearls(2, 1, 1), wait(40),
             put(2, 2, 1, POWER), wait(20), {"reload_chunk": True}, wait(5), {"expect_data": [2, 1, 1, "fuel[^0-9]+86[0-9]{4}"]}),
    ]
COW = "minecraft:cow"

# Loader filters, set on the screen: the phantom slot 0 takes the held stack's count (left click); mode buttons below.
def loader_filter(title, mode_at, chest_items, cart_nbt, expect):
    steps = [put(2, 0, 2, STONE), put(2, 2, 2, "railcraft:loader_item"), put(3, 2, 2, "minecraft:chest")]
    if chest_items:
        steps.append(insert(3, 2, 2, "minecraft:stone", chest_items))
    # The filter first: a loader without one moves everything as soon as a cart stands there.
    steps += [
              {"hold": "minecraft:stone", "count": 4},
              # The filter slot copies what the mouse pointer carries: pick the stone up first.
              {"interact": [2, 2, 2], "keep": True}, {"click_slot": 0}, {"click_at": [16, 34], "size": [176, 166]}]
    if mode_at:
        steps.append({"click_at": mode_at, "size": [176, 166]})
    steps += [{"ctl": ["close"]}, wait(3), command(2, 1, 2, f"summon minecraft:chest_minecart {{x}}.5 {{y}}.1 {{z}}.5 {cart_nbt}"),
              wait(40), {"expect_container": [3, 2, 2, "minecraft:stone", expect]}]
    return {**test(3, "moves a filtered item between the chest and the cart", steps), "name": title}





# Group 1, level 5: the state each block keeps is set first, the chunk is reloaded, and the state is still there.
BLOCKS.setdefault("dispenser_train", []).append(test(5, "keeps its minecart through a chunk reload", put(2, 0, 2, STONE),
    put(2, 2, 2, "railcraft:dispenser_train"), insert(2, 2, 2, "minecraft:minecart", 1), wait(5), {"reload_chunk": True}, wait(5),
    {"expect_container": [2, 2, 2, "minecraft:minecart", "==1"]}))
BLOCKS.setdefault("loader_item_advanced", []).append(test(5, "keeps the item it moved into the cart below through a chunk reload", put(2, 0, 2, STONE),
    put(2, 2, 2, "railcraft:loader_item_advanced[facing=down]"), put(3, 2, 2, "minecraft:chest"), insert(3, 2, 2, "minecraft:stone", 1),
    command(2, 1, 2, "summon minecraft:chest_minecart {x}.5 {y}.1 {z}.5"), wait(40),
    {"reload_chunk": True}, wait(5), {"expect_container": [3, 2, 2, "minecraft:stone", "==0"]}, {"expect_entity": ["minecraft:chest_minecart", "==1"], "radius": 6}))


# Signals sit beside a track at z=0 (signal at z=1 finds it at offset (0,-1)); tuner and surveyor are `use`d on them.
TRACK_LINE = [fill(0, 0, 0, 7, 0, 0, STONE), fill(0, 1, 0, 7, 1, 0, RAIL)]


def pair(item, first, second):
    # From the side away from the track, which would stand in the way.
    return [put(first[0], 0, 3, STONE), put(second[0], 0, 3, STONE),
            {"give": item, "count": 1}, {"tp": [first[0], 1, 3]}, {"use": item, "on": first},
            {"tp": [second[0], 1, 3]}, {"use": item, "on": second}]


BLOCKS.update({
    "block_signal": [
        test(3, "a surveyor pairs two block signals: green with no cart between them", TRACK_LINE,
             put(1, 1, 1, "block_signal"), put(5, 1, 1, "block_signal"), *pair("railcraft:signal_surveyor", [1, 1, 1], [5, 1, 1]),
             wait(40), is_block(1, 1, 1, "aspect[^a-z]+green")),
        test(3, "a stopped cart between two paired block signals makes the signal red", TRACK_LINE,
             put(1, 1, 1, "block_signal"), put(5, 1, 1, "block_signal"), *pair("railcraft:signal_surveyor", [1, 1, 1], [5, 1, 1]),
             cart(3, 0.0), wait(40), is_block(1, 1, 1, "aspect[^a-z]+red")),
        test(3, "an unpaired block signal blinks red", TRACK_LINE, put(1, 1, 1, "block_signal"), wait(40),
             is_block(1, 1, 1, "aspect[^a-z]+blink_red")),
    ],
    "signal_box_controller": [
        test(3, "a tuner pairs a box controller with its receiver; redstone at the controller turns the receiver red",
             TRACK_LINE, put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_box_receiver"),
             *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+green"), put(1, 2, 1, POWER), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+red")),
    ],
    "switch_lever": [
        test(3, "a click on the switch lever toggles its switch", put(1, 0, 1, STONE), put(1, 1, 1, "switch_lever"),
             {"expect_data": [1, 1, 1, "switch[^a-z]+false"]}, {"interact": [1, 1, 1]}, wait(2),
             {"expect_data": [1, 1, 1, "switch[^a-z]+true"]}),
    ],
})


def tool(item, covers, block, *, use, target_block=None, durability=499):
    """A steel tool: hold it, use it once, and read its durability: one use costs one of its 500."""
    return test(2, covers, put(0, 1, 0, block) if target_block is None else [], {"command": "gamemode survival"}, {"hold": item},
                *([{"break": [0, 1, 0]}] if use == "break" else []),
                *([{"use": item, "on": [0, 1, 0]}] if use == "use" else []),
                wait(5), {"ctl": ["inventory"], "expect": rf'"durability_left": {durability}\b'},
                {"command": "gamemode creative"})


ITEMS.update({
    "steel_pickaxe": [tool("railcraft:steel_pickaxe", "one block broken costs one durability", "minecraft:stone", use="break")],
    "steel_axe": [tool("railcraft:steel_axe", "one log broken costs one durability", "minecraft:oak_log", use="break")],
    "steel_shovel": [tool("railcraft:steel_shovel", "one dirt broken costs one durability", "minecraft:dirt", use="break")],
    "steel_hoe": [test(2, "tilling dirt turns it to farmland and costs one durability", put(0, 1, 0, "minecraft:dirt"),
                       {"command": "gamemode survival"},
                       {"hold": "railcraft:steel_hoe"}, {"use": "railcraft:steel_hoe", "on": [0, 1, 0]}, wait(5),
                       is_block(0, 1, 0, "farmland"),
                       {"ctl": ["inventory"], "expect": r'"durability_left": 499\b'}, {"command": "gamemode creative"})],
    "steel_sword": [test(2, "a hit costs one durability", {"command": "difficulty easy"}, {"command": "gamemode survival"}, {"summon": "minecraft:zombie", "at": [1, 1, 0], "nbt": "{NoAI:1b}"},
                         {"hold": "railcraft:steel_sword"}, {"attack": "minecraft:zombie"}, wait(5),
                         {"ctl": ["inventory"], "expect": r'"durability_left": 499\b'}, {"command": "gamemode creative"})],
})


# Switches and wyes, from `route` in src/switch.rs. The line runs along x at z (z=0 or 2), the switch sits at x=4.
# A branch rail goes to (4,1,z+1) with its detector at (4,1,z+2) (south), or (4,1,z-1) with (4,1,z-2) (north).
def cart_at(x, z, speed):
    return command(x, 1, z, f"summon {CART} {{x}}.5 {{y}}.1 {{z}}.5 {{Motion:[{speed}d,0d,0d]}}")


def switch_test(title, covers, track, z, start, speed, branch, end, thrown=False):
    """A cart from `start` at `speed` ends on the detector `end` = (x, z); both line ends stay unpowered. `thrown`:
    a lever beside the track is clicked first (the track reads it every tick)."""
    ex, ez = end
    steps = []
    if branch:
        out = 1 if branch == "south" else -1
        steps = [set_block(4, 0, z + out, STONE), set_block(4, 0, z + 2 * out, STONE), fill(4, 1, z + 3 * out, 4, 2, z + 3 * out, STONE),
                 set_block(4, 1, z + out, "minecraft:rail[shape=north_south]"),
                 set_block(4, 1, z + 2 * out, "minecraft:detector_rail[shape=north_south]")]
    if thrown:
        side = z + 1 if branch == "north" else z - 1
        steps += [set_block(4, 0, side, STONE), put(3, 0, side, STONE), put(4, 1, side, "switch_lever"),
                  {"tp": [3, 1, side]}, {"interact": [4, 1, side]}, wait(5), is_block(4, 1, z, "switched[^a-z]+true")]
    t = test(3, covers, line(track, z=z), steps, cart_at(start, z, speed), wait(70),
             is_block(ex, 1, ez, "powered[^a-z]+true"), is_block(1, 1, z, "powered[^a-z]+false"),
             *([is_block(7, 1, z, "powered[^a-z]+false")] if end != (7, z) else []), area=LINE)
    return {**t, "name": title}


SWITCH_ATTR = "routes a cart to the side the lever or motor sets"
WYE_ATTR = "routes a cart by a lever or motor"
BLOCKS.update({
    "switch_track": [
        switch_test("unthrown: a cart from the west goes straight on", SWITCH_ATTR, "switch_track[switched=false,mirrored=false,reversed=false]",
                    0, 2, 0.3, None, (7, 0)),
        switch_test("thrown: a cart from the west turns south", SWITCH_ATTR, "switch_track[switched=false,mirrored=false,reversed=false]",
                    0, 2, 0.3, "south", (4, 2), thrown=True),
        switch_test("mirrored and thrown: a cart from the east turns north", SWITCH_ATTR,
                    "switch_track[switched=false,mirrored=true,reversed=false]", 2, 6, -0.3, "north", (4, 0), thrown=True),
        switch_test("reversed and thrown: a cart from the east turns south", SWITCH_ATTR,
                    "switch_track[switched=false,mirrored=false,reversed=true]", 0, 6, -0.3, "south", (4, 2), thrown=True),
    ],
    "wye_track": [
        switch_test("wye unthrown: a cart from the east turns south", WYE_ATTR, "wye_track[switched=false,mirrored=false]",
                    0, 6, -0.3, "south", (4, 2)),
        switch_test("wye thrown: a cart from the west turns south", WYE_ATTR, "wye_track[switched=false,mirrored=false]",
                    0, 2, 0.3, "south", (4, 2), thrown=True),
    ],
})


# Boiler (smallest, src/structure.rs boiler(1,1)): firebox at (2,1,2), low-pressure tank above it at (2,2,2).
# The water bucket goes into slot 0, coal into the fuel slots 2 to 5; `insert` would put it into slot 0 too.
COAL = [command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 8")]
FUELLED = [insert(2, 1, 2, "minecraft:water_bucket", 1), *COAL]
BOILER = [put(2, 1, 2, "railcraft:boiler_firebox_solid"), put(2, 2, 2, "railcraft:boiler_tank_pressure_low")]
# Hobby engine (src/engine.rs): coal in slot 0, water in its tank, redstone on the block above.
BLOCKS.update({
    "boiler_firebox_solid": [
        test(3, "a click with a water bucket on the boiler fills its tank", BOILER,
             {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 2, 2]}, wait(10),
             {"expect_data": [2, 1, 2, "water[^a-z]+1000"]}),
        test(3, "coal lights the firebox and water in the tank turns to steam", BOILER, FUELLED, wait(20),
             is_block(2, 1, 2, "lit[^a-z]+true"), sprint(2400), {"expect_data": [2, 1, 2, "steam[^a-z0-9]+[1-9]"]}),
        test(3, "without water the tank makes no steam", BOILER, COAL, sprint(2400),
             is_block(2, 1, 2, "lit[^a-z]+true"), {"expect_data": [2, 1, 2, "steam[^a-z0-9]+0[^1-9]*[,}]"]}),
    ],
    "engine_steam_hobby": [
        test(3, "coal, water and redstone heat the engine out of its blue stage", put(2, 0, 2, STONE), put(2, 1, 2, "railcraft:engine_steam_hobby"),
             {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 1, 2]},
             insert(2, 1, 2, "minecraft:coal", 8), put(2, 2, 2, POWER), sprint(2400),
             is_block(2, 1, 2, "stage[^a-z]+(green|yellow|orange|red)")),
        test(3, "without redstone the engine stays blue", put(2, 0, 2, STONE), put(2, 1, 2, "railcraft:engine_steam_hobby"),
             {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 1, 2]},
             insert(2, 1, 2, "minecraft:coal", 8), sprint(2400), is_block(2, 1, 2, "stage[^a-z]+blue")),
    ],
    "loader_item": [
        test(3, "moves an item from the chest beside it into the cart below and gives redstone", put(2, 0, 2, STONE),
             put(2, 2, 2, "railcraft:loader_item"), put(3, 2, 2, "minecraft:chest"), insert(3, 2, 2, "minecraft:stone", 1),
             command(2, 1, 2, "summon minecraft:chest_minecart {x}.5 {y}.1 {z}.5"), wait(40),
             {"expect_container": [3, 2, 2, "minecraft:stone", "==0"]}, is_block(2, 2, 2, "powered[^a-z]+true")),
    ],
    "unloader_item": [
        test(3, "moves an item from the cart above into the chest beside it and gives redstone", put(2, 0, 2, STONE),
             put(2, 2, 2, "railcraft:unloader_item"), put(3, 2, 2, "minecraft:chest"),
             command(2, 3, 2, f'summon minecraft:chest_minecart {{x}}.5 {{y}}.1 {{z}}.5 {{Items:[{{Slot:0b,id:"minecraft:stone",Count:1b}}]}}'),
             wait(40), {"expect_container": [3, 2, 2, "minecraft:stone", ">=1"]}, is_block(2, 2, 2, "powered[^a-z]+true")),
    ],
    "dispenser_cart": [
        test(3, "one redstone pulse sends one minecart out of the dispenser", put(2, 0, 2, STONE),
             put(2, 2, 2, "railcraft:dispenser_cart"), insert(2, 2, 2, "minecraft:minecart", 1), put(2, 3, 2, POWER),
             wait(20), {"expect_container": [2, 2, 2, "minecraft:minecart", "==0"]},
             {"expect_entity": ["minecraft:minecart", "==1"], "radius": 6}),
    ],
})







ITEMS["goggles"] = ITEMS.get("goggles", []) + [
    test(2, "cycles the goggles' aura on right-click", {"hold": "railcraft:goggles"}, {"ctl": ["look", 0, -60]}, {"use_item": True},
         {"expect_message": "(?i)anchor"}, {"use_item": True}, {"expect_message": "(?i)tuning"})]

BLOCKS["loader_item"] += [
    loader_filter("transfer with a count of 4 moves exactly 4 into the cart", None, 10, "", "==6"),
    loader_filter("stock fills the cart up to its count of 4", [88, 52], 10, "", "==6"),
    loader_filter("excess leaves its count of 4 in the chest and moves the rest into the cart", [103, 52], 10, "", "==4"),
]

BLOCKS["engine_steam_low"] = BLOCKS.get("engine_steam_low", []) + [
    test(3, "steam from the boiler beside it and redstone heat the engine out of its blue stage", BOILER,
         put(3, 2, 2, "railcraft:engine_steam_low"), put(3, 3, 2, POWER), insert(2, 1, 2, "minecraft:water_bucket", 1),
         command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 64"), sprint(12000),
         {"expect_data": [2, 1, 2, "steam"]}, {"expect_data": [3, 2, 2, "steam"]},
         is_block(3, 2, 2, "stage[^a-z]+(green|yellow|orange|red)")),
    test(3, "with redstone but no boiler the engine stays blue", put(3, 2, 2, "railcraft:engine_steam_low"),
         put(3, 3, 2, POWER), sprint(400), is_block(3, 2, 2, "stage[^a-z]+blue"))]

DETECTORS["detector_item"].append(test(5, "still sees the chest cart after a chunk reload", put(2, 0, 0, STONE),
    put(2, 1, 0, "detector_item"), spawn("minecraft:chest_minecart", '{Items:[{Slot:0b,id:"minecraft:stone",Count:1b}]}'),
    wait(20), {"reload_chunk": True}, wait(20), is_block(2, 1, 0, "powered[^a-z]+true")))

DETECTORS["detector_sheep"].append(test(5, "still sees the sheep after a chunk reload", put(2, 0, 0, STONE),
    put(2, 1, 0, "detector_sheep"), spawn(CART, '{Passengers:[{id:"minecraft:sheep",NoAI:1b}]}'),
    wait(20), {"reload_chunk": True}, wait(20), is_block(2, 1, 0, "powered[^a-z]+true")))

BLOCKS["feed_station"] = [
    test(3, "takes wheat from the chest beside it and puts a cow in love", fill(0, 0, 0, 5, 0, 4, STONE), put(2, 1, 2, "railcraft:feed_station"),
         put(3, 1, 2, "minecraft:chest"), insert(3, 1, 2, "minecraft:wheat", 8),
         {"summon": COW, "at": [2, 1, 3], "nbt": "{NoAI:1b}"}, sprint(480),
         {"expect_container": [3, 1, 2, "minecraft:wheat", "<8"]}, {"expect_entity": [COW + ",nbt=!{InLove:0}", "==1"], "radius": 8}),
    test(3, "with redstone it feeds nobody", fill(0, 0, 0, 5, 0, 4, STONE), put(2, 1, 2, "railcraft:feed_station"), put(2, 2, 2, POWER),
         command(2, 1, 2, "item replace block {x} {y} {z} container.0 with minecraft:wheat 8"),
         {"summon": COW, "at": [2, 1, 3], "nbt": "{NoAI:1b}"}, sprint(480),
         {"expect_entity": [COW + ",nbt={InLove:0}", "==1"], "radius": 8}),
    test(5, "keeps its food through a chunk reload", put(2, 1, 2, "railcraft:feed_station"), put(2, 2, 2, POWER),
         command(2, 1, 2, "item replace block {x} {y} {z} container.0 with minecraft:wheat 8"), wait(5), {"reload_chunk": True}, wait(5),
         {"expect_container": [2, 1, 2, "minecraft:wheat", "==8"]}),
]

BLOCKS["detector_tank"].append(test(5, "still sees the tank cart after a chunk reload", *over("detector_tank", TANK_CART), wait(20), {"reload_chunk": True}, wait(20),
    is_block(2, 1, 0, "powered[^a-z]+true")))

BLOCKS["engine_steam_hobby"].append(test(5, "keeps its heat through a chunk reload", put(2, 0, 2, STONE), put(2, 1, 2, "railcraft:engine_steam_hobby"),
    {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 1, 2]}, insert(2, 1, 2, "minecraft:coal", 8),
    put(2, 2, 2, POWER), sprint(2400), {"reload_chunk": True}, wait(5), is_block(2, 1, 2, "stage[^a-z]+(green|yellow|orange|red)")))

BLOCKS["engine_steam_low"].append(test(5, "keeps its steam through a chunk reload", BOILER, put(3, 2, 2, "railcraft:engine_steam_low"),
    put(3, 3, 2, POWER), insert(2, 1, 2, "minecraft:water_bucket", 1),
    command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 64"), sprint(12000), {"reload_chunk": True}, wait(5),
    {"expect_data": [3, 2, 2, "steam"]}, is_block(3, 2, 2, "stage[^a-z]+(green|yellow|orange|red)")))

BLOCKS["detector_animal"].append(test(5, "keeps its pig button off through a chunk reload", put(2, 0, 0, STONE), put(2, 1, 0, "detector_animal"),
    {"interact": [2, 1, 0], "keep": True}, {"click_at": [158, 35], "size": [256, 166]}, wait(5), {"ctl": ["close"]}, wait(3),
    {"reload_chunk": True}, wait(5), spawn(CART, PIG), wait(20), is_block(2, 1, 0, "powered[^a-z]+false")))

BLOCKS["detector_train"].append(test(5, "keeps its count of one through a chunk reload", put(2, 0, 0, STONE), put(2, 1, 0, "detector_train"),
    {"interact": [2, 1, 0], "keep": True}, {"click_at": [28, 60], "size": [176, 166]}, wait(5), {"ctl": ["close"]}, wait(3),
    {"reload_chunk": True}, wait(5), spawn(CART), wait(20), is_block(2, 1, 0, "powered[^a-z]+true")))

BLOCKS["boiler_firebox_solid"].append(test(5, "keeps its water through a chunk reload", BOILER,
    insert(2, 1, 2, "minecraft:water_bucket", 1), wait(20), {"reload_chunk": True}, wait(5),
    {"expect_data": [2, 1, 2, "water[^a-z]+1000"]}))

BLOCKS["boiler_firebox_solid"].append(test(3, "takes coal from the chest beside it, burns one without water and keeps the rest", BOILER,
    put(3, 1, 2, "minecraft:chest"), insert(3, 1, 2, "minecraft:coal", 5), wait(40),
    {"expect_container": [3, 1, 2, "minecraft:coal", "==0"]}, is_block(2, 1, 2, "lit[^a-z]+true"),
    {"expect_container": [2, 1, 2, "minecraft:coal", "==4"]}))

BLOCKS["loader_item"].append(test(5, "keeps the item in its chest through a chunk reload", put(2, 2, 2, "railcraft:loader_item"),
    put(3, 2, 2, "minecraft:chest"), insert(3, 2, 2, "minecraft:stone", 1), wait(5), {"reload_chunk": True}, wait(5),
    {"expect_container": [3, 2, 2, "minecraft:stone", "==1"]}))

BLOCKS["unloader_item"].append(test(5, "keeps the item in its chest through a chunk reload", put(2, 2, 2, "railcraft:unloader_item"),
    put(3, 2, 2, "minecraft:chest"), insert(3, 2, 2, "minecraft:stone", 1), wait(5), {"reload_chunk": True}, wait(5),
    {"expect_container": [3, 2, 2, "minecraft:stone", "==1"]}))

BLOCKS["dispenser_cart"].append(test(5, "keeps its minecart through a chunk reload", put(2, 2, 2, "railcraft:dispenser_cart"),
    insert(2, 2, 2, "minecraft:minecart", 1), wait(5), {"reload_chunk": True}, wait(5),
    {"expect_container": [2, 2, 2, "minecraft:minecart", "==1"]}))


BLOCKS["rock_crusher"].append(test(5, "keeps its obsidian through a chunk reload", structure("rock_crusher"),
    insert(2, 1, 2, "minecraft:obsidian", 1), wait(5), {"reload_chunk": True}, wait(5),
    {"expect_container": [2, 1, 2, "minecraft:obsidian", "==1"]}))
BLOCKS["rolling_machine"].append(test(5, "keeps its ingots in the grid through a chunk reload", machine_block(2, 1, 2, "rolling_machine"),
    {"give": "minecraft:iron_ingot", "count": 4}, {"interact": [2, 1, 2], "keep": True}, {"click_slot": 0},
    {"click_slot": 305, "right": True}, {"click_slot": 306, "right": True}, {"click_slot": 308, "right": True},
    {"click_slot": 309, "right": True}, wait(5), {"reload_chunk": True}, wait(5),
    {"expect_container": [2, 1, 2, "minecraft:iron_ingot", "==4"]}))
BLOCKS.setdefault("boiler_firebox_liquid", []).append(test(5, "keeps its water through a chunk reload",
    [put(2, 0, 2, STONE), put(2, 1, 2, "railcraft:boiler_firebox_liquid"), put(2, 2, 2, "railcraft:boiler_tank_pressure_low")],
    insert(2, 1, 2, "minecraft:water_bucket", 1), wait(20), {"reload_chunk": True}, wait(5),
    {"expect_data": [2, 1, 2, "water[^a-z]+1000"]}))


# Group 2: slow track caps a cart at 0.12 (tracks.md: SLOW max 0.12). From x=2 to the east end is 5 tiles: at 0.12 that is
# about 42 ticks, so after 30 ticks it is still short of the end; a 0.3 cart uncapped would be there in about 17.
BLOCKS.setdefault("slow_track", []).append(test(3, "caps a fast cart at 0.12 speed", line("slow_track"), cart(2, 0.3), wait(30),
    not_at(EAST), not_at(WEST), area=LINE))
# Group 1: embarking takes the pig in, and it stays in after a chunk reload.
BLOCKS.setdefault("embarking_track", []).append(test(5, "keeps the creature it took in through a chunk reload", line("embarking_track"),
    cart(MIDDLE), put(MIDDLE, 1, 2, STONE), {"summon": "minecraft:pig", "at": [MIDDLE, 1, 1], "nbt": "{NoAI:1b}"}, wait(10),
    power(), wait(10), {"expect_entity": [RIDING, "==1"]}, {"reload_chunk": True}, wait(5), {"expect_entity": [RIDING, "==1"]}, area=LINE))


# Level 3: the advanced item loader moves an item from the chest beside it into the cart below, as the item loader does.
BLOCKS.setdefault("loader_item_advanced", []).append(test(3, "moves an item from the chest beside it into the cart below and gives redstone",
    put(2, 0, 2, STONE), put(2, 2, 2, "railcraft:loader_item_advanced[facing=down]"), put(3, 2, 2, "minecraft:chest"), insert(3, 2, 2, "minecraft:stone", 1),
    command(2, 1, 2, "summon minecraft:chest_minecart {x}.5 {y}.1 {z}.5"), wait(40),
    {"expect_container": [3, 2, 2, "minecraft:stone", "==0"]}, is_block(2, 2, 2, "powered[^a-z]+true")))


# More scenarios for the same tables, one file per subject; each holds a dict MORE: {name: [test(...), ...]}.
LANES = ["gen_scenarios_tracks", "gen_scenarios_signals", "gen_scenarios_machines", "gen_scenarios_carts"]


def main():
    for lane in LANES:
        if (Path(__file__).parent / f"{lane}.py").exists():
            for name, tests in importlib.import_module(lane).MORE.items():
                table = ITEMS if name in ITEMS else BLOCKS
                table[name] = [*table.get(name, []), *tests]
    for path in sorted(FOLDER.glob("*.json")):
        name = path.stem
        scenarios = BLOCKS.get(name) or ITEMS.get(name)
        if not scenarios:
            continue  # its open attributes stay open
        contract = json.loads(path.read_text(encoding="utf-8"))
        contract["scenarios"] = [{"for": [name], **s, "name": f"{name}: {s['name']}"} for s in scenarios]
        path.write_text(json.dumps(contract, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    unknown = {*BLOCKS, *ITEMS} - {p.stem for p in FOLDER.glob("*.json")}
    assert not unknown, unknown


if __name__ == "__main__":
    main()
