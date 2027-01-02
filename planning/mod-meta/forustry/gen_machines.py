"""The factory machines and engines (RenderMachine, RenderEngine, RenderMill). The models are what stands still; the
mod draws tank levels, pistons and blades. Run with `python mods/forustry/gen_machines.py`."""

import json

from gen_core_blocks import contract, proves
from gen_lib import (ASSETS, DATA, DISPLAY, MOD, STAND, TURN, art, block, blockstate, cube, held, recipe, tag,
                     unfolded, write)
from gen_steps import (POWER, holds, items, keeps, merge, put, saved, sees, test, use, wait, water)

CLOSE = {"ctl": ["close"]}
SURVIVAL = {"command": "gamemode survival @a"}
FACINGS = {"facing": {"type": "enum", "values": list(TURN)}}
ENGINE_STATES = {"facing": {"type": "enum", "values": sorted(STAND)},
                 "stage": {"type": "enum", "values": ["low", "medium", "high", "higher", "highest"]}}


def of(name):
    return f"{MOD}:{name}"


def slots(stacks):
    """{slot: "id" or ("id", count)} as `Items`."""
    pairs = [(n, s if isinstance(s, tuple) else (s, 1)) for n, s in sorted(stacks.items())]
    return "[" + ",".join(f'{{Slot:{n}b,id:"{i if ":" in i else of(i)}",count:{c}}}' for n, (i, c) in pairs) + "]"


def tanks(*stacks):
    """(fluid, mb) for each tank in the Java's order; a fluid without a namespace is the mod's."""
    one = lambda f, mb: f'{{Fluid:"{f if ":" in f else of("fluid_" + f)}",Amount:{mb}}}'
    return "[" + ",".join(one(*s) for s in stacks) + "]"


def tank(fluid, mb):
    """What the data of a machine says of a tank holding `mb` (a regex) of `fluid`."""
    fluid = fluid if ":" in fluid else of("fluid_" + fluid)
    return rf"(Fluid\W+{fluid}\W+Amount\W+{mb}\b|Amount\W+{mb}\W+Fluid\W+{fluid}\b)"


def screen(name, *seen, **nbt):
    """Opens the machine and reads (slot, item) pairs."""
    return [put(0, 0, 0, name, **nbt), {"interact": [0, 0, 0]}, wait(5),
            *[{"expect_slot": [300 + n, i if ":" in i else of(i), "==1"]} for n, i in seen], CLOSE]


def placed(name):
    """The item puts the block down."""
    return [put(0, 0, 0, "minecraft:stone"), use(of(name), 0, 0, 0), wait(5),
            {"expect_blocks": [-1, 0, -1, 1, 1, 1, of(name), "==1"]}]


def fed(name, good, bad, **nbt):
    """A hopper above gives what the slot takes and keeps what it does not."""
    good, bad = (i if ":" in i else of(i) for i in (good, bad))
    return [put(0, 0, 0, name, **nbt), put(0, 1, 0, "minecraft:hopper", Items=items(bad, good)), wait(30),
            holds(0, 0, 0, good, "==1"), holds(0, 1, 0, bad, "==1")]


def emptied(name, out, stays, stacks, **nbt):
    """A hopper below takes the output only."""
    out, stays = (i if ":" in i else of(i) for i in (out, stays))
    return [put(0, 1, 0, name, Items=slots(stacks), **nbt), put(0, 0, 0, "minecraft:hopper"), wait(40),
            holds(0, 0, 0, out), holds(0, 1, 0, stays), holds(0, 0, 0, stays, "==0")]


def run(times, ticks, **nbt):
    """Waits, filling the store again between."""
    return [[merge(0, 0, 0, **nbt), wait(ticks)] for _ in range(times)]


def gauge(at, source, size, grow, shows, full):
    return {"at": at, "from": source, "size": size, "grow": grow, "shows": shows, "full": full}


def tank_gauge(at, full=10000):
    return gauge(at, [176, 0], [16, 58], "up", "fluid", full)


def takes_power(name):
    """An engine of ours gives a machine RF; a dynamo of another mod too, and an old wooden engine its MJ."""
    engine = lambda block, **nbt: [put(1, 0, 0, name, energy=0), put(0, 0, 0, block, **nbt), put(0, 1, 0, POWER)]
    return [
        test("takes RF from the engine that faces it", 3, "takes RF on every side, up to its most a push, into its store",
             *engine("engine_electric[facing=east]", energy=5000), wait(60), sees(1, 0, 0, r"energy\W+[1-9]\d\d"),
             sees(0, 0, 0, r"energy\W+(?!5000)\d+\b")),
        test("takes RF from a dynamo", 3, "takes RF of other mods", *engine(
             "thermal_rustpansion:dynamo_steam[facing=east]", fluids=water(4000), Items=items("minecraft:coal")),
             wait(60), sees(1, 0, 0, r"energy\W+[1-9]")) | {"with": ["thermal_rustpansion"]},
        test("takes MJ at 10 RF each", 3, "takes MJ on every side, 10 RF for each", *engine("buildrust:engine_wood[facing=east]"),
             wait(300), sees(1, 0, 0, r"energy\W+[1-9]\d")) | {"with": ["buildrust"]},
    ]


def grid(origin, columns, rows):
    return [[origin[0] + 18 * k, origin[1] + 18 * n] for n in range(rows) for k in range(columns)]


def menu(name, count):
    write(DATA / f"horizon/menu/{name}.json", {"slots": count, "data_slots": 24})


def screen_facts(name, title, sheet, count, places, gauges, height=166):
    menu(name, count)
    art(sheet, name, kind="gui")
    return {"size": [176, height], "title": title, "slots": places, "gauges": gauges}


def machine_block(name, title, states=None, default=None, template="minecraft:glass"):
    block(name, title, 1.5, tool="pickaxe", sounds="minecraft:iron_block", template=template,
          states=states, default=default)
    # BlockForustry sets no harvest level: a pickaxe only mines it faster.
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["requires_tool"] = False
    write(path, data)
    held(name, f"block/{name}")


def sheets(name, *parts):
    """Copies the model sheets "bottler_base" as textures/block of the same name."""
    return [art(part, part) for part in (name, *parts)]


def turned(element):
    """A quarter clockwise about y."""
    (x1, y1, z1), (x2, y2, z2) = element["from"], element["to"]
    around = {"north": "east", "east": "south", "south": "west", "west": "north", "up": "up", "down": "down"}
    faces = {around[side]: {**face, **({"rotation": (face.get("rotation", 0) + {"up": 90, "down": 270}[side]) % 360} if side in ("up", "down") else {})}
             for side, face in element["faces"].items()}
    return {**element, "from": [16 - z2, y1, x1], "to": [16 - z1, y2, x2], "faces": faces}


def lying(element):
    """What `x: 90` of a blockstate does to an element: its top turned to the north."""
    (x1, y1, z1), (x2, y2, z2) = element["from"], element["to"]
    around = {"up": ("north", 180), "north": ("down", 180), "down": ("south", 0), "south": ("up", 0), "east": ("east", 90),
              "west": ("west", 270)}
    faces = {}
    for side, face in element["faces"].items():
        to, more = around[side]
        faces[to] = {**face, "rotation": (face.get("rotation", 0) + more) % 360}
    return {**element, "from": [x1, z1, 16 - y2], "to": [x2, z2, 16 - y1], "faces": faces}


def model(path, textures, elements, particle):
    write(ASSETS / f"models/block/{path}.json", {
        "textures": {**{k: f"{MOD}:block/{v}" for k, v in textures.items()}, "particle": f"{MOD}:block/{particle}"},
        "display": DISPLAY, "render_type": "minecraft:cutout", "elements": elements})


def renderer_machine(name, sheet=None):
    """RenderMachine's boxes, lying with their axis north."""
    base, resource, product = (f"{sheet or name}_{p}" for p in ("base", "tank_resource_empty", "tank_product_empty"))
    reference = sheets(base, resource, product)[0]
    upright = [unfolded((0, 0, 0), (16, 4, 16), (0, 0), "base"), unfolded((0, 12, 0), (16, 4, 16), (0, 0), "base"),
               unfolded((2, 0, 2), (12, 16, 6), (0, 0), "resource"), unfolded((2, 0, 8), (12, 16, 6), (0, 0), "product")]
    textures = {"base": base, "resource": resource, "product": product}
    model(name, textures, [turned(e) for e in upright], base)
    model(f"{name}_item", textures, [lying(turned(e)) for e in upright], base)
    held(name, f"block/{name}_item")
    blockstate(name, {f"facing={side}": (name, STAND[side]) for side in TURN})
    return reference


def machines():
    art("ledger", "ledger", kind="gui")
    art("misc/energy", "ledger_energy", kind="item")
    bronze, gear = "#c:ingots/bronze", lambda m: of(f"gear_{m}")
    casing, glass = of("sturdy_casing"), "#c:glass_blocks"
    tag("c/tags/item/ingots/bronze", "ingot_bronze")
    tag("c/tags/item/ingots/tin", "ingot_tin")
    around = lambda w, x, y=casing: ({"#": w, "X": x, "Y": y}, ["X#X", "#Y#", "X#X"])
    sided = lambda x: ({"#": glass, "X": x, "Y": casing}, ["X#X", "XYX", "X#X"])
    crafting = {
        "bottler": around(glass, of("can_empty")), "carpenter": sided(bronze), "centrifuge": sided("#c:ingots/copper"),
        "fermenter": around(glass, gear("bronze")), "moistener": around(glass, gear("copper")),
        "squeezer": sided("#c:ingots/tin"), "still": around(glass, "#c:dusts/redstone"),
        "rainmaker": around(glass, gear("tin"), of("hardened_casing")), "raintank": sided("#c:ingots/iron"),
        "fabricator": ({"#": glass, "X": "#c:ingots/gold", "Y": casing, "Z": "#c:chests/wooden"}, ["X#X", "#Y#", "XZX"]),
    }
    for name, (key, pattern) in crafting.items():
        recipe(name, pattern, key)

    def powered(name, title, count, places, gauges, sheet, scenarios, height=166, energy="consumer"):
        machine_block(name, title, FACINGS, {"facing": "north"})
        reference = renderer_machine(name)
        gui = screen_facts(name, title, sheet, count, places, gauges, height)
        contract(name, [proves("is placed by its item", [(name, 0)], *placed(name)), *scenarios,
                        *(takes_power(name) if energy else [])], shape="full",
                 facing="horizontal", faces={"all": reference}, gui=gui,
                 energy={"role": energy} if energy else None)

    # Bottler
    n = "bottler"
    full = dict(fluids=tanks(("juice", 1000)), energy=6000)
    powered(n, "Bottler", 3, [[116, 19], [116, 55], [26, 38]],
            [tank_gauge([53, 17]), gauge([80, 39], [176, 74], [24, 16], "right", "progress", 25)], "bottler", [
        proves("fills a can from its tank", [(n, 2)], put(0, 0, 0, n, Items=slots({0: ("can_empty", 2)}), **full), wait(60),
               holds(0, 0, 0, of("can_juice"), "==1"), holds(0, 0, 0, of("can_empty"), "==1")),
        proves("empties a full can into its tank", [(n, 2), (n, 1)], put(0, 0, 0, n, Items=slots({2: "can_juice"})), wait(45),
               holds(0, 0, 0, of("can_juice"), "==0"), sees(0, 0, 0, tank("juice", 1000))),
        proves("fills nothing without power", [(n, 2)], put(0, 0, 0, n, Items=slots({0: "can_empty"}), fluids=full["fluids"]),
               wait(60), holds(0, 0, 0, of("can_empty"), "==1"), holds(0, 0, 0, of("can_juice"), "==0")),
        proves("shows its slots", [(n, 3)], *screen(n, (0, "can_empty"), (1, "can_juice"), Items=slots({0: "can_empty", 1: "can_juice"}))),
        keeps("its tank and cans", put(0, 0, 0, n, Items=slots({1: "can_juice"}), fluids=full["fluids"]),
              seen=[tank("juice", 1000), "can_juice"]) | {"covers": [proves("x", [(n, 4)])["covers"][0]], "for": [n]},
        proves("takes empty cans from above", [(n, 5)], *fed(n, "can_empty", "minecraft:stick")),
        proves("gives only its output below", [(n, 5)], *emptied(n, "can_juice", "can_empty", {0: "can_empty", 1: "can_juice"})),
    ])

    # Carpenter: eight dirt round a mulch make humus, with 1000 mb of water, 25 ticks, 1530 RF
    n = "carpenter"
    dirt, mulch = "minecraft:dirt", of("mulch")
    humus = dict(state=saved({"grid": [dirt] * 4 + [mulch] + [dirt] * 4}), fluids=water(2000))
    stock = slots({12: (dirt, 8), 13: "mulch"})
    powered(n, "Carpenter", 30, [[83, 20], [120, 56], [120, 20], *grid((8, 90), 9, 2)],
            [tank_gauge([150, 17]), gauge([98, 51], [176, 60], [4, 16], "up", "progress", 25)], "carpenter", [
        proves("makes humus from its grid", [(n, 2), (n, 1)], put(0, 0, 0, n, Items=stock, energy=6000, **humus), wait(80),
               holds(0, 0, 0, of("soil_humus"), "==9"), holds(0, 0, 0, dirt, "==0"), sees(0, 0, 0, tank("minecraft:water", 1000))),
        proves("makes nothing without water", [(n, 2)], put(0, 0, 0, n, Items=stock, energy=6000, state=humus["state"]), wait(80),
               holds(0, 0, 0, of("soil_humus"), "==0"), holds(0, 0, 0, dirt, "==8")),
        proves("shows its stock", [(n, 3)], *screen(n, (12, dirt), (10, "soil_humus"), Items=slots({10: "soil_humus", 12: dirt}))),
        keeps("its tank and grid", put(0, 0, 0, n, **humus), seen=[tank("minecraft:water", 2000), "mulch"])
        | {"covers": [proves("x", [(n, 4)])["covers"][0]], "for": [n]},
        *[test(title, 3, title, put(0, 0, 0, n, Items=slots(dict(enumerate(stock, 12))), energy=6000, fluids=tanks(fluid),
                                    state=saved({"grid": grid})), run(cycles, 60, energy=6000), holds(0, 0, 0, of(made), count))
          for title, made, count, cycles, fluid, grid, stock in (
              ("weaves a backpack bigger", "miner_bag_t2", "==1", 18, ("minecraft:water", 1000),
               [of(x) if ":" not in x else x for x in ("woven_silk", "minecraft:diamond", "woven_silk", "woven_silk", "miner_bag",
                                                       *["woven_silk"] * 4)],
               [("woven_silk", 7), "minecraft:diamond", "miner_bag"]),
              ("glues nine stamps", "stamps_1n", "==9", 2, ("seed_oil", 300),
               [of("apatite")] * 3 + ["minecraft:paper"] * 3 + [""] * 3, [("apatite", 3), ("minecraft:paper", 3)]),
              ("folds a letter", "letters", "==1", 2, ("minecraft:water", 250),
               [of("wood_pulp")] * 6 + [""] * 3, [("wood_pulp", 6)]))],
        proves("takes ingredients and boxes from above", [(n, 5)], put(0, 0, 0, n),
               put(0, 1, 0, "minecraft:hopper", Items=items(dirt, of("carton"))), wait(30), holds(0, 0, 0, dirt, "==1"),
               sees(0, 0, 0, r"(Slot\W+9b[^}]*carton|carton[^}]*Slot\W+9b)")),
        proves("gives only its product below", [(n, 5)], *emptied(n, "soil_humus", dirt, {10: "soil_humus", 12: dirt})),
    ], height=218)

    # Centrifuge: a honey comb, 100 ticks and 4800 RF, is beeswax and 9 in 10 a honey drop
    n = "centrifuge"
    powered(n, "Centrifuge", 10, [[30, 37], *grid((98, 19), 3, 3)],
            [gauge([58, 37], [176, 1], [4, 16], "up", "progress", 100)], "centrifugesocket", [
        proves("spins combs into wax", [(n, 2)], put(0, 0, 0, n, Items=slots({0: ("honey_comb", 4)}), energy=7500),
               *run(4, 110, energy=7500), holds(0, 0, 0, of("beeswax"), ">=2"), holds(0, 0, 0, of("honey_comb"), "<=2")),
        proves("spins nothing without power", [(n, 2)], put(0, 0, 0, n, Items=slots({0: "honey_comb"})), wait(150),
               holds(0, 0, 0, of("honey_comb"), "==1"), holds(0, 0, 0, of("beeswax"), "==0")),
        proves("shows its slots", [(n, 3), (n, 1)], *screen(n, (0, "honey_comb"), (1, "beeswax"),
                                                            Items=slots({0: "honey_comb", 1: "beeswax"}))),
        keeps("its items", put(0, 0, 0, n, Items=slots({1: "beeswax"})), seen=["beeswax"])
        | {"covers": [proves("x", [(n, 4)])["covers"][0]], "for": [n]},
        proves("takes combs from above", [(n, 5)], *fed(n, "honey_comb", "minecraft:stick")),
        proves("gives only its outputs below", [(n, 5)], *emptied(n, "beeswax", "honey_comb", {0: "honey_comb", 1: "beeswax"})),
    ])

    # Fermenter: a sapling is 250 mb of biomass from water, 56 mb a cycle of 20 ticks and 6300 RF
    n = "fermenter"
    brew = dict(Items=slots({0: "minecraft:oak_sapling", 1: "fertilizer_compound"}), fluids=tanks(("minecraft:water", 3000)))
    fed_up = saved({"fuel": 200, "fuel_total": 200, "fuel_value": 56})  # a second fertilizer stays in its slot
    powered(n, "Fermenter", 5, [[85, 23], [75, 57], [150, 58], [150, 22], [10, 40]],
            [tank_gauge([35, 19]), tank_gauge([125, 19]), gauge([98, 47], [176, 79], [4, 16], "up", "fuel", 200),
             gauge([74, 33], [176, 61], [4, 16], "up", "progress", 250)], "fermenter", [
        proves("ferments a sapling to biomass", [(n, 2), (n, 1), (n, 7)], put(0, 0, 0, n, energy=12000, **brew),
               *run(10, 20, energy=12000), sees(0, 0, 0, tank("biomass", 250)), sees(0, 0, 0, tank("minecraft:water", 2720)),
               holds(0, 0, 0, "minecraft:oak_sapling", "==0")),
        proves("ferments nothing without fuel", [(n, 3)],
               put(0, 0, 0, n, Items=slots({0: ("minecraft:oak_sapling", 2)}), fluids=brew["fluids"], energy=12000), wait(100),
               holds(0, 0, 0, "minecraft:oak_sapling", "==1"), sees(0, 0, 0, tank("minecraft:water", 3000))),
        proves("shows its slots", [(n, 4)], *screen(n, (0, "minecraft:oak_sapling"), (1, "fertilizer_compound"),
                                                    Items=brew["Items"], state=fed_up)),
        keeps("its tanks and fuel slot", put(0, 0, 0, n, Items=slots({1: "fertilizer_compound"}), state=fed_up,
                                             fluids=tanks(("minecraft:water", 3000), ("biomass", 500))),
              seen=[tank("minecraft:water", 3000), tank("biomass", 500), "fertilizer_compound"])
        | {"covers": [proves("x", [(n, 5)])["covers"][0]], "for": [n]},
        proves("takes fuel from above", [(n, 6)], put(0, 0, 0, n),
               put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:stick", of("fertilizer_compound"))), wait(30),
               sees(0, 0, 0, r"\Wfuel\W+200\b"), holds(0, 1, 0, "minecraft:stick", "==1"),
               holds(0, 1, 0, of("fertilizer_compound"), "==0")),
        proves("gives only its can output below", [(n, 6)],
               *emptied(n, "can_biomass", "fertilizer_compound", {1: "fertilizer_compound", 2: "can_biomass"}, state=fed_up)),
    ])

    # Squeezer: an apple is 100 mb of juice in 50 ticks and 3000 RF
    n = "squeezer"
    apples = slots({0: ("minecraft:apple", 2)})
    powered(n, "Squeezer", 12, [*grid((17, 21), 3, 3), [97, 60], [147, 24], [147, 60]],
            [tank_gauge([122, 18]), gauge([75, 41], [176, 60], [43, 18], "right", "progress", 50)], "squeezersocket", [
        proves("presses apples to juice", [(n, 2), (n, 1)], put(0, 0, 0, n, Items=apples, energy=7500),
               *run(2, 70, energy=7500), sees(0, 0, 0, tank("juice", 200)), holds(0, 0, 0, "minecraft:apple", "==0")),
        proves("presses nothing without power", [(n, 3)], put(0, 0, 0, n, Items=apples), wait(100),
               holds(0, 0, 0, "minecraft:apple", "==2")),
        proves("cans its juice", [(n, 4), (n, 7)], put(0, 0, 0, n, Items=slots({10: "can_empty"}), fluids=tanks(("juice", 1000))),
               wait(30), holds(0, 0, 0, of("can_juice"), "==1")),
        proves("shows its slots", [(n, 4)], *screen(n, (0, "minecraft:apple"), (10, "can_empty"),
                                                    Items=slots({0: "minecraft:apple", 10: "can_empty"}))),
        keeps("its tank and items", put(0, 0, 0, n, Items=slots({9: "mulch"}), fluids=tanks(("juice", 500))),
              seen=[tank("juice", 500), "mulch"]) | {"covers": [proves("x", [(n, 5)])["covers"][0]], "for": [n]},
        proves("takes apples from above", [(n, 1)], *fed(n, "minecraft:apple", "minecraft:stick")),
        proves("gives only its outputs below", [(n, 6)],
               *emptied(n, "mulch", "minecraft:apple", {0: "minecraft:apple", 9: "mulch"})),
    ])

    # Still: 1000 mb of biomass is 300 mb of ethanol in 500 ticks and 30000 RF
    n = "still"
    mash = tanks(("biomass", 1000))
    powered(n, "Still", 3, [[150, 54], [150, 18], [10, 36]],
            [tank_gauge([35, 15]), tank_gauge([125, 15]), gauge([84, 17], [176, 74], [4, 17], "up", "progress", 500)], "still", [
        proves("distils biomass to ethanol", [(n, 2), (n, 7)], put(0, 0, 0, n, fluids=mash, energy=12000),
               *run(7, 100, energy=12000), sees(0, 0, 0, tank("ethanol", 300))),
        proves("distils nothing from too little", [(n, 3)], put(0, 0, 0, n, fluids=tanks(("biomass", 900)), energy=12000),
               *run(3, 100, energy=12000), sees(0, 0, 0, tank("biomass", 900))),
        proves("cans its ethanol", [(n, 1)], put(0, 0, 0, n, Items=slots({1: "can_empty"}),
                                                  fluids=tanks(("biomass", 0), ("ethanol", 1000))), wait(30),
               holds(0, 0, 0, of("can_ethanol"), "==1")),
        proves("shows its slots", [(n, 4)], *screen(n, (0, "can_ethanol"), (1, "can_empty"),
                                                    Items=slots({0: "can_ethanol", 1: "can_empty"}))),
        keeps("its tanks", put(0, 0, 0, n, fluids=tanks(("biomass", 500), ("ethanol", 700))),
              seen=[tank("biomass", 500), tank("ethanol", 700)]) | {"covers": [proves("x", [(n, 5)])["covers"][0]], "for": [n]},
        proves("takes empty cans from above", [(n, 6)], *fed(n, "can_empty", "minecraft:stick")),
        proves("gives only its output below", [(n, 6)], *emptied(n, "can_ethanol", "can_empty", {0: "can_ethanol", 1: "can_empty"})),
    ])

    # Moistener: in the dark, wheat ageing to mulch turns wheat seeds into mycelium in 5000 / 4 ticks
    n = "moistener"
    stash = [[39 + 18 * k, y] for y in (16, 34, 58) for k in range(3)]
    seeds = slots({6: ("minecraft:wheat", 10), 11: "minecraft:wheat_seeds"})
    powered(n, "Moistener", 12, [*stash, [105, 37], [143, 55], [143, 19]],
            [tank_gauge([16, 16]), gauge([124, 36], [176, 74], [16, 16], "right", "progress", 5000),
             gauge([93, 18], [176, 92], [29, 54], "up", "fuel", 900)], "moistener", [
        proves("makes mycelium in the dark", [(n, 2), (n, 3), (n, 7), (n, 1)], put(0, 1, 0, "minecraft:stone"),
               put(0, 0, 0, n, Items=seeds, fluids=water(5000)), wait(1600), holds(0, 0, 0, "minecraft:mycelium", "==1"),
               holds(0, 0, 0, "minecraft:wheat_seeds", "==0"), holds(0, 0, 0, of("mouldy_wheat"), ">=1")),
        proves("waits in the light", [(n, 2)], put(0, 1, 0, "minecraft:glowstone"),
               put(0, 0, 0, n, Items=seeds, fluids=water(5000)), wait(300), sees(0, 0, 0, tank("minecraft:water", 5000)),
               holds(0, 0, 0, "minecraft:wheat", "==10")),
        proves("empties a water bucket", [(n, 4)], put(0, 0, 0, n, Items=slots({10: "minecraft:water_bucket"})), wait(2100),
               sees(0, 0, 0, tank("minecraft:water", 1000)), holds(0, 0, 0, "minecraft:bucket", "==1")),
        keeps("its tank and wheat", put(0, 0, 0, n, Items=slots({11: "minecraft:wheat_seeds"}), fluids=water(3000)),
              seen=[tank("minecraft:water", 3000), "wheat_seeds"]) | {"covers": [proves("x", [(n, 5)])["covers"][0]], "for": [n]},
        proves("takes wheat from above", [(n, 1)], *fed(n, "minecraft:wheat", "minecraft:stick")),
        proves("gives only products below", [(n, 6)],
               *emptied(n, "minecraft:mycelium", "minecraft:wheat_seeds", {0: "minecraft:mycelium", 11: "minecraft:wheat_seeds"})),
    ], energy=None)

    # Plain blocks: a sprite a side (setFaces), the raintank's own top
    n = "raintank"
    side, top = art("raintank.0", "raintank.0"), art("raintank.1", "raintank.1")
    machine_block(n, "Rain tank", template="minecraft:stone")
    cube(n, {"all": "raintank.0", "up": "raintank.1"})
    blockstate(n, {"": (n, {})})
    gui = screen_facts(n, "Rain tank", "raintank", 2, [[116, 19], [116, 55]],
                       [tank_gauge([53, 17], 30000), gauge([80, 39], [176, 74], [24, 16], "right", "progress", 240)])
    rain, clear = {"command": "weather rain"}, {"command": "weather clear"}
    contract(n, [
        proves("is placed by its item", [(n, 0)], *placed(n)),
        proves("catches the rain", [(n, 2)], rain, put(0, 0, 0, n), wait(400), sees(0, 0, 0, tank("minecraft:water", r"[1-9]\d\d?")), clear),
        proves("stays empty when dry", [(n, 2)], clear, put(0, 0, 0, n), wait(100),
               {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0], "expect": r"^(?![\s\S]*Amount\W+[1-9])"},
               {"expect_block": [0, 0, 0, of(n)]}),
        proves("fills a bucket in 240 ticks", [(n, 1)], put(0, 0, 0, n, Items=slots({0: "minecraft:bucket"}), fluids=water(2000)),
               wait(100), holds(0, 0, 0, "minecraft:water_bucket", "==0"), wait(220),
               holds(0, 0, 0, "minecraft:water_bucket", "==1"), sees(0, 0, 0, tank("minecraft:water", 1000))),
        proves("shows its slots and water", [(n, 3), (n, 6)], *screen(n, (0, "minecraft:bucket"), (1, "minecraft:water_bucket"),
               Items=slots({0: "minecraft:bucket", 1: "minecraft:water_bucket"}))),
        *[test(f"a click with {word} fills it", 2, "a click with an empty can, capsule or refractory fills it from the tank",
               SURVIVAL, put(0, 0, 0, n, fluids=water(3000)), {"use": of(f"{kind}_empty"), "on": [0, 0, 0]}, wait(5),
               sees(0, 0, 0, tank("minecraft:water", 2000)), {"expect_item": [of(f"{kind}_water"), "==1"]},
               {"expect_item": [of(f"{kind}_empty"), "==0"]})
          for word, kind in (("a can", "can"), ("a capsule", "wax_capsule"), ("a refractory", "refractory"))],
        test("a click with a full can empties it", 2, "a click with a full can empties it into the tank and leaves the empty one",
             SURVIVAL, put(0, 0, 0, n, fluids=water(3000)), {"use": of("can_water"), "on": [0, 0, 0]}, wait(5),
             sees(0, 0, 0, tank("minecraft:water", 4000)), {"expect_item": [of("can_empty"), "==1"]}),
        test("a full tank leaves a can full", 2, "a click with a full can does nothing when not all of it fits",
             SURVIVAL, put(0, 0, 0, n, fluids=water(29500)), {"use": of("can_water"), "on": [0, 0, 0]}, wait(5), CLOSE,
             sees(0, 0, 0, tank("minecraft:water", 29500)), {"expect_item": [of("can_water"), "==1"]}),
        keeps("its water", put(0, 0, 0, n, fluids=water(3000)), seen=[tank("minecraft:water", 3000)])
        | {"covers": [proves("x", [(n, 4)])["covers"][0]], "for": [n]},
        proves("gives only the filled bucket below", [(n, 5)],
               *emptied(n, "minecraft:water_bucket", "minecraft:bucket", {0: "minecraft:bucket", 1: "minecraft:water_bucket"})),
    ], shape="full", facing="none", faces={"all": side, "top": top}, gui=gui, energy=None)

    n = "fabricator"
    faces = {key: art(f"fabricator.{i}", f"fabricator.{i}") for i, key in enumerate(("bottom", "top", "back", "front", "side"))}
    machine_block(n, "Thermionic Fabricator", FACINGS, {"facing": "north"}, template="minecraft:stone")
    cube(n, {"down": "fabricator.0", "up": "fabricator.1", "south": "fabricator.2", "north": "fabricator.3",
             "side": "fabricator.4"})
    blockstate(n, {f"facing={side}": (n, turn) for side, turn in TURN.items()})
    gui = screen_facts(n, "Thermionic Fabricator", "fabricator", 30,
                       [[26, 21], [139, 17], [139, 53], *grid((8, 84), 9, 2)],
                       [gauge([55, 17], [192, 0], [4, 52], "up", "progress", 5000),
                        gauge([26, 48], [176, 0], [16, 16], "up", "fluid", 8000)], height=211)
    copper, dust = "minecraft:copper_ingot", "minecraft:redstone"
    plan = saved({"grid": ["", copper, "", dust, copper, dust, copper, copper, copper], "heat": 2000})
    stock = slots({0: "minecraft:glass", 12: (copper, 5), 13: (dust, 2)})
    contract(n, [
        proves("is placed by its item", [(n, 0)], *placed(n)),
        proves("melts glass and makes tubes", [(n, 2), (n, 1)], put(0, 0, 0, n, Items=stock, state=plan, energy=4950),
               wait(60), holds(0, 0, 0, of("electron_tube_copper"), "==4"), holds(0, 0, 0, copper, "==0"),
               holds(0, 0, 0, "minecraft:glass", "==0")),
        proves("a cold one melts nothing", [(n, 2)], put(0, 0, 0, n, Items=stock), wait(60),
               holds(0, 0, 0, "minecraft:glass", "==1"), holds(0, 0, 0, of("electron_tube_copper"), "==0")),
        proves("shows its slots", [(n, 3)], *screen(n, (0, "minecraft:glass"), (12, copper),
                                                    Items=slots({0: "minecraft:glass", 12: copper}))),
        keeps("its glass and grid", put(0, 0, 0, n, fluids=tanks(("glass", 1000)), state=plan),
              seen=["copper_ingot", "fluid_glass"]) | {"covers": [proves("x", [(n, 4)])["covers"][0]], "for": [n]},
        proves("takes glass and metal from above", [(n, 5)], put(0, 0, 0, n),
               put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:glass", copper)), wait(30),
               holds(0, 0, 0, "minecraft:glass", "==1"), sees(0, 0, 0, r"(Slot\W+0b[^}]*glass|glass[^}]*Slot\W+0b)"),
               holds(0, 0, 0, copper, "==1"), holds(0, 1, 0, "minecraft:glass", "==0")),
        proves("gives only its result below", [(n, 5)],
               *emptied(n, "electron_tube_copper", copper, {2: "electron_tube_copper", 12: copper})),
        *takes_power(n),
    ], shape="full", facing="horizontal", faces=faces, gui=gui, energy={"role": "consumer"})

    rainmaker()


def rainmaker():
    """RenderMill at rest, for the orientation a tile has unless turned (west: the blades a quarter round)."""
    n = "rainmaker"
    parts = {"pedestal": "rainmaker_pedestal", "column": "rainmaker_column_0", "extension": "rainmaker_extension",
             "blade1": "rainmaker_blade1", "blade2": "rainmaker_blade2"}
    references = {key: art(sprite, sprite) for key, sprite in parts.items()}
    machine_block(n, "Rainmaker")
    model(n, parts, [unfolded((0, 0, 0), (16, 1, 16), (0, 0), "pedestal"), unfolded((6, 1, 6), (4, 15, 4), (0, 0), "column"),
                     unfolded((1, 8, 7), (14, 2, 2), (0, 0), "extension"),
                     turned(unfolded((4, 3, 5), (8, 12, 1), (0, 0), "blade1")),
                     turned(unfolded((4, 3, 10), (8, 12, 1), (0, 0), "blade2"))], parts["pedestal"])
    blockstate(n, {"": (n, {})})
    menu(n, 1)
    clear, rain = {"command": "weather clear"}, {"command": "weather rain"}
    wet = [sees(2, 0, 0, tank("minecraft:water", r"[1-9]\d*"))]
    charge = lambda item: [{"use": of(item), "on": [0, 0, 0]}]
    contract(n, [
        proves("is placed by its item", [(n, 0)], *placed(n)),
        proves("iodine makes it rain", [(n, 1), (n, 6)], clear, put(0, 0, 0, n), *charge("iodine_capsule"), wait(900),
               put(2, 0, 0, "raintank"), wait(200), *wet, clear),
        proves("a charged one brings rain", [(n, 2), (n, 5)], clear, put(0, 0, 0, n), put(0, 1, 0, "minecraft:hopper",
               Items=items(of("iodine_capsule"))), wait(900), holds(0, 1, 0, of("iodine_capsule"), "==0"),
               put(2, 0, 0, "raintank"), wait(200), *wet, clear),
        proves("a dissipation charge stops the rain", [(n, 2), (n, 3)], rain, put(0, 0, 0, n), wait(40),
               *charge("dissipation_charge"), wait(150), put(2, 0, 0, "raintank"), wait(100),
               {"ctl": ["command", "data get block {x} {y} {z}"], "at": [2, 0, 0], "expect": r"^(?![\s\S]*Amount\W+[1-9])"}, clear),
        proves("keeps its charge", [(n, 4)], clear, put(0, 0, 0, n), *charge("iodine_capsule"), wait(20),
               {"reload_chunk": True}, wait(900), put(2, 0, 0, "raintank"), wait(200), *wet, clear),
    ], shape="full", facing="none", faces={"all": references["pedestal"]}, gui=None, energy=None)


def engine(name, title, sheet, count, places, gauges, gui_sheet, pattern, scenarios):
    machine_block(name, title, ENGINE_STATES, {"facing": "up", "stage": "low"})
    base, extension, piston = (f"engine_{sheet}_{p}" for p in ("base", "extension", "piston"))
    reference = sheets(base, extension, piston)[0]
    stages = ENGINE_STATES["stage"]["values"]
    trunks = sheets(*(f"engine_trunk_{s}" for s in stages))
    boiler = unfolded((0, 0, 0), (16, 6, 16), (0, 0), "base")
    trunk = unfolded((4, 4, 4), (8, 12, 8), (0, 0), "trunk")
    for stage in stages:
        model(f"{name}_{stage}", {"base": base, "trunk": f"engine_trunk_{stage}"}, [boiler, trunk], base)
    model(f"{name}_item", {"base": base, "trunk": "engine_trunk_low", "piston": piston, "extension": extension},
          [boiler, trunk, unfolded((2, 6, 2), (12, 4, 12), (0, 0), "piston"),
           unfolded((3, 5, 3), (10, 2, 10), (0, 0), "extension")], base)
    held(name, f"block/{name}_item")
    blockstate(name, {f"facing={side},stage={stage}": (f"{name}_{stage}", turn)
                      for side, turn in STAND.items() for stage in stages})
    gui = screen_facts(name, title, gui_sheet, count, places, gauges) if gui_sheet else None
    if pattern:
        recipe(name, ["###", " X ", pattern[0]], pattern[1])
    # RotatingOnPlacement: a new engine turns to the receiver beside it.
    turns = proves("turns to a receiver when placed", [(name, 0)], put(0, 0, 0, "minecraft:stone"), put(1, 0, -1, "carpenter"),
                   use(of(name), 0, 0, 0), wait(5), {"expect_block": [0, 0, -1, f"{of(name)}.*facing\\W+east"]})
    contract(name, [turns, *scenarios, *gives_mj(name)], shape="full", facing="all", faces={"all": reference, "top": trunks[0]},
             gui=gui, energy={"role": "producer"})


def gives_mj(name):
    """The same store in front of machines that know RF or MJ only."""
    ready = [put(0, 0, 0, f"{name}[facing=east]", energy=5000), put(0, 1, 0, POWER), wait(60)]
    return [
        test("gives an MJ machine 1 MJ for 10 RF", 6, "pushes MJ into a machine that takes no RF", put(1, 0, 0, "buildrust:refinery"),
             *ready, sees(1, 0, 0, r"mj\W+[1-9]"), sees(0, 0, 0, r"energy\W+(?!5000)\d+\b")) | {"with": ["buildrust"]},
        test("feeds a wooden power pipe", 6, "drives the power pipes of MJ", put(1, 0, 0, "buildrust:pipe_power_wood"),
             put(2, 0, 0, "buildrust:pipe_power_stone"), put(3, 0, 0, "buildrust:refinery"), *ready, wait(100),
             sees(3, 0, 0, r"mj\W+[1-9]")) | {"with": ["buildrust"]},
        test("gives an RF store its RF", 6, "pushes RF into a store of another mod", put(1, 0, 0, "thermal_rustpansion:cell_basic"),
             *ready, sees(1, 0, 0, r"stored_rf\W+[1-9]")) | {"with": ["thermal_rustpansion"]},
    ]


def drives(name, **nbt):
    """A carpenter in front of the engine takes its energy, one behind does not."""
    return [put(1, 0, 0, "carpenter", energy=0), put(-1, 0, 0, "carpenter", energy=0),
            put(0, 0, 0, f"{name}[facing=east]", **nbt), put(0, 1, 0, POWER), wait(200),
            sees(1, 0, 0, r"energy\W+[1-9]\d"), sees(-1, 0, 0, r"energy\W+0\b")]


def covered(name, index, scenario):
    return scenario | {"covers": proves("x", [(name, index)])["covers"], "for": [name]}


def engines():
    glass, piston = "#c:glass_blocks", "minecraft:piston"
    cog = lambda metal: of(f"gear_{metal}")
    live = lambda **state: saved({"heat": 0, "burn": 0, "burn_total": 0, "fuel": "", "ash": 0, "tension": 0.0,
                                  "active": False, "stroke": 0.0, "cooldown": False, "shutdown": False, **state})
    powered = put(0, 1, 0, POWER)
    none = r"^(?![\s\S]*energy\W+[1-9])"
    idle = {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0], "expect": none}

    n = "engine_peat"
    peat = slots({0: "peat"})
    burning = live(burn=5000, burn_total=5000, fuel=of("peat"), ash=7400)
    engine(n, "Peat-fired Engine", "copper", 5, [[44, 46], [98, 35], [98, 53], [116, 35], [116, 53]],
           [gauge([45, 27], [176, 0], [14, 14], "up", "fuel", 5000)], "peatengine",
           ("YVY", {"#": "#c:ingots/copper", "X": glass, "Y": cog("copper"), "V": piston}), [
        proves("burns peat for 10 RF a tick", [(n, 1), (n, 2), (n, 6)], put(0, 0, 0, n, Items=peat), powered, wait(100),
               holds(0, 0, 0, of("peat"), "==0"), sees(0, 0, 0, r"energy\W+([5-9]\d\d|1[0-4]\d\d)\b"),
               sees(0, 0, 0, r"heat\W+[1-9]\d\d")),
        proves("makes nothing without redstone", [(n, 2)], put(0, 0, 0, n, Items=peat), wait(100),
               holds(0, 0, 0, of("peat"), "==1"), idle),
        proves("leaves ash", [(n, 2)], put(0, 0, 0, n, state=burning), wait(150), holds(0, 0, 0, of("ash"), "==1")),
        proves("shows its slots", [(n, 3)], *screen(n, (0, "peat"), (1, "ash"), Items=slots({0: "peat", 1: "ash"}))),
        covered(n, 4, keeps("its peat and energy", put(0, 0, 0, n, Items=peat, energy=1000), seen=[r"energy\W+1000", "peat"])),
        proves("powers the machine it faces", [(n, 5)], *drives(n, Items=peat)),
    ])

    n = "engine_biogas"
    feed = dict(fluids=tanks(("biomass", 1000)), state=live(heat=5000))
    engine(n, "Biogas Engine", "bronze", 1, [[143, 40]], [gauge([53, 47], [176, 60], [4, 16], "up", "progress", 2000)],
           "bioengine", ("YVY", {"#": "#c:ingots/bronze", "X": glass, "Y": cog("bronze"), "V": piston}), [
        proves("burns biomass for 50 RF a tick", [(n, 2), (n, 6)], put(0, 0, 0, n, **feed), powered, wait(100),
               sees(0, 0, 0, r"energy\W+[3-6]\d\d\d\b")),
        proves("a cold one burns nothing", [(n, 2)], put(0, 0, 0, n, fluids=feed["fluids"]), powered, wait(100),
               sees(0, 0, 0, tank("biomass", 1000)), idle),
        proves("drains a container", [(n, 1)], put(0, 0, 0, n, Items=slots({0: "can_biomass"})), wait(30),
               sees(0, 0, 0, tank("biomass", 1000))),
        proves("lava warms it", [(n, 3)], put(0, 0, 0, n, fluids=tanks(("biomass", 1000), ("minecraft:lava", 1000)),
                                               state=live(shutdown=True)), powered, wait(100), sees(0, 0, 0, r"heat\W+[1-9]\d\d")),
        covered(n, 4, keeps("its tank and heat", put(0, 0, 0, n, fluids=tanks(("biomass", 4000))), seen=[tank("biomass", 4000)])),
        proves("powers the machine it faces", [(n, 5)], *drives(n, **feed)),
    ])

    n = "engine_clockwork"
    wound = live(tension=8.0)
    engine(n, "Clockwork Engine", "clock", 0, [], [], None, None, [
        proves("a wound one gives 2 RF a tick for each whole turn", [(n, 2), (n, 6)], put(0, 0, 0, n, state=wound), wait(100),
               sees(0, 0, 0, r"energy\W+1[2-6]\d\d\b")),
        proves("an unwound one gives nothing", [(n, 2)], put(0, 0, 0, n), wait(100), idle),
        proves("a right-click winds it", [(n, 1), (n, 3)], put(0, 0, 0, n), {"interact": [0, 0, 0]}, wait(5),
               sees(0, 0, 0, r"tension\W+0\.[34]")),
        covered(n, 4, keeps("its tension", put(0, 0, 0, n, state=wound), seen=[r"tension\W+[67]\."])),
        proves("powers the machine it faces", [(n, 5)], *drives(n, state=wound)),
    ])
    recipe(n, ["###", " X ", "ZVY"], {"#": "#minecraft:planks", "X": glass, "Y": "minecraft:clock", "Z": cog("copper"),
                                     "V": piston})

    ic2 = lambda scenario: scenario | {"with": ["inrustrialcraft_2"]}
    n = "engine_electric"
    battery = '[{Slot:0b,id:"inrustrialcraft_2:re_battery",count:1,components:{"minecraft:custom_data":{charge:10000}}}]'
    engine(n, "Electrical Engine", "tin", 1, [[84, 53]], [gauge([74, 25], [176, 0], [4, 46], "up", "energy", 10)],
           "electricalengine", None, [
        ic2(proves("turns a battery's EU into 4 RF each", [(n, 1), (n, 2), (n, 6)], put(0, 0, 0, n, Items=battery), powered,
                   wait(100), sees(0, 0, 0, r"energy\W+[12]\d\d\d\b"))),
        proves("does nothing without EU", [(n, 2)], put(0, 0, 0, n), powered, wait(100), idle),
        proves("a right-click opens its battery slot", [(n, 3)], *screen(n, (0, "minecraft:stick"), Items=slots({0: "minecraft:stick"}))),
        covered(n, 4, keeps("its energy", put(0, 0, 0, n, energy=1000), seen=[r"energy\W+1000"])),
        ic2(proves("powers the machine it faces", [(n, 5)], *drives(n, Items=battery))),
    ])

    generator()


def generator():
    n = "engine_generator"
    machine_block(n, "Bio Generator", FACINGS, {"facing": "north"})
    reference = renderer_machine(n, "generator")
    gui = screen_facts(n, "Bio Generator", "generator", 1, [[22, 38]],
                       [gauge([108, 38], [176, 91], [49, 18], "right", "energy", 30000)])
    ic2 = lambda scenario: scenario | {"with": ["inrustrialcraft_2"]}
    fuel = tanks(("biomass", 1000))
    contract(n, [
        proves("is placed by its item", [(n, 0)], *placed(n)),
        proves("drains a container", [(n, 1)], put(0, 0, 0, n, Items=slots({0: "can_ethanol"})), wait(30),
               holds(0, 0, 0, of("can_ethanol"), "==0")),
        ic2(proves("burns a mb of biomass a tick", [(n, 2), (n, 6)], put(0, 0, 0, n, fluids=fuel), wait(100),
                   sees(0, 0, 0, tank("biomass", r"(8\d\d|9[0-4]\d)")))),
        proves("shows its slot", [(n, 3)], *screen(n, (0, "minecraft:stick"), Items=slots({0: "minecraft:stick"}))),
        covered(n, 4, keeps("its items", put(0, 0, 0, n, Items=slots({0: "minecraft:stick"})), seen=["stick"])),
        proves("takes a container from above", [(n, 5)], put(0, 0, 0, n),
               put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:stick", of("can_ethanol"))), wait(60),
               sees(0, 0, 0, tank("ethanol", r"[1-9]\d\d+")), holds(0, 1, 0, "minecraft:stick", "==1")),
    ], shape="full", facing="horizontal", faces={"all": reference}, gui=gui, energy={"role": "producer"})


def main():
    machines()
    engines()


if __name__ == "__main__":
    main()
