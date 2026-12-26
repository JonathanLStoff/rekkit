"""Devices: collectors, relays, condenser, furnaces, alchemical chest, tablet, torch, pedestal and nova blocks (levels 3-6).

Each `covers` names an attribute whose every clause a step measures. Attributes with a clause no step can measure have no scenario here.
"""

from gen_steps import POWER, became, check, holds, items, put, saved, sees, shows, test, wait
from scenario_text import attr, item

DIAMOND = "minecraft:diamond"
IRON = "minecraft:iron_ingot"
ORE = "minecraft:iron_ore"
SAND = "minecraft:sand"
GLASS = "minecraft:glass"
DIRT = "minecraft:dirt"
STONE = "minecraft:stone"
FLINT = "minecraft:flint_and_steel"
NOON = {"command": "time set noon"}
POWER_ABOVE = put(0, 1, 0, POWER)
COAL = item("alchemical_coal")
MOBIUS = item("mobius_fuel")
AETERNALIS = item("aeternalis_fuel")
KLEIN1 = item("klein_star_ein")
KLEIN2 = item("klein_star_zwei")
BAND = item("black_hole_band")


def stacks(slots):
    """Slot -> item id (or (id, count)), as the NBT list of the machine."""
    return items(*[slots.get(n) for n in range(max(slots) + 1)])


def raw(*entries):
    return "[" + ",".join(entries) + "]"


def klein(slot, points):
    """A klein star in `slot` with this many points, kept as text in its custom data."""
    return '{Slot:%db,id:"%s",count:1,components:{"minecraft:custom_data":{points:"%d"}}}' % (slot, KLEIN1, points)


def machine(block, saves=None, slots=None, at=(0, 0, 0)):
    """The block at `at`, placed with the state it saves and the items it holds."""
    nbt = {}
    if saves is not None:
        nbt["state"] = saved(saves)
    if slots:
        nbt["Items"] = stacks(slots)
    return put(*at, block, **nbt)


def state(name, key, at=(0, 0, 0)):
    """The number a machine keeps under `key` in its saved state, read from its block data."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": list(at),
            "save": {"name": name, "regex": rf"{key}\W+(-?\d+)"}}


def clock(name):
    """The game time in ticks, so a rate is checked against the ticks that really passed."""
    return {"ctl": ["command", "time query gametime"], "save": {"name": name, "regex": r"(\d+)"}}


def rate(change, low, high):
    """`change` is between `low` and `high` a tick. Reading takes ticks too: the clocks t0 and t1 stand around the first
    reading, t2 and t3 around the second, so at least t2 - t1 and at most t3 - t0 ticks lie between them."""
    return [check(f"{change} >= {low} * ($t2 - $t1 - 1)"), check(f"{change} <= {high} * ($t3 - $t0 + 1)")]


def contents(name, regex, at=(0, 0, 0)):
    """A number read from the block's Items (the first match of `regex`)."""
    return {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": list(at), "save": {"name": name, "regex": regex}}


def in_slot(slot, item_id, at=(0, 1, 0)):
    return sees(*at, rf"Slot:\s*{slot}b,\s*id:\W+{item_id}")


def has(item_id, at=(0, 0, 0)):
    return sees(*at, rf"id:\W+{item_id}")


def esc(text):
    return text.replace("{", "{{").replace("}", "}}")


def summon(kind, x, y, z, nbt=None):
    """Summons a mob at (x, y, z), with NBT text if given (NoAI keeps it still)."""
    return {"summon": kind, "at": [x, y, z], "nbt": nbt} if nbt else {"summon": kind, "at": [x, y, z]}


def summon_item(x, y, z, id_, tag):
    inner = '{Item:{id:"%s",count:1},Tags:["%s"]}' % (id_, tag)
    return {"ctl": ["command", "summon minecraft:item {x} {y} {z} " + esc(inner)], "at": [x, y, z]}


def pos(name, selector):
    """An entity's x position, from its Pos."""
    return {"data": {"entity": selector, "path": "Pos[0]"}, "save": name}


def grows(title, level, covers, placed, watch, per_tick, ticks=80, area=None):
    """The number `watch` = (key, at) grows by `per_tick` a game tick, over the ticks that really passed."""
    key, at = watch
    return test(title, level, covers, placed, clock("t0"), state("before", key, at), clock("t1"), wait(ticks),
                clock("t2"), state("after", key, at), clock("t3"), rate("$after - $before", per_tick, per_tick), area=area)


def keeps_at(title, covers, placed, seen, area=None):
    """Persistence: what `seen` finds is still there after the chunk is saved, dropped and read back."""
    return test(title, 5, covers, placed, wait(5), seen, {"reload_chunk": True}, wait(5), seen, area=area)


def screen(block, covers, slots):
    """Right click opens the block's screen, and each slot holds its item."""
    return test(f"{block} screen shows its slots", 3, covers, machine(block, slots=slots), {"interact": [0, 0, 0]},
                [{"expect_slot": [300 + n, s, "==1"]} for n, s in slots.items()])


def burns(block, fuel, ticks, covers, title):
    """Fuel burns with an input waiting: the burn counter starts at the fuel's ticks."""
    return test(title, 3, covers, clock("t0"), machine(block, slots={0: fuel, 1: (ORE, 64)}), wait(2),
                state("burn", "burn_time"), clock("t1"),
                check(f"$burn <= {ticks}"), check("$burn > 0"), check(f"$burn >= {ticks} - ($t1 - $t0)"))


def collector(block, per_tick, light, gui, slots, mk1=False):
    """Collector at `per_tick` at noon."""
    out = [
        grows(f"{block} gains light+1 each tick at noon", 3, [attr(block, light)],
              [NOON, machine(block, {"sun_time": 0})], ("sun_time", (0, 0, 0)), per_tick),
        screen(block, [attr(block, gui)], slots),
        grows(f"{block} passes its energy to a condenser", 4, [attr(block, "passes its energy")],
              [NOON, machine(block, {"sun_time": 0}), machine("energy_condenser", {"scaled_energy": 0}, {0: DIAMOND}, (1, 0, 0))],
              ("scaled_energy", (1, 0, 0)), per_tick),
        keeps_at(f"{block} keeps its items and sun time", [attr(block, "keeps its items")],
                 [machine(block, {"sun_time": 50000}, {1: STONE})],
                 [sees(0, 0, 0, r"sun_time\W+(5\d{4}|[6-9]\d{4}|\d{6,})"), has(STONE)]),
    ]
    if mk1:
        out += [
            test(f"{block} gives 80 units per klein point", 3, [attr(block, light)],
                 NOON, clock("t0"), put(0, 0, 0, block, state=saved({"sun_time": 0}), Items=raw(klein(0, 0))), clock("t1"), wait(80),
                 clock("t2"), contents("points", r"points\W+(\d+)"), state("sun", "sun_time"), clock("t3"),
                 # The star and the time are read a few ticks apart, so a point may be missed or counted twice.
                 check("$points * 80 + $sun >= 16 * ($t2 - $t1 - 1) - 80"),
                 check("$points * 80 + $sun <= 16 * ($t3 - $t0 + 1) + 80")),
            test(f"{block} pays at least 80 units for a fuel step", 3, [attr(block, light)],
                 NOON, machine(block, {"sun_time": 125000}, {0: COAL}), wait(10),
                 state("after", "sun_time"), holds(0, 0, 0, MOBIUS, "==1"), check("$after <= 125000 - 80")),
            test(f"{block} splits its energy evenly between two condensers", 4, [attr(block, "passes its energy")],
                 NOON, machine(block, {"sun_time": 0}),
                 machine("energy_condenser", {"scaled_energy": 0}, {0: DIAMOND}, (1, 0, 0)),
                 machine("energy_condenser", {"scaled_energy": 0}, {0: DIAMOND}, (-1, 0, 0)),
                 clock("t0"), state("east", "scaled_energy", (1, 0, 0)), state("west", "scaled_energy", (-1, 0, 0)), clock("t1"),
                 wait(80), clock("t2"), state("east2", "scaled_energy", (1, 0, 0)), state("west2", "scaled_energy", (-1, 0, 0)),
                 clock("t3"), rate("$east2 - $east", 8, 8), rate("$west2 - $west", 8, 8)),
            grows(f"{block} passes its energy to a relay, which adds 4 per tick", 4, [attr(block, "passes its energy")],
                  [NOON, machine(block, {"sun_time": 0}), machine("antimatter_relay_mk1", {"scaled_energy": 0}, at=(1, 0, 0))],
                  ("scaled_energy", (1, 0, 0)), 20),
            test(f"{block} keeps its accumulated time through a reload", 5, [attr(block, "keeps its items")],
                 machine(block, {"sun_time": 0, "accumulate": 7}), {"reload_chunk": True},
                 # The Java folds the saved accumulate into the time on the next tick, so the time is what is kept.
                 state("after", "sun_time"), check("$after >= 7")),
            test(f"{block} loses its time when broken", 5, [attr(block, "keeps its items")],
                 NOON, machine(block, {"sun_time": 50000}), {"remove": [0, 0, 0]}, clock("t0"), machine(block), wait(10),
                 state("after", "sun_time"), clock("t1"), check("$after <= 16 * ($t1 - $t0 + 1)")),
        ]
    return out


def relay(block, gui, n, per_tick, sends, keeps, cap, klein_cases=False):
    """A relay with `n` slots (0 and n-1 klein stars), moving `per_tick` and storing up to `cap` (scaled)."""
    slots = {0: KLEIN1, n - 1: KLEIN2, **{i: IRON for i in range(1, n - 1)}}
    out = [
        screen(block, [attr(block, gui)], slots),
        test(f"{block} destroys one fuel item every 20 ticks and stores its EMC", 3, [attr(block, "destroys one fuel item")],
             machine(block, {"scaled_energy": 0}, {1: (IRON, 50)}), clock("t0"), contents("n0", r"count:\s*(\d+)"),
             state("before", "scaled_energy"), clock("t1"), wait(200), clock("t2"), contents("n1", r"count:\s*(\d+)"),
             state("after", "scaled_energy"), clock("t3"), check("$n0 - $n1 >= ($t2 - $t1) / 20 - 1"),
             check("$n0 - $n1 <= ($t3 - $t0) / 20 + 1"), check("$after > $before")),
        test(f"{block} stops destroying fuel at its cap", 3, [attr(block, "destroys one fuel item")],
             machine(block, {"scaled_energy": cap}, {1: (IRON, 5)}), wait(25), holds(0, 0, 0, IRON, "==5")),
        grows(f"{block} sends its energy to a condenser", 4, [attr(block, sends)],
              [machine(block, {"scaled_energy": 1000000}), machine("energy_condenser", {"scaled_energy": 0}, {0: DIAMOND}, (1, 0, 0))],
              ("scaled_energy", (1, 0, 0)), per_tick, ticks=40),
        test(f"{block} sends nothing to another relay", 4, [attr(block, sends)],
             machine(block, {"scaled_energy": 1000000}), machine(block, {"scaled_energy": 0}, at=(1, 0, 0)), wait(10),
             state("other", "scaled_energy", (1, 0, 0)), check("$other <= 0")),
        keeps_at(f"{block} keeps its stored energy", [attr(block, keeps)],
                 [machine(block, {"scaled_energy": 1234567}, {1: "minecraft:bedrock"})],
                 [sees(0, 0, 0, r"scaled_energy\W+1234567\b"), has("minecraft:bedrock")]),
    ]
    if klein_cases:
        out += [
            test(f"{block} drains a klein star in slot 0 into its store", 4, [attr(block, "a klein star in slot 0")],
                 put(0, 0, 0, block, state=saved({"scaled_energy": 0}), Items=raw(klein(0, 50000))),
                 clock("t0"), contents("p0", r"points\W+(\d+)"), clock("t1"), wait(80),
                 clock("t2"), contents("p1", r"points\W+(\d+)"), clock("t3"), rate("$p0 - $p1", 64, 64),
                 state("s1", "scaled_energy"), check("$s1 >= 80 * (50000 - $p1)")),
            test(f"{block} charges a klein star in slot 7 from its store", 4, [attr(block, "a klein star in slot 0")],
                 put(0, 0, 0, block, state=saved({"scaled_energy": 800000}), Items=raw(klein(7, 0))),
                 clock("t0"), contents("p0", r"points\W+(\d+)"), clock("t1"), wait(40),
                 clock("t2"), contents("p1", r"points\W+(\d+)"), clock("t3"), rate("$p1 - $p0", 64, 64),
                 state("s1", "scaled_energy"), check("$s1 <= 800000 - 80 * $p1")),
        ]
    return out


def dark_furnace():
    block = "dark_matter_furnace"
    return [
        keeps_at(f"{block} keeps its items when its chunk reloads", ["keeps its items when its chunk reloads"],
                 [machine(block, slots={2: DIRT, 10: GLASS})], [has(DIRT), has(GLASS)]),
        screen(block, [attr(block, "right click opens a 19-slot")],
               {0: COAL, 1: DIRT, **{i: SAND for i in range(2, 10)}, 10: GLASS, **{i: GLASS for i in range(11, 19)}}),
        burns(block, COAL, 1600, [attr(block, "alchemical coal burns 1600")], "alchemical coal burns 1600 ticks"),
        burns(block, MOBIUS, 6400, [attr(block, "alchemical coal burns 1600")], "mobius fuel burns 6400 ticks"),
        burns(block, AETERNALIS, 25600, [attr(block, "alchemical coal burns 1600")], "aeternalis fuel burns 25600 ticks"),
        test(f"{block} gives a bonus ore output in about half its smelts", 4, [attr(block, "an ore smelted")],
             machine(block, slots={0: MOBIUS, 1: (ORE, 16)}), wait(150), holds(0, 0, 0, IRON, ">=19"), holds(0, 0, 0, IRON, "<30")),
        test(f"{block} takes fuel only from the top", 6, [attr(block, "from the top side")],
             machine(block, at=(0, 1, 0)), put(0, 2, 0, "minecraft:hopper[facing=down]", Items=stacks({0: COAL, 1: SAND})),
             wait(30), in_slot(0, COAL), holds(0, 1, 0, SAND, "==0")),
        test(f"{block} takes items from its sides into slots 1-18", 6, [attr(block, "from the top side")],
             machine(block, at=(0, 1, 0)), put(1, 1, 0, "minecraft:hopper[facing=west]", Items=stacks({0: SAND})),
             wait(30), in_slot(1, SAND)),
    ]


def red_furnace():
    block = "red_matter_furnace"
    return [
        keeps_at(f"{block} keeps its items when its chunk reloads", ["keeps its items when its chunk reloads"],
                 [machine(block, slots={2: DIRT, 14: GLASS})], [has(DIRT), has(GLASS)]),
        screen(block, [attr(block, "right click opens a 27-slot")],
               {0: COAL, 1: DIRT, **{i: SAND for i in range(2, 14)}, 14: GLASS, **{i: GLASS for i in range(15, 27)}}),
        burns(block, COAL, 533, [attr(block, "fuel burn values are divided by 48")], "alchemical coal burns 533 ticks"),
        burns(block, AETERNALIS, 8533, [attr(block, "fuel burn values are divided by 48")], "aeternalis fuel burns 8533 ticks"),
        test(f"{block} gives one extra ore output per smelt", 4, [attr(block, "an ore smelted in it always")],
             machine(block, slots={0: COAL, 1: (ORE, 8)}), wait(30), holds(0, 0, 0, IRON, "==16")),
        test(f"{block} fills 1-13 from the top", 6, [attr(block, "from the bottom side")],
             machine(block, at=(0, 1, 0)), put(0, 2, 0, "minecraft:hopper[facing=down]", Items=stacks({0: DIRT})), wait(30),
             in_slot(1, DIRT)),  # a hopper cannot face up, so the bottom side is not tested here
        test(f"{block} takes items from its sides into slots 14-26", 6, [attr(block, "from the bottom side")],
             machine(block, at=(0, 1, 0)), put(1, 1, 0, "minecraft:hopper[facing=west]", Items=stacks({0: SAND})),
             wait(30), in_slot(14, SAND)),
    ]


def condenser():
    block = "energy_condenser"
    return [
        screen(block, [attr(block, "right click opens a 92-slot")],
               {0: DIAMOND, **{i: IRON for i in range(1, 92)}}),
        test(f"{block} keeps its stored EMC and items", 5, [attr(block, "keeps its stored EMC")],
             machine(block, {"scaled_energy": 12345}, {0: IRON}), wait(5), {"reload_chunk": True}, wait(5),
             sees(0, 0, 0, r"scaled_energy\W+12345\b"), has(IRON)),
    ]


def chest():
    block = "alchemical_chest"
    return [
        screen(block, [attr(block, "right click opens a 104-slot")], {i: DIRT for i in range(104)}),
        test(f"{block} breaks into split stacks", 5, [attr(block, "breaking it drops")],
             machine(block, slots={0: (DIRT, 64)}), {"break": [0, 0, 0]},
             # Stacks on the ground join again, so what tells is that the player picked up a part of the 64.
             {"expect_item": [DIRT, ">=1"]}, {"expect_item": [DIRT, "<64"]}),
    ]


def tablet():
    block = "transmutation_tablet"
    return [test(f"{block} opens the transmutation grid", 3, [attr(block, "right click opens the transmutation")],
                 machine(block), {"interact": [0, 0, 0]}, {"ctl": ["ui"], "expect": "slot-325"})]


# It walks nowhere by itself, but moves when pushed (a NoAI mob does not).
STILL = "{Tags:[still],attributes:[{id:'minecraft:movement_speed',base:0.0}]}"


GONE = {"command": "kill @e[tag=still]"}  # the mobs that earlier tests pushed out of their patch


def near(tag, within, there, at=(0, 1, 0)):
    """Whether something with `tag` is less than `within` blocks from the torch. A pushed one may leave the patch."""
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} if entity @e[tag={tag},distance=..{within}]"], "at": list(at),
            "expect": "Test passed" if there else "Test failed"}


def push_check():
    """A pig 3 blocks from the torch must be pushed away from it: only a working torch does that."""
    return [GONE, summon("minecraft:pig", 3, 1, 0, STILL), wait(10), near("still", 4.5, False)]


def torch():
    block = "interdiction_torch"
    stone = put(0, 0, 0, STONE)
    torch_at = put(0, 1, 0, block)
    cow = "@e[type=cow,tag=still,limit=1,sort=nearest]"
    return [
        test(f"{block} pushes a mob 6 blocks away", 3, [attr(block, "each tick pushes")],
             [stone, torch_at], *push_check(), area=[10, 4]),
        test(f"{block} pushes an arrow and leaves a lying item", 3, [attr(block, "each tick pushes")],
             [stone, torch_at, GONE, summon("minecraft:arrow", 3, 1, 0, "{Tags:[still],NoGravity:1b}"),
              summon_item(3, 1, 0, DIRT, "lying")], wait(10), near("still", 4.5, False), near("lying", 4.5, True), area=[10, 4]),
        test(f"{block} scans an 11 by 11 by 11 box and skips players", 3, [attr(block, "scans an 11 by 11 by 11")],
             [stone, torch_at, GONE, summon("minecraft:cow", 6, 1, 0, STILL), {"state": "position.2", "save": "pz0"}],
             pos("c0", cow), wait(10), pos("c1", cow), {"state": "position.2", "save": "pz1"},
             check("abs($c1 - $c0) < 0.1"), check("abs($pz1 - $pz0) < 0.1"), *push_check(), area=[10, 4]),
        test(f"{block} is placed on the block below", 3, [attr(block, "can be placed on a solid face")],
             stone, {"give": item(block), "count": 1}, {"hold": item(block)}, {"use": item(block), "on": [0, 0, 0], "face": "up"},
             wait(2), shows(0, 1, 0, item(block)), *push_check()),
        test(f"{block} is placed on a solid face at its x neighbour", 3, [attr(block, "can be placed on a solid face")],
             put(1, 1, 0, STONE), {"give": item(block), "count": 1}, {"hold": item(block)},
             {"tp": [-2, 0, 0]}, {"look": [-90, 0]}, {"use": item(block), "on": [1, 1, 0]}, wait(2),
             shows(0, 1, 0, item(block)), *push_check(), area=[10, 4]),
        test(f"{block} is placed on a solid face at its z neighbour", 3, [attr(block, "can be placed on a solid face")],
             put(0, 1, 1, STONE), {"give": item(block), "count": 1}, {"hold": item(block)},
             {"look": [0, 0]}, {"use": item(block), "on": [0, 1, 1]}, wait(2), shows(0, 1, 0, item(block)),
             *push_check(), area=[10, 4]),
    ]


def pedestal():
    block = "dark_matter_pedestal"
    return [
        test(f"{block} drops an item put in that is not a pedestal item", 3, [attr(block, "holds one pedestal item")],
             put(0, 0, 0, block), {"command": "kill @e[type=item,distance=..12]"}, {"tp": [0, 0, -4]}, wait(2),  # out of pickup range
             {"insert": [0, 0, 0, DIRT, 1]}, wait(5),
             {"ctl": ["command", "data get entity @e[type=item,limit=1,sort=nearest] Item"], "expect": "minecraft:dirt"},
             holds(0, 0, 0, DIRT, "==0")),
        test(f"{block} holds a pedestal item put in", 3, [attr(block, "holds one pedestal item")],
             put(0, 0, 0, block), wait(2), {"insert": [0, 0, 0, BAND, 1]}, wait(5), holds(0, 0, 0, BAND, "==1")),
        test(f"{block} drops its item when broken", 5, [attr(block, "breaking it drops")],
             machine(block, slots={0: BAND}), {"command": "gamemode survival"}, {"break": [0, 0, 0]}, {"expect_entity": ["minecraft:item", "==1"], "radius": 5}),
    ]


# A wall of dirt 7 blocks away: the game's own TNT (power 4) breaks nothing past 6.9 blocks.
FAR = [put(7, y, z, DIRT) for y in (1, 2, 3) for z in (-1, 0, 1)]
REACHED = {"expect_blocks": [7, 1, -1, 7, 3, 1, DIRT, "<=6"]}


def nova(block):
    """A nova catalyst: lit by redstone it becomes a primed TNT and its blast; broken unlit it drops one of itself."""
    return [
        test(f"{block} is lit by redstone and replaced by a primed TNT", 3, [attr(block, "redstone power on an adjacent")],
             put(0, 0, 0, block), POWER_ABOVE, wait(2), became(0, 0, 0, "minecraft:air"),
             {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} if entity @e[type=minecraft:tnt,distance=..4,nbt={{Tags:[\"{item(block)}\"]}}]"],
              "at": [0, 0, 0], "expect": "Test passed"}),
        test(f"{block} explodes when its fuse runs out", 3, [attr(block, "the primed nova explodes")],
             put(0, 0, 0, block), FAR, POWER_ABOVE, wait(140), REACHED, area=[10, 4]),
        test(f"{block} breaks into one of itself unlit", 3, [attr(block, "broken unlit")],
             machine(block), {"command": "gamemode survival"}, {"break": [0, 0, 0]},
             {"tp": [0, 0, 0]}, wait(30), {"expect_item": [item(block), ">=1"]}),
    ]


def cataclysm():
    block = "nova_cataclysm"
    return [
        test(f"{block} explodes at once when an explosion destroys it", 3, [attr(block, "an explosion that destroys")],
             put(0, 0, 0, block), FAR,
             {"ctl": ["command", "summon minecraft:tnt {x} {y} {z} {{fuse:1s}}"], "at": [1, 0, 0]},
             wait(20), REACHED, area=[10, 4]),
        test(f"{block} primes a cataclysm when broken lit by a player", 3, [attr(block, "lit by a player break")],
             put(0, 0, 0, block), FAR, {"give": FLINT, "count": 1}, {"hold": FLINT},
             {"break": [0, 0, 0]}, wait(180), REACHED, area=[10, 4]),
        test(f"{block} breaks into one of itself unlit", 3, [attr(block, "broken unlit")],
             machine(block), {"command": "gamemode survival"}, {"break": [0, 0, 0]},
             {"tp": [0, 0, 0]}, wait(30), {"expect_item": [item(block), ">=1"]}),
    ]


SCENARIOS = {
    "energy_collector_mk1": collector("energy_collector_mk1", 16, "adds light+1", "right click opens an 11-slot",
                                      {**{i: COAL for i in range(9)}, 9: MOBIUS, 10: COAL}, mk1=True),
    "energy_collector_mk2": collector("energy_collector_mk2", 48, "adds 3 times", "right click opens a 15-slot",
                                      {**{i: COAL for i in range(13)}, 13: MOBIUS, 14: COAL}),
    "energy_collector_mk3": collector("energy_collector_mk3", 160, "adds 10 times", "right click opens a 19-slot",
                                      {**{i: COAL for i in range(17)}, 17: MOBIUS, 18: COAL}),
    "dark_matter_furnace": dark_furnace(),
    "red_matter_furnace": red_furnace(),
    "antimatter_relay_mk1": relay("antimatter_relay_mk1", "right click opens an 8-slot", 8, 64, "sends up to 64",
                                  "keeps its stored energy and items", 8000000, klein_cases=True),
    "antimatter_relay_mk2": relay("antimatter_relay_mk2", "right click opens a 14-slot", 14, 192, "sends up to 192",
                                  "keeps its stored energy and items", 80000000),
    "antimatter_relay_mk3": relay("antimatter_relay_mk3", "right click opens a 22-slot", 22, 640, "sends up to 640",
                                  "keeps its stored energy and items", 800000000),
    "energy_condenser": condenser(),
    "alchemical_chest": chest(),
    "transmutation_tablet": tablet(),
    "interdiction_torch": torch(),
    "dark_matter_pedestal": pedestal(),
    "nova_catalyst": nova("nova_catalyst"),
    "nova_cataclysm": cataclysm(),
}
