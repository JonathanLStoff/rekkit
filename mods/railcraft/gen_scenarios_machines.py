"""In-game scenarios for machines the other tables lack. Loaded by gen_scenarios.py as MORE."""

from gen_scenarios import *

# Liquid firebox (src/boiler.rs, hooks boilers.rs): the firebox at (2,1,2) burns creosote from its input slot 0 and heats
# the water tank above it at (2,2,2), which fills by a bucket click.
LIQUID_BOILER = [put(2, 1, 2, "railcraft:boiler_firebox_liquid"), put(2, 2, 2, "railcraft:boiler_tank_pressure_low")]

# Industrial engine (src/engine.rs, Kind::High): beside the low-pressure tank as the low engine is in gen_scenarios.py.
HIGH_ENGINE = [put(3, 2, 2, "railcraft:engine_steam_high"), put(3, 3, 2, POWER)]

# A tank's fluid is written as Fluid:"minecraft:water",Amount:1000 (machine::set_tanks), in whatever order the keys come.
# Each fact is its own check, so neither one depends on the other's position in the text.
ENERGY = "energy[^0-9_a-z]+"  # the field `energy` of a machine's saved state, not energy_load or energy_unload

# Turbine (src/structure.rs TURBINE_LONG, the layers low to high): its master is the cell at (1, 1, 1) of the pattern,
# (3,1,2) when the pattern's corner is at (2,0,1). Its rotor is the item in slot 0 of the master.
TURBINE_LAYERS = [
    ["OOOO", "OOOO", "OOOO"],
    ["OOOO", "OBBB", "OBBB"],
    ["OOOO", "OBWB", "OBWB"],
]


def built(layers, members, ox=1, oz=1):
    """The cells of a multiblock, as `build` places them: rows along x, columns along z, layers low to high (structure.rs)."""
    cells = [[ox + x, y, oz + z, full(members[mark])]
             for y, layer in enumerate(layers) for x, row in enumerate(layer) for z, mark in enumerate(row) if mark in members]
    return {"build": cells}


TURBINE = built(TURBINE_LAYERS, {"B": "turbine", "W": "turbine"}, ox=2, oz=1)
GROUND = fill(0, 0, 0, 7, 0, 5, STONE)
FUEL_COAL = command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 64")
# Boiler at (2,1,2) and (2,2,2) beside the turbine: its steam tank touches the turbine's cell (3,2,2).
STEAM_TURBINE = [GROUND, BOILER, TURBINE, insert(2, 1, 2, "minecraft:water_bucket", 1), FUEL_COAL,
                 insert(3, 1, 2, "railcraft:turbine_rotor", 1)]
# An energy loader at (5,2,2) takes the EU the turbine pushes out, from its east side, into its buffer.
ENERGY_LOADER_UP = [put(5, 2, 2, "railcraft:loader_energy[facing=up]")]
# An energy loader facing down charges the batbox cart on the rail under it; the unloader facing west draws from that cart.
ENERGY_CHAIN = [put(5, 1, 2, RAIL), put(5, 2, 2, "railcraft:loader_energy[facing=down]"),
                put(6, 1, 2, "railcraft:unloader_energy[facing=west]"), {"tp": [5, 1, 0]},
                {"use": BATBOX_CART, "on": [5, 1, 2]}]


def click_cart(x, y, z, stand=1):
    """Right-clicks the cart at (x, y, z) from the floor two blocks east of it, looking at it (the click needs a free line)."""
    return [{"tp": [x + 1.5, stand, z + 0.5]}, {"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": [x, y, z]}, wait(20),
            {"ctl": ["mouse", "right", "click"]}, wait(2)]


# A tank cart on a rail above the unloader, filled by a water bucket click on it.
UNLOADER_LIQUID = [fill(0, 0, 0, 5, 0, 5, STONE), put(2, 2, 2, "railcraft:unloader_liquid"), put(2, 3, 2, RAIL),
                   {"give": TANK_CART, "count": 1}, {"use": TANK_CART, "on": [2, 3, 2]}, wait(5),
                   {"give": "minecraft:water_bucket", "count": 1}, {"hold": "minecraft:water_bucket"},
                   click_cart(2, 3, 2), wait(20)]

IRON_TANK = structure("iron_tank")  # the gauge at (2,0,2) is the master; the valve is at (2,3,2)
# The same tank with a gauge in the side wall at (2,1,1), which is open to a player at z 0.5; it is linked to the master.
IRON_TANK_SIDE_GAUGE = {"build": [c if c[:3] != [2, 1, 1] else [2, 1, 1, full("tank_iron_gauge")] for c in IRON_TANK["build"]]}

MORE = {
    "boiler_firebox_liquid": [
        test(3, "creosote in the liquid firebox burns and its water turns to steam", LIQUID_BOILER, put(2, 0, 2, STONE),
             {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 2, 2]}, wait(10),
             insert(2, 1, 2, "railcraft:creosote_bucket", 1), wait(20), is_block(2, 1, 2, "lit[^a-z]+true"), sprint(2400),
             {"expect_data": [2, 1, 2, "steam[^a-z0-9]+[1-9]"]}),
    ],
    "engine_steam_high": [
        test(3, "the high engine takes steam from the boiler beside it and redstone heats it out of its blue stage", BOILER,
             HIGH_ENGINE, insert(2, 1, 2, "minecraft:water_bucket", 1),
             command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 64"), sprint(12000),
             {"expect_data": [2, 1, 2, "steam"]}, {"expect_data": [3, 2, 2, "steam"]},
             is_block(3, 2, 2, "stage[^a-z]+(green|yellow|orange|red)")),
        test(3, "without redstone the high engine takes no steam from the boiler beside it", BOILER, HIGH_ENGINE[0],
             insert(2, 1, 2, "minecraft:water_bucket", 1),
             command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 64"), sprint(12000),
             {"expect_data": [2, 1, 2, "steam[^a-z0-9]+[1-9]"]}, {"expect_data": [3, 2, 2, r"steam[^a-z0-9]+0\.0"]}),
        test(5, "the high engine stays heated through a chunk reload", BOILER, HIGH_ENGINE, insert(2, 1, 2, "minecraft:water_bucket", 1),
             command(2, 1, 2, "item replace block {x} {y} {z} container.3 with minecraft:coal 64"), sprint(12000), {"reload_chunk": True},
             wait(5), is_block(3, 2, 2, "stage[^a-z]+(green|yellow|orange|red)")),
    ],
    "loader_liquid": [
        # The tank cart stands on the rail under the loader; a bucket click on it, from the floor, drains it into an empty bucket.
        test(3, "takes water from its tank into the tank cart on the rail below", fill(0, 0, 0, 5, 0, 5, STONE), put(2, 1, 2, RAIL),
             put(2, 2, 2, "railcraft:loader_liquid"), insert(2, 2, 2, "minecraft:water_bucket", 1), wait(20),
             {"give": TANK_CART, "count": 1}, {"use": TANK_CART, "on": [2, 1, 2]}, sprint(200),
             {"give": "minecraft:bucket", "count": 1}, {"hold": "minecraft:bucket"}, click_cart(2, 1, 2), wait(5),
             {"expect_item": ["minecraft:water_bucket", "==1"]}),
        test(5, "keeps the water in its tank through a chunk reload", put(2, 0, 2, STONE), put(2, 2, 2, "railcraft:loader_liquid"),
             insert(2, 2, 2, "minecraft:water_bucket", 1), wait(20), {"reload_chunk": True}, wait(5),
             {"expect_data": [2, 2, 2, "minecraft:water"]}, {"expect_data": [2, 2, 2, "Amount: ?1000"]}),
    ],
    "dispenser_train": [
        # The pattern's first phantom slot is set on the screen (a minecart carried into it, as the loader filters are),
        # then one minecart in the buffer and a redstone pulse send it out.
        test(3, "one redstone pulse sends the pattern's minecart out of the train dispenser", put(2, 0, 2, STONE),
             put(2, 2, 2, "railcraft:dispenser_train"), {"hold": "minecraft:minecart", "count": 1},
             {"interact": [2, 2, 2], "keep": True}, {"click_slot": 0}, {"click_at": [16, 39], "size": [176, 198]},
             {"ctl": ["close"]}, wait(3), insert(2, 2, 2, "minecraft:minecart", 1), put(2, 3, 2, POWER), wait(40),
             {"expect_container": [2, 2, 2, "minecraft:minecart", "==0"]},
             {"expect_entity": ["minecraft:minecart", "==1"], "radius": 6}),
    ],
    "loader_energy": [
        # The turbine (EU source) beside the loader pushes its EU into the loader's buffer; the loader faces up, so no cart takes it.
        test(3, "takes the EU the turbine beside it pushes into its buffer", STEAM_TURBINE, ENERGY_LOADER_UP, sprint(12000),
             {"expect_data": [5, 2, 2, ENERGY + "[1-9]"]}, area=[8, 8]),
        test(5, "keeps its buffered EU through a chunk reload", STEAM_TURBINE, ENERGY_LOADER_UP, sprint(12000),
             {"reload_chunk": True}, wait(5), {"expect_data": [5, 2, 2, ENERGY + "[1-9]"]}, area=[8, 8]),
    ],
    "unloader_energy": [
        # The loader charges the batbox cart on the rail under it; the unloader beside the cart draws its EU into its buffer.
        test(3, "draws EU out of the batbox cart on the rail beside it into its buffer", STEAM_TURBINE, ENERGY_CHAIN, sprint(12000),
             {"expect_data": [6, 1, 2, ENERGY + "[1-9]"]}, area=[8, 8]),
        test(5, "keeps its buffered EU through a chunk reload", STEAM_TURBINE, ENERGY_CHAIN, sprint(12000),
             {"reload_chunk": True}, wait(5), {"expect_data": [6, 1, 2, ENERGY + "[1-9]"]}, area=[8, 8]),
    ],
    "unloader_item_advanced": [
        # Facing up, the advanced unloader takes from the chest cart above it and pushes into the chest beside it.
        test(3, "moves an item from the cart above into the chest beside it and gives redstone", put(2, 0, 2, STONE),
             put(2, 2, 2, "railcraft:unloader_item_advanced[facing=up]"), put(3, 2, 2, "minecraft:chest"),
             command(2, 3, 2, f'summon minecraft:chest_minecart {{x}}.5 {{y}}.1 {{z}}.5 {{Items:[{{Slot:0b,id:"minecraft:stone",Count:1b}}]}}'),
             wait(40), {"expect_container": [3, 2, 2, "minecraft:stone", ">=1"]}, is_block(2, 2, 2, "powered[^a-z]+true")),
        test(5, "keeps the item it unloaded in the chest through a chunk reload", put(2, 0, 2, STONE),
             put(2, 2, 2, "railcraft:unloader_item_advanced[facing=up]"), put(3, 2, 2, "minecraft:chest"),
             command(2, 3, 2, f'summon minecraft:chest_minecart {{x}}.5 {{y}}.1 {{z}}.5 {{Items:[{{Slot:0b,id:"minecraft:stone",Count:1b}}]}}'),
             wait(40), {"reload_chunk": True}, wait(5),
             {"expect_container": [3, 2, 2, "minecraft:stone", "==1"]}),
    ],
    "unloader_liquid": [
        # Its tank cart above is filled by a bucket click; the unloader then draws the water into its own tank.
        test(3, "draws the water out of the tank cart above it into its own tank", UNLOADER_LIQUID,
             {"expect_item": ["minecraft:bucket", "==1"]}, {"expect_data": [2, 2, 2, "minecraft:water"]},
             {"expect_data": [2, 2, 2, "Amount: ?[1-9]"]}, area=[8, 8]),
        test(5, "keeps the water in its tank through a chunk reload", UNLOADER_LIQUID, wait(40), {"reload_chunk": True}, wait(5),
             {"expect_data": [2, 2, 2, "minecraft:water"]}, area=[8, 8]),
    ],
    "tank_iron_gauge": [
        # The master is the gauge at the centre of the bottom, which no player can see into; a gauge in the side wall
        # at (2,1,1) is clicked instead and fills the master at (2,0,2), which the data is read from.
        test(3, "a lava bucket click on the gauge fills the tank and gives back the empty bucket", IRON_TANK_SIDE_GAUGE,
             {"tp": [2, 1, 0]},
             {"use": "minecraft:lava_bucket", "on": [2, 1, 1]}, wait(5),
             {"expect_item": ["minecraft:bucket", "==1"]}, {"expect_data": [2, 0, 2, "lava"]}, area=[8, 8]),
        test(5, "keeps its lava through a chunk reload", IRON_TANK_SIDE_GAUGE,
             {"tp": [2, 1, 0]},
             {"use": "minecraft:lava_bucket", "on": [2, 1, 1]}, wait(5),
             {"reload_chunk": True}, wait(5), {"expect_data": [2, 0, 2, "lava"]}, {"expect_data": [2, 0, 2, "Amount: ?1000"]}, area=[8, 8]),
    ],
    "tank_iron_valve": [
        # The valve in the top centre passes a water bucket click on to the tank. Its wall hides it from the floor, so
        # the player stands on the tank's top, above the valve, and looks down.
        test(3, "a water bucket click on the valve fills the tank and gives back the empty bucket", IRON_TANK,
             {"tp": [2, 4, 2]},
             {"use": "minecraft:water_bucket", "on": [2, 3, 2]}, wait(5),
             {"expect_item": ["minecraft:bucket", "==1"]}, {"expect_data": [2, 0, 2, "water"]}, area=[8, 8]),
        test(5, "keeps its water through a chunk reload", IRON_TANK,
             {"tp": [2, 4, 2]},
             {"use": "minecraft:water_bucket", "on": [2, 3, 2]}, wait(5),
             {"reload_chunk": True}, wait(5), {"expect_data": [2, 0, 2, "water"]}, {"expect_data": [2, 0, 2, "Amount: ?1000"]}, area=[8, 8]),
    ],
    "tank_iron_wall": [
        test(5, "keeps its lava through a chunk reload", IRON_TANK,
             {"give": "minecraft:lava_bucket", "count": 1}, {"use": "minecraft:lava_bucket", "on": [1, 1, 1]}, wait(5),
             {"reload_chunk": True}, wait(5), {"expect_data": [2, 0, 2, "lava"]}, {"expect_data": [2, 0, 2, "Amount: ?1000"]}, area=[8, 8]),
    ],
    "tank_water": [
        test(5, "keeps its water through a chunk reload", structure("tank_water"),
             {"give": "minecraft:water_bucket", "count": 1}, {"use": "minecraft:water_bucket", "on": [2, 1, 2]}, wait(5),
             {"reload_chunk": True}, wait(5), {"expect_data": [2, 1, 2, "water"]}, {"expect_data": [2, 1, 2, "Amount: ?1[0-9]{3}"]}, area=[8, 8]),
    ],
    "turbine": [
        # Steam from the boiler beside it and a rotor in slot 0: one stroke, which leaves the turbine's energy at 64 with no EU taker.
        test(3, "steam from the boiler beside it and a rotor in its slot make the turbine store energy", STEAM_TURBINE, sprint(12000),
             {"expect_data": [3, 1, 2, ENERGY + "64"]}, area=[8, 8]),
        test(5, "keeps its stored energy through a chunk reload", STEAM_TURBINE, sprint(12000), {"reload_chunk": True}, wait(5),
             {"expect_data": [3, 1, 2, ENERGY + "64"]}, area=[8, 8]),
    ],
    "turbine_rotor": [
        test(2, "a rotor put in the turbine stays in its slot", GROUND, TURBINE, insert(3, 1, 2, "railcraft:turbine_rotor", 1), wait(5),
             {"expect_container": [3, 1, 2, "railcraft:turbine_rotor", "==1"]}, area=[8, 8]),
    ],
    "steam_oven": [
        test(5, "keeps its iron through a chunk reload", structure("steam_oven"), insert(2, 1, 2, "minecraft:iron_ingot", 1), wait(5),
             {"reload_chunk": True}, wait(5), {"expect_container": [2, 1, 2, "minecraft:iron_ingot", "==1"]}, area=[8, 8]),
    ],
}
