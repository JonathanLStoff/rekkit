"""Power blocks: the wrench, the explosions on an injection over the limit, the batbox's five sides, the transformers' redstone
flip, the generators, the solar panel, the water mill, the tesla coil and the re battery. An injection is one packet (see feed)."""

from gen_steps import POWER, became, check, holds, keeps, put, read, shows, test, wait
from gen_steps import items as stacks
from scenario_text import attr, item
from scenarios.tools import clock

# the source that gives one packet of exactly the packet's EU: a batbox 32, an mfe 128, an mfsu 512, a powered hv transformer 2048
KINDS = [(32, "batbox"), (128, "mfe"), (512, "mfsu"), (2048, "hv_transformer")]


def feed(packet, x=0, y=0, z=0):
    """A source at x,y,z that pushes exactly `packet` EU east in one packet; the hv transformer needs redstone to send it whole."""
    kind = next(name for cap, name in KINDS if packet <= cap)
    if kind == "hv_transformer":
        return [put(x, y, z, f"{kind}[facing=east]", energy=packet), put(x, y + 1, z, POWER)]
    return [put(x, y, z, f"{kind}[facing=east]", energy=packet)]

# transformer: (sink that explodes on a packet over its limit, the transformer's buffer, that limit)
SINKS = {"lv_transformer": ("batbox", 256, 32), "mv_transformer": ("mfe", 1024, 128), "hv_transformer": ("mfsu", 4096, 512)}
# batbox side: the offset of the source that pushes into it and the source's facing
SIDES = {"north": ((0, 0, -1), "south"), "south": ((0, 0, 1), "north"), "west": ((-1, 0, 0), "east"),
         "up": ((0, 1, 0), "down"), "down": ((0, -1, 0), "up")}


def wrench(name):
    """A wrench on the block turns its output side away from east."""
    return test(f"{name} turns with the wrench", 2, [attr(name, "wrench sets")], put(0, 0, 0, f"{name}[facing=east]"),
                shows(0, 0, 0, item(name), r"\[.*facing=east"), {"give": item("wrench"), "count": 1}, {"use": item("wrench"), "on": [0, 0, 0], "face": "north"}, wait(2),
                shows(0, 0, 0, item(name), r"\[.*facing=north"))


def injected(name, limit, powered, covers):
    """One packet over the limit destroys it; one at the limit leaves it standing. A transformer gets its packet from the west."""
    # unpowered a transformer takes from its facing side and sends to the others; powered, the reverse (TileEntityTransformer)
    target = f"{name}[facing={'east' if powered else 'west'}]" if "transformer" in name else name
    tag = " powered" if powered else ""
    power = [put(1, 1, 0, POWER)] if powered else []
    # a source emits exactly its own output (energy >= output, then output EU): no source sends limit + 1, so the next one up
    over = next(cap for cap, _ in KINDS if cap > limit)
    # the redstone goes down before the source, and the transformer last: a placed transformer takes its state from the redstone at once
    return [test(f"{name} explodes at {over} EU{tag}", 3, covers, power, feed(over), put(1, 0, 0, target), wait(10),
                 became(1, 0, 0, "minecraft:air")),
            test(f"{name} holds at {limit} EU{tag}", 3, covers, power, feed(limit), put(1, 0, 0, target), wait(10),
                 became(1, 0, 0, item(name)), read(1, 0, 0, "energy", "held"), check("$held > 0"))]


def batbox_side(side):
    """A batbox pushes 32 EU into the batbox from this side and it takes them."""
    (x, y, z), face = SIDES[side]
    return test(f"batbox accepts from the {side} side", 4, [attr("batbox", "accepts from five sides")],
                put(0, 0, 0, "batbox[facing=east]", energy=0), put(x, y, z, f"batbox[facing={face}]", energy=32), wait(5),
                read(0, 0, 0, "energy", "e"), check("$e > 0"))


def flip(name):
    """Unpowered the transformer sends packets its sink takes; powered it sends one packet that its sink cannot take."""
    sink, buffer, _ = SINKS[name]
    covers = [attr(name, "redstone flips")]
    return [test(f"{name} sends small packets unpowered", 2, covers, put(0, 0, 0, f"{name}[facing=west]", energy=buffer),
                 put(1, 0, 0, sink, energy=0), wait(2), became(1, 0, 0, item(sink))),
            test(f"{name} sends one big packet powered", 2, covers, put(0, 0, 0, f"{name}[facing=east]", energy=buffer),
                 put(0, 1, 0, POWER), put(1, 0, 0, sink, energy=0), wait(2), became(1, 0, 0, "minecraft:air"))]


def generator_keeps():
    """Its coal and its store are still there after its chunk reloads."""
    return test("generator keeps its fuel and store across a reload", 3, [attr("generator", "fuel and storage saved")],
                put(0, 0, 0, "generator", energy=2000, Items=stacks("minecraft:coal")), wait(20),
                read(0, 0, 0, "energy", "before"), {"reload_chunk": True}, wait(5), read(0, 0, 0, "energy", "after"),
                holds(0, 0, 0, "minecraft:coal", ">=1"), check("$after >= $before"))


def generator_push():
    """A burning generator pushes 10 EU a tick into the batbox beside it: 20 ticks give 150 to 200."""
    return test("generator pushes 10 EU per tick into a batbox", 4, [attr("generator", "pushes up to 10 EU")],
                put(0, 0, 0, "generator", Items=stacks("minecraft:coal")), put(1, 0, 0, "batbox", energy=0), wait(20),
                read(1, 0, 0, "energy", "sink"), check("$sink >= 150"), check("$sink <= 200"))


def geothermal(fuel):
    """A lava bucket or cell in the fuel slot gives 1000 ticks of 20 EU: 20000 EU into the batbox beside it."""
    return test(f"geothermal generator burns a {fuel.split(':')[-1]} for 20000 EU", 3,
                [attr("geothermal_generator", "a lava bucket or cell adds 1000")],
                put(0, 0, 0, "geothermal_generator", Items=stacks(None, fuel)), put(1, 0, 0, "batbox", energy=0), wait(1000),
                read(1, 0, 0, "energy", "sink"), check("$sink >= 19800"), check("$sink <= 20100"))


def water(fuel, scenario, rate, covers, level):
    """A water mill burns the fuel in its slot 1 (slot 0 is the charge slot): `rate` EU a tick into the batbox beside it.
    The reads are bracketed by the game clock, since a wait lasts up to twice what was asked."""
    return test(scenario, level, covers,
                put(0, 0, 0, "water_mill", Items=stacks(None, fuel)), put(0, 0, -1, "batbox", energy=0), clock("t0"), wait(100),
                read(0, 0, -1, "energy", "e"), clock("t1"),
                check(f"$e >= {rate} * ($t1 - $t0) - 40"), check(f"$e <= {rate} * ($t1 - $t0) + 40"))


def solar(scenario, above, low, high):
    """At noon a solar panel makes 1 EU a tick under open sky, and nothing with a block above it."""
    cover = [attr("solar_panel", "makes 1 EU per tick")]
    # wait lasts at least 400 ticks and possibly twice that: the game clock brackets the reading (1 EU a tick)
    clock = {"ctl": ["command", "time query gametime"], "save": {"name": "{name}", "regex": r"(\d+)"}}
    steps = [{"command": "time set noon"}, put(0, 0, 0, "solar_panel"), put(0, 0, -1, "batbox", energy=0),
             dict(clock, save={"name": "t0", "regex": r"(\d+)"}), wait(400),
             dict(clock, save={"name": "t1", "regex": r"(\d+)"}), read(0, 0, -1, "energy", "e"),
             dict(clock, save={"name": "t2", "regex": r"(\d+)"}), check("$e == 0" if above else "$e >= $t1 - $t0"), check("$e <= $t2 - $t0")]
    if above:
        steps.insert(1, put(0, 1, 0, "minecraft:stone"))
    return test(scenario, 3, cover, steps)


def tesla():
    """The tesla coil: a buffer of 10000, a packet of 128 at most, drain under redstone, a shock that empties it.
    The coil sits 7 up: its shock box reaches 4 blocks down, so the player (feet at 100) is out of it; the golem stands on stone beside it."""
    golem = {"summon": "minecraft:iron_golem", "at": [2, 7, 0], "nbt": "{NoAI:1b}"}
    golem_health = {"data": {"entity": "@e[type=minecraft:iron_golem,limit=1,sort=nearest]", "path": "Health"}}
    floor = [put(2, 6, 0, "minecraft:stone")]

    def clock(name):
        return {"ctl": ["command", "time query gametime"], "save": {"name": name, "regex": r"(\d+)"}}
    return [
        test("tesla coil holds 10000 EU or more, at most 10127", 2, [attr("tesla_coil", "buffer 10000 EU")],
             put(0, 0, 0, "mfe[facing=east]", energy=300000), put(1, 0, 0, "tesla_coil"), wait(120),
             read(1, 0, 0, "energy", "e"), check("$e >= 10000"), check("$e <= 10127")),
        test("tesla coil takes 128 EU per injection", 2, [attr("tesla_coil", "takes up to 128")],
             put(0, 0, 0, "mfe[facing=east]", energy=128), put(1, 0, 0, "tesla_coil"), wait(1),
             read(1, 0, 0, "energy", "e"), check("abs($e - 128) < 0.5")),
        test("tesla coil drains 1 EU per tick while powered", 3, [attr("tesla_coil", "while redstone-powered it drains")],
             put(1, 7, 0, "tesla_coil", energy=10000), put(1, 8, 0, POWER), clock("t0"), read(1, 7, 0, "energy", "e1"), clock("t1"),
             wait(64), clock("t2"), read(1, 7, 0, "energy", "e2"), clock("t3"),
             check("$e1 - $e2 >= $t2 - $t1"), check("$e1 - $e2 <= $t3 - $t0")),
        test("tesla coil hurts a golem beside it", 3, [attr("tesla_coil", "while redstone-powered it drains")],
             floor, put(1, 7, 0, "tesla_coil", energy=2000), put(1, 8, 0, POWER), golem, dict(golem_health, save="before"), wait(40),
             dict(golem_health, save="after"), check("$after < $before")),
        test("tesla coil empties on a shock", 3, [attr("tesla_coil", "a shock that hits empties it")],
             floor, put(1, 7, 0, "tesla_coil", energy=2000), put(1, 8, 0, POWER), golem, wait(40),
             read(1, 7, 0, "energy", "e"), check("$e == 0")),
        keeps("tesla coil buffer", put(0, 0, 0, "tesla_coil", energy=5000), seen=[r"energy[^0-9]+5000"]),
    ]


def re_battery():
    """A re battery in a batbox's charge slot: it holds 10000 EU and takes 100 EU a tick."""
    name = "re_battery"
    stack = f'[{{Slot:0b,id:"{item(name)}",count:1,components:{{"minecraft:custom_data":{{charge:%d}}}}}}]'
    covers = [attr(name, "holds 10000 EU at tier 1")]

    def read_charge(key):
        return {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0],
                "save": {"name": key, "regex": r"charge\D+(\d+)"}}
    return [test("re_battery charges at 100 per tick", 2, covers, clock("a0"), put(0, 0, 0, "batbox", energy=40000, Items=stack % 0),
                 clock("a1"), wait(10), clock("b0"), read_charge("c0"), clock("b1"),
                 check("$c0 >= 100 * ($b0 - $a1) - 100"), check("$c0 <= 100 * ($b1 - $a0) + 100")),
            test("re_battery holds 10000 EU", 2, covers, put(0, 0, 0, "batbox", energy=40000, Items=stack % 9999), wait(10),
                 read_charge("c1"), check("$c1 == 10000"))]


LV_MV_SAFE = attr("lv_transformer", "explodes on an injection over its safe input")
MV_SAFE = attr("mv_transformer", "explodes on an injection over its safe input")
HV_SAFE = attr("hv_transformer", "explodes on an injection over 512 EU while powered")

SCENARIOS = {
    "batbox": [wrench("batbox")] + injected("batbox", 32, False, [attr("batbox", "explodes on any injection over 32")])
              + [batbox_side(side) for side in SIDES],
    "mfe": [wrench("mfe")] + injected("mfe", 128, False, [attr("mfe", "explodes on any injection over 128")]),
    "mfsu": [wrench("mfsu")] + injected("mfsu", 512, False, [attr("mfsu", "explodes on any injection over 512")]),
    "lv_transformer": [wrench("lv_transformer"), *flip("lv_transformer"),
                       *injected("lv_transformer", 128, False, [LV_MV_SAFE]), *injected("lv_transformer", 32, True, [LV_MV_SAFE])],
    "mv_transformer": [wrench("mv_transformer"), *flip("mv_transformer"),
                       *injected("mv_transformer", 512, False, [MV_SAFE]), *injected("mv_transformer", 128, True, [MV_SAFE])],
    "hv_transformer": [wrench("hv_transformer"), *flip("hv_transformer"), *injected("hv_transformer", 512, True, [HV_SAFE])],
    "generator": [generator_keeps(), generator_push()],
    "geothermal_generator": [geothermal("minecraft:lava_bucket"), geothermal(item("lava_cell"))],
    "water_mill": [water("minecraft:water_bucket", "water mill burns a water bucket for 100 EU", 1,
                         [attr("water_mill", "a water bucket gives")], 3),
                   water(item("water_cell"), "water mill burns a water cell for 200 EU", 2,
                         [attr("water_mill", "a water bucket gives")], 3),
                   ],
    "water_cell": [water(item("water_cell"), "water cell feeds the water mill for 200 EU", 2,
                         [attr("water_cell", "water mill fuel")], 4)],
    "solar_panel": [solar("solar panel sky output 200 to 400 EU", False, 200, 400),
                    solar("solar panel under a block makes nothing", True, 0, 0)],
    "tesla_coil": tesla(),
    "re_battery": re_battery(),
}
