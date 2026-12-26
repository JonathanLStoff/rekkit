"""Pipes: what they join, how fast they move things and what each material does."""

from gen_lib import MOD
from gen_steps import (CHEST, COAL, POWER, WAYS, became, check, crafted, holds, items, merge, put, read, saved, sees, shows, side,
                       test, wait, water)

IRON = "minecraft:iron_ingot"
GOLD = "minecraft:gold_ingot"
OFFSETS = {"east": [1, 0, 0], "west": [-1, 0, 0], "up": [0, 1, 0], "south": [0, 0, 1]}


def joins(pipe, level, covers, **sides):
    """`sides`: what stands there and whether the pipe joins it."""
    return test("joins", level, covers, put(0, 0, 0, pipe), [put(*OFFSETS[way], block) for way, (block, _) in sides.items()],
                wait(45), [shows(0, 0, 0, f"{MOD}:{pipe}", side(way, on)) for way, (_, on) in sides.items()])


def moving(*stacks, speed=0.01):
    """Items that have just come in from the west."""
    return saved({"next_id": len(stacks), "items": [
        {"id": n, "stack": {"item_id": item, "count": 1}, "from": "West", "to": None, "progress": 0.0, "speed": speed,
         "toward_center": True, "blacklist": ["West"], "color": None} for n, item in enumerate(stacks)]})


def speeds(pipe, covers, before, after):
    """An item that comes in at one speed goes on at another."""
    return test("changes an item's speed as it comes in", 3, covers, put(1, 0, 0, CHEST),
                put(0, 0, 0, pipe, state=moving(COAL, speed=before)), wait(5), sees(0, 0, 0, rf"speed\W+{after}"),
                wait(100), holds(1, 0, 0, COAL, "==1"))


def pulls(pipe, *then, mj="5.0f", source=((COAL, 10),), **nbt):
    """A chest, the pipe that pulls from it, a plain pipe and a chest."""
    return [put(-1, 0, 0, CHEST, Items=items(*source)), put(2, 0, 0, CHEST), put(1, 0, 0, "pipe_items_cobblestone"),
            put(0, 0, 0, pipe, mj=mj, **nbt), wait(230), *then]


def filters(**ways):
    """The filters of a diamond pipe: nine a side."""
    cells = [None] * 54
    for way, item in ways.items():
        cells[WAYS.index(way) * 9] = {"item_id": item, "count": 1}
    return saved(cells)


def flows(pipe, *then, ticks=260, puller="pipe_liquids_wood", mj="1.0f", mb=4000):
    """A tank, the pipe that pulls from it, `pipe` and a tank."""
    return [put(-1, 0, 0, "tank", fluids=water(mb)), put(2, 0, 0, "tank"), put(1, 0, 0, pipe),
            put(0, 0, 0, puller, mj=mj), wait(ticks), *then]


def arrived(x, name):
    return read(x, 0, 0, "fluids[0].Amount", name)


def rate(pipe, covers, fast):
    """The same pull through this pipe and through one of the other rate, side by side."""
    other = "pipe_liquids_cobblestone" if fast else "pipe_liquids_gold"
    row = lambda z, kind: [put(-1, 0, z, "tank", fluids=water(4000)), put(2, 0, z, "tank"), put(1, 0, z, kind),
                           put(0, 0, z, "pipe_liquids_emerald", mj="4.0f")]
    better = "$this > $other * 2" if fast else "$other > $this * 2"
    # Measured at 30 ticks: by 60 the gold pipe has already moved all 1000 mB, so the ratio is capped.
    return test("its rate beside a pipe of the other rate", 3, covers, row(0, pipe), row(2, other), wait(30),
                read(2, 0, 0, "fluids[0].Amount", "this"), read(2, 0, 2, "fluids[0].Amount", "other"),
                check("$this > 0"), check(better))


def section(pipe, covers):
    """Pulled into a pipe with no way out, the liquid stops at 250 mB in each section."""
    return test("a section holds 250 mB", 2, covers, put(-1, 0, 0, "tank", fluids=water(8000)), put(1, 0, 0, pipe),
                put(0, 0, 0, "pipe_liquids_emerald", mj="4.0f"), wait(200), sees(1, 0, 0, r"amount_mb\W+250\b"),
                arrived(-1, "left"), check("$left > 6500"))


def turning(pipe, covers, level, end):
    """A wrench moves the one exit from the side above to the one in the east and back."""
    # The pipe is placed from the hand (onBlockPlaced switches it to the first accepting side, up); the setblock only gives the
    # contract check a placed block at the wrench's cell, and the break takes it away again.
    return test("a wrench turns its exit", level, covers, put(0, 0, 0, pipe), {"break": [0, 0, 0]}, wait(5),
                put(-1, 0, 0, "minecraft:stone"), put(1, 0, 0, end), put(0, 1, 0, end),
                {"use": f"{MOD}:{pipe}", "on": [-1, 0, 0], "face": "east"}, wait(45),
                shows(0, 0, 0, f"{MOD}:{pipe}", ".*facing[^a-z]+up"), {"use": f"{MOD}:wrench", "on": [0, 0, 0]}, wait(5),
                shows(0, 0, 0, f"{MOD}:{pipe}", ".*facing[^a-z]+east"), {"use": f"{MOD}:wrench", "on": [0, 0, 0]}, wait(5),
                shows(0, 0, 0, f"{MOD}:{pipe}", ".*facing[^a-z]+up"))


def powers(pipe):
    """A wooden power pipe with 150 MJ, `pipe` and a laser. The laser asks for power only below 200 MJ (TileLaser.powerRequest),
    so 500 MJ would stop at its 200: the rest decays in the pipe (PipeTransportPower.step). 150 MJ keeps it asking."""
    return [put(2, 0, 0, "laser"), put(1, 0, 0, pipe), put(0, 0, 0, "pipe_power_wood", mj="150.0f")]


def full(resistance):
    """A power pipe with 10000 MJ in one side."""
    none = [0] * 6
    return saved({"stored_now": none, "stored_next": [10000.0, 0, 0, 0, 0, 0], "query_now": none, "query_next": none,
                  "display": none, "overload": False, "resistance": resistance, "at": 0})


def explodes(pipe, covers, resistance):
    # High above the floor, which the blast must leave alone.
    return test("explodes at 10000 MJ in a side", 3, covers, put(0, 5, 0, pipe, state=full(resistance)), wait(10),
                {"expect_blocks": [0, 5, 0, 0, 5, 0, f"{MOD}:{pipe}", "==0"]}, area=[6, 6, 10])


def loses(pipe, covers, least, most):
    """What comes in at the laser of the MJ the wooden pipe gave."""
    return test("the share of the power it lets through", 3, covers, powers(pipe), wait(100), read(2, 0, 0, "mj", "came"),
                read(0, 0, 0, "mj", "left"), check("$came > 50"), check(f"$came <= (150 - $left) * {most}"),
                check(f"$came >= (150 - $left) * {least}"))


STONE, COBBLE, WOOD = f"{MOD}:pipe_items_stone", f"{MOD}:pipe_items_cobblestone", f"{MOD}:pipe_items_wood"
FLOWN = [arrived(2, "came"), arrived(-1, "left"), check("$came > 900"), check("$came <= 1000"), check("$left == 3000")]

SCENARIOS = {
    "pipe_items_cobblestone": [
        joins("pipe_items_cobblestone", 2, "cobblestone item pipe; refuses stone pipes", east=(STONE, False), west=(COBBLE, True)),
        speeds("pipe_items_cobblestone", "slows items to the normal speed, 0.01 a tick; refuses stone pipes", 0.02, r"0\.01\b"),
    ],
    "pipe_items_stone": [
        joins("pipe_items_stone", 2, "stone item pipe; refuses cobblestone pipes", east=(COBBLE, False), west=(STONE, True)),
        speeds("pipe_items_stone", "slows items by 0.005 a pipe, to 0.01 at least; no routing filter", 0.02, r"0\.01(5|49)"),
    ],
    "pipe_items_gold": [
        joins("pipe_items_gold", 2, "gold item pipe; joins item pipes and inventories", east=(CHEST, True), west=(COBBLE, True)),
        speeds("pipe_items_gold", "doubles the speed of an item that comes in", 0.01, r"0\.02\b"),
    ],
    "pipe_items_diamond": [
        test("sorts by its filters", level, covers, put(1, 0, 0, CHEST), put(0, 1, 0, CHEST), put(0, 0, 1, CHEST),
             put(0, 0, 0, "pipe_items_diamond", filters=filters(east=COAL, up=IRON), state=moving(COAL, IRON, GOLD)), wait(130),
             holds(1, 0, 0, COAL, "==1"), holds(0, 1, 0, IRON, "==1"), holds(0, 0, 1, GOLD, "==1"))
        for level, covers in [(2, "diamond item pipe; 9 filter slots per side (54 total)"),
                              (3, "a side with a filter passes only matching item id (and subtype if damageable); sides with no "
                                  "filter route by default")]],
    "pipe_items_emerald": [
        test("pulls what its filters name, in turn", level, covers,
             pulls("pipe_items_emerald", holds(2, 0, 0, COAL, "==3"), merge(0, 0, 0, mj="200.0f"), wait(260), holds(2, 0, 0, IRON, "==2"), holds(2, 0, 0, GOLD, "==0"),
                   source=((GOLD, 5), (COAL, 3), (IRON, 2)), mj="200.0f",
                   filters=saved([{"item_id": COAL, "count": 1}, {"item_id": IRON, "count": 1}])))
        for level, covers in [(2, "emerald item pipe; 9 round-robin filter slots"),
                              (3, "extracts from selective inventories, costs stack count MJ")]],
    "pipe_items_iron": [
        turning("pipe_items_iron", "iron item pipe; wrench cycles its single output side", 2, CHEST),
        test("sends items out of one side, which redstone changes", 3,
             "sends items only out of the stored side; redstone toggles it; default speed", put(1, 0, 0, CHEST),
             put(0, 1, 0, CHEST), put(0, 0, 0, "pipe_items_iron"), wait(45), merge(0, 0, 0, state=moving(COAL, COAL)),
             wait(120), holds(0, 1, 0, COAL, "==2"), holds(1, 0, 0, COAL, "==0"),
             put(0, 0, 1, POWER), wait(10), shows(0, 0, 0, f"{MOD}:pipe_items_iron", ".*facing[^a-z]+east")),
    ],
    "pipe_items_obsidian": [
        test("sucks up an item and what a cart holds", 2, "obsidian item pipe; sucks items and minecarts", put(-1, 0, 0, CHEST),
             put(0, 0, 0, "pipe_items_obsidian", mj="200.0f"),
             {"summon": "minecraft:chest_minecart", "at": [1, 0, 0], "nbt": f'{{Items:[{{Slot:0b,id:"{IRON}",count:1}}]}}'},
             {"summon": "minecraft:item", "at": [1, 0, 0], "nbt": f'{{Item:{{id:"{COAL}",count:1}}}}'},
             wait(150), holds(-1, 0, 0, COAL, "==1"), holds(-1, 0, 0, IRON, "==1")),
        test("reaches four blocks, for its power", 3,
             "tries distances 1..4, costs distance MJ per item, 1 MJ idle; configure(25,1,64,1,256)",
             put(-1, 0, 0, CHEST), put(0, 0, 0, "pipe_items_obsidian"),
             {"summon": "minecraft:item", "at": [4, 0, 0], "nbt": f'{{Item:{{id:"{COAL}",count:1}}}}'},
             wait(130), holds(-1, 0, 0, COAL, "==0"), put(0, 0, 0, "minecraft:air"), wait(2),
             put(0, 0, 0, "pipe_items_obsidian", mj="200.0f"), wait(220), holds(-1, 0, 0, COAL, "==1"), area=[9, 6]),
    ],
    "pipe_items_sandstone": [
        joins("pipe_items_sandstone", 2, "sandstone item pipe; only joins other pipes", east=(CHEST, False), west=(COBBLE, True)),
        joins("pipe_items_sandstone", 3, "does not connect to inventories or machines", east=(CHEST, False),
              south=("minecraft:furnace", False), west=(WOOD, True)),
    ],
    "pipe_items_void": [
        test("destroys what comes in", level, covers, put(-1, 0, 0, CHEST, Items=items((COAL, 5))), put(1, 0, 0, "pipe_items_void"),
             put(2, 0, 0, CHEST), put(0, 0, 0, "pipe_items_wood", mj="5.0f"), wait(230), holds(-1, 0, 0, COAL, "==0"),
             holds(2, 0, 0, COAL, "==0"), {"expect_entity": ["minecraft:item", "==0"], "radius": 5})
        for level, covers in [(2, "void item pipe; items vanish at the centre"), (3, "drop sets stack size 0 (destroyed)")]],
    "pipe_items_wood": [
        joins("pipe_items_wood", 2, "wood item pipe; joins inventories, not wood pipes", east=(CHEST, True), west=(WOOD, False)),
        test("pulls an item for each MJ", 3, "extracts from the inventory it points at, 1 MJ per item; MJ left over is lost",
             pulls("pipe_items_wood", holds(-1, 0, 0, COAL, "==5"), holds(2, 0, 0, COAL, "==5"))),
    ],
    "pipe_liquids_cobblestone": [
        section("pipe_liquids_cobblestone", "cobblestone liquid pipe, 250 mB per section"),
        rate("pipe_liquids_cobblestone", "flowRate 10 per tick, travelDelay 12; refuses stone pipes", False),
        joins("pipe_liquids_cobblestone", 3, "flowRate 10 per tick, travelDelay 12; refuses stone pipes",
              east=(f"{MOD}:pipe_liquids_stone", False), west=(f"{MOD}:pipe_liquids_cobblestone", True)),
    ],
    "pipe_liquids_stone": [
        section("pipe_liquids_stone", "stone liquid pipe, 250 mB per section"),
        rate("pipe_liquids_stone", "flowRate 10 per tick, travelDelay 12; refuses cobblestone pipes", False),
        joins("pipe_liquids_stone", 3, "flowRate 10 per tick, travelDelay 12; refuses cobblestone pipes",
              east=(f"{MOD}:pipe_liquids_cobblestone", False), west=(f"{MOD}:pipe_liquids_stone", True)),
    ],
    "pipe_liquids_gold": [
        section("pipe_liquids_gold", "gold liquid pipe, 250 mB per section"),
        rate("pipe_liquids_gold", "flowRate 40 per tick, travelDelay 4", True),
    ],
    "pipe_liquids_emerald": [
        test("a section holds 250 mB", 2, "emerald liquid pipe, 250 mB per section", put(-1, 0, 0, "tank", fluids=water(8000)),
             put(0, 0, 0, "pipe_liquids_emerald", mj="4.0f"), wait(120), sees(0, 0, 0, r"amount_mb\W+250\b")),
        test("pulls faster than wood", 3, "pulls from the tank it points at as wood does, 40 mB a tick",
             [[put(-1, 0, z, "tank", fluids=water(4000)), put(2, 0, z, "tank"), put(1, 0, z, "pipe_liquids_gold"),
               put(0, 0, z, pipe, mj="1.0f")] for z, pipe in [(0, "pipe_liquids_emerald"), (2, "pipe_liquids_wood")]],
             wait(45), read(2, 0, 0, "fluids[0].Amount", "emerald"), read(2, 0, 2, "fluids[0].Amount", "wood"),
             check("$emerald > $wood * 2")),
    ],
    "pipe_liquids_iron": [
        turning("pipe_liquids_iron", "iron liquid pipe; one output side", 2, f"{MOD}:tank"),
        turning("pipe_liquids_iron", "the wrench sets the output side like the item pipe", 3, f"{MOD}:tank"),
        test("lets liquid out of one side", 3, "the wrench sets the output side like the item pipe",
             put(-1, 0, 0, "tank", fluids=water(4000)), put(1, 1, 0, "tank"), put(2, 0, 0, "tank"),
             put(1, 0, 0, "pipe_liquids_iron"), put(0, 0, 0, "pipe_liquids_wood", mj="1.0f"), wait(200),
             shows(1, 0, 0, f"{MOD}:pipe_liquids_iron", ".*facing[^a-z]+up"), read(1, 1, 0, "fluids[0].Amount", "up"),
             check("$up > 500"), {"ctl": ["command", "data get block {x} {y} {z}"], "at": [2, 0, 0], "expect": "^(?!.*water)"}),
    ],
    "pipe_liquids_sandstone": [
        joins("pipe_liquids_sandstone", 2, "sandstone liquid pipe; only joins pipes", east=(f"{MOD}:tank", False),
              west=(f"{MOD}:pipe_liquids_stone", True)),
        test("takes liquid from a pipe", 3, "accepts fill only from pipes", put(-1, 0, 0, "tank", fluids=water(4000)),
             put(1, 0, 0, "pipe_liquids_sandstone"), put(2, 0, 0, "pipe_liquids_cobblestone"), put(3, 0, 0, "tank"),
             put(1, 0, 1, "tank", fluids=water(4000)), put(0, 0, 0, "pipe_liquids_wood", mj="1.0f"), wait(260),
             read(3, 0, 0, "fluids[0].Amount", "came"), read(1, 0, 1, "fluids[0].Amount", "beside"), check("$came > 800"),
             check("$beside == 4000")),
    ],
    "pipe_liquids_void": [
        test("destroys what comes in", level, covers,
             flows("pipe_liquids_void", arrived(-1, "left"), check("$left == 3000"),
                   {"ctl": ["command", "data get block {x} {y} {z}"], "at": [2, 0, 0], "expect": "^(?!.*water)"}))
        for level, covers in [(2, "void liquid pipe; fluid vanishes"), (3, "fill returns the amount, so the liquid is destroyed")]],
    "pipe_liquids_wood": [
        joins("pipe_liquids_wood", 2, "wood liquid pipe; 250 mB per section; refuses wood pipes",
              east=(f"{MOD}:tank", True), west=(f"{MOD}:pipe_liquids_wood", False)),
        test("moves a bucket for each MJ", 3, "pulls up to 1000 mB from the tank in front, 1 MJ per 1000 mB; flowRate 10",
             flows("pipe_liquids_cobblestone", *FLOWN)),
    ],
    "pipe_power_wood": [
        test("shuts while it is too full", 2, "wood power pipe; overheats", put(0, 0, 0, "pipe_power_wood", mj="1500.0f"), wait(20),
             sees(0, 0, 0, "mj_shut")),
        test("loses little alone and feeds a power pipe", 3, "stores up to 1000 MJ, loses 1 MJ every 100 ticks and gives a power "
             "pipe a 40th and 4 MJ a tick above 40 MJ", put(0, 0, 0, "pipe_power_wood", mj="500.0f"), wait(150),
             read(0, 0, 0, "mj", "alone"), check("$alone >= 495"), check("$alone < 500"), put(1, 0, 0, "pipe_power_stone"),
             put(2, 0, 0, "laser"), wait(20), read(0, 0, 0, "mj", "fed"), check("$fed < $alone - 100")),
    ],
    "pipe_power_stone": [
        joins("pipe_power_stone", 2, "stone power pipe; joins power pipes and machines", east=(f"{MOD}:laser", True),
              west=(f"{MOD}:pipe_power_gold", True), south=(CHEST, False)),
        explodes("pipe_power_stone", "10000 MJ per side explodes; resistance 0.05 with usePipeLoss", 0.05),
        loses("pipe_power_stone", "10000 MJ per side explodes; resistance 0.05 with usePipeLoss", 0.8, 0.96),
    ],
    "pipe_power_gold": [
        joins("pipe_power_gold", 2, "gold power pipe; joins power pipes and machines", east=(f"{MOD}:laser", True),
              west=(f"{MOD}:pipe_power_stone", True), south=(CHEST, False)),
        explodes("pipe_power_gold", "resistance 0.005 (vs 0.05 default); explodes at 10000 MJ per side", 0.005),
        test("lets more through than stone", 3, "resistance 0.005 (vs 0.05 default); 150 MJ, below the laser's 200 request cut-off",
             [[put(2, 0, z, "laser"), put(1, 0, z, pipe), put(0, 0, z, "pipe_power_wood", mj="150.0f")]
              for z, pipe in [(0, "pipe_power_gold"), (2, "pipe_power_stone")]], wait(100),
             read(2, 0, 0, "mj", "gold"), read(2, 0, 2, "mj", "stone"), check("$gold > $stone * 1.02")),
    ],
    "pipe_structure_cobblestone": [
        joins("pipe_structure_cobblestone", 2, "structure pipe; joins only structure pipes",
              east=(f"{MOD}:pipe_structure_cobblestone", True), west=(COBBLE, False)),
        test("an iron pipe never points at it", 3, "an iron pipe's exit skips it", put(0, 1, 0, "pipe_structure_cobblestone"),
             put(1, 0, 0, CHEST), put(0, 0, 0, "pipe_items_iron"), wait(45),
             shows(0, 0, 0, f"{MOD}:pipe_items_iron", ".*facing[^a-z]+east"), {"use": f"{MOD}:wrench", "on": [0, 0, 0]}, wait(5),
             shows(0, 0, 0, f"{MOD}:pipe_items_iron", ".*facing[^a-z]+east")),
    ],
    "pipe_waterproof": [
        test("makes a liquid pipe", 2, "crafted with an item pipe, it makes the liquid pipe of that material",
             crafted(f"{MOD}:pipe_liquids_gold", [f"{MOD}:pipe_waterproof", f"{MOD}:pipe_items_gold"])),
    ],
}
