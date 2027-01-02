"""Liquid conduits and florbs: the flow rate by viscosity, the link rule between liquids, and the Transposer's florb filling.
The creative tab is read as the harness does it: the next-page button opens the mod's tab, and `ui` lists its slots."""

from gen_steps import holds, items, put, saved, shows, side, test, wait, water
from scenarios.links import CONDUIT_L, CREATIVE, MOD, TANK, WRENCH, attr
from scenarios.ticks import frozen

FLORB = f"{MOD}:florb"
MAGMATIC = f"{MOD}:florb_magmatic"
GLOWSTONE = f"{MOD}:glowstone"
LAVA = "minecraft:lava"
WATER = "minecraft:water"


def filled(fluid):
    """A conduit's saved state with 500 mB of `fluid` and no side linked yet."""
    joint = {"kind": "Liquid", "sides": ["Closed"] * 6, "mode": "Output"}
    return saved({"joint": joint, "rf": 0, "liquid": {"fluid_id": fluid, "amount_mb": 500}})


def line(z, fluid):
    return [put(x, 0, z, CONDUIT_L, conduit=filled(fluid)) for x in range(4)]


def amount(z, name):
    return {"data": [4, 0, z, "fluids[0].Amount"], "save": name}


def transposer(x, florb, fluid):
    return [put(x, 0, 0, "transposer", Items=items(florb), fluids=water(4000, fluid)), put(x, 0, 1, CREATIVE)]


def tank_left(x, mb):
    return {"expect_data": [x, 0, 0, rf"Amount\W+{mb}\D"]}


def carries(x, fluid):
    return {"expect_data": [x, 0, 0, rf"{MOD}:fluid\W+{fluid}"]}


SCENARIOS = {
    "conduit_liquid": [
        # Two equal lines of four conduits, 2000 mB each, the tank added while frozen. TE's throughput is the viscosity,
        # capped at 200 mB a tick: water (1000) runs at the cap, glowstone (100) below it. Both deliver all 2000.
        test("conduit_liquid moves water faster than the thinner glowstone and loses neither", 4,
             attr("conduit_liquid", "moves fluid along"),
             line(0, WATER), line(2, GLOWSTONE), wait(10),
             frozen([put(4, 0, 0, TANK), put(4, 0, 2, TANK)], 8,
                    amount(0, "water"), amount(2, "glow"), {"expect_value": "$water > $glow"}),
             wait(80), {"expect_data": [4, 0, 0, r"Amount\W+2000\D"]}, {"expect_data": [4, 0, 2, r"Amount\W+2000\D"]}),
        test("conduit_liquid links to the same liquid and refuses a different one", 4,
             attr("conduit_liquid", "a wrench on a side links"),
             put(0, 0, 0, CONDUIT_L, conduit=filled(WATER)), put(1, 0, 0, CONDUIT_L, conduit=filled(LAVA)),
             put(3, 0, 0, CONDUIT_L, conduit=filled(WATER)), put(4, 0, 0, CONDUIT_L, conduit=filled(WATER)),
             wait(5), {"use": WRENCH, "on": [0, 0, 0]}, {"use": WRENCH, "on": [3, 0, 0]}, wait(10),
             shows(0, 0, 0, "conduit_liquid", side("east", False)), shows(1, 0, 0, "conduit_liquid", side("west", False)),
             shows(3, 0, 0, "conduit_liquid", side("east", True)),
             {"expect_data": [0, 0, 0, WATER]}, {"expect_data": [1, 0, 0, LAVA]}),
    ],
    "florb_magmatic": [
        test("transposer fills a florb_magmatic with lava and a florb with water, never the other way", 2,
             attr("florb_magmatic", "holds fluids at 1000 K"),
             transposer(0, MAGMATIC, LAVA), transposer(2, FLORB, LAVA), transposer(4, FLORB, WATER),
             transposer(6, MAGMATIC, WATER), wait(200),
             tank_left(0, 3000), carries(0, LAVA), tank_left(4, 3000), carries(4, WATER),
             tank_left(2, 4000), holds(2, 0, 0, FLORB, "==1"), tank_left(6, 4000), holds(6, 0, 0, MAGMATIC, "==1")),
    ],
}


# Every fluid of the game and of this mod (src/carried.rs FLUIDS), in the florb of its heat; pyrotheum is at 4000 K.
FLUIDS = [WATER, LAVA, *[f"{MOD}:{name}" for name in ("redstone", "glowstone", "ender", "pyrotheum", "cryotheum", "aerotheum",
                                                      "petrotheum", "mana", "steam", "coal")]]


def listed(fluid):
    """A slot of the open screen with this fluid's florb: the florb's id and, before the next item, its fluid."""
    florb = MAGMATIC if fluid in (LAVA, f"{MOD}:pyrotheum") else FLORB
    stack = rf'(?:"item": "{florb}"(?:(?!"item").)*{fluid}\W|{fluid}\W(?:(?!"item").)*"item": "{florb}")'
    return {"ctl": ["ui"], "expect": f"(?s){stack}"}


SCENARIOS["florb"] = [test("florb: the creative tab lists one for each fluid", 2, attr("florb", "creative list has one"),
                           {"command": "gamemode creative"}, {"key": "e"}, wait(5),
                           {"click_at": [185, -40], "size": [195, 136]}, wait(3),
                           {"click_at": [13, -14], "size": [195, 136]}, wait(3), {"ctl": ["scroll-at", "200", "120", "-60"]}, wait(3),
                           [listed(fluid) for fluid in FLUIDS], {"ctl": ["close"]})]
