"""Behaviour of the fluids in the world (light, motion, fire, petrotheum, mana), of the tanks as items and lights, and of
the energy cells: the creative cell, the pulverizer's salvage and the resonant upgrades."""

from gen_steps import became, holds, items, put, saved, test, wait
from scenarios.crafting import craft
from scenarios.storage import MAX_U64, MOD, STONE, WATER_BUCKET, attr, rf_between, rf_exact, water
from scenarios.ticks import frozen

TE = f"{MOD}:"
LAVA = "minecraft:lava"
PLANKS = "minecraft:oak_planks"
GLASS = "minecraft:glass"
SURVIVAL = {"command": "gamemode survival"}

SCENARIOS = {}


def add(item, name, level, start, *steps, area=None):
    SCENARIOS.setdefault(item, []).append(test(f"{item} {name}", level, attr(item, start), *steps, area=area))


def at(x, y, z, *words, **check):
    return {"ctl": list(words), "at": [x, y, z], **check}


def glows(level):
    """The block light at the origin is exactly `level` (sky light is counted apart, so the hour does not matter)."""
    return at(0, 0, 0, "light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}", expect=rf"block\W+{level:x}\b")


def walled(x0, x1, z, fluid, height):
    """Source blocks of `fluid` from x0 to x1 at row z, `height` high, in a glass trough that keeps them there."""
    walls = [(x, z + dz) for x in range(x0, x1 + 1) for dz in (-1, 1)] + [(x0 - 1, z), (x1 + 1, z)]
    return [[put(x, y, wz, GLASS) for y in range(height) for x, wz in walls],
            [put(x, y, z, TE + fluid) for y in range(height) for x in range(x0, x1 + 1)]]


for fluid, level in (("ender", 3), ("glowstone", 15), ("mana", 15), ("pyrotheum", 15), ("redstone", 7)):
    add(fluid, f"gives block light {level}", 3, f"emits light {level}",
        walled(0, 0, 0, fluid, 1), wait(10), glows(level))


def thrown(tag, z):
    """A pig in the trough at row z, thrown forward and down, already 100 blocks into a fall. A mob: the engine reads and
    writes the fall distance of players and mobs only, not of an armor stand."""
    nbt = f'{{Tags:["{tag}"],Motion:[1.0d,-1.0d,0.0d],fall_distance:100.0d}}'
    return {"summon": "minecraft:pig", "at": [0, 3, z], "nbt": nbt}


def read(tag, path, name):
    return {"data": {"entity": f"@e[type=minecraft:pig,tag={tag},limit=1]", "path": path}, "save": name}


def motion(fluid, *checks):
    """One tick of a thrown pig in `fluid` ("a...") and one in redstone fluid, which moves nothing ("c...")."""
    here, control = f"te_{fluid}", f"te_{fluid}_control"
    return [walled(0, 2, 0, fluid, 5), walled(0, 2, 3, "redstone", 5),
            frozen([thrown(here, 0), thrown(control, 3)], 1,
                   read(here, "Motion[0]", "ax"), read(here, "Motion[1]", "ay"), read(here, "fall_distance", "af"),
                   read(control, "Motion[0]", "cx"), read(control, "Motion[1]", "cy"), read(control, "fall_distance", "cf")),
            [{"expect_value": check} for check in checks],
            {"command": f"kill @e[tag={here}]"}, {"command": f"kill @e[tag={control}]"}]


add("aerotheum", "caps sideways speed and halves a fall", 3, "caps sideways speed",
    motion("aerotheum", "$cx > 0.5", "$ax <= 0.11", "$cy < -0.8", "$ay > $cy * 0.75"))
add("glowstone", "halves a fall and caps the fall distance at 20", 3, "halves the fall speed",
    motion("glowstone", "$cy < -0.8", "$ay > $cy * 0.75", "$cf >= 99", "$af <= 22", "$af >= 19"))

for fluid in ("coal", "pyrotheum"):
    add(fluid, "sets a plank beside it alight", 3, "a fire source",
        put(1, 0, 0, PLANKS), put(-1, 0, 0, STONE), put(0, 0, 0, TE + fluid), wait(10),
        {"ctl": ["command", f"execute if block {{x}} {{y}} {{z}} {PLANKS}"], "at": [1, 0, 0], "expect": "Test failed"},
        became(-1, 0, 0, STONE))

add("petrotheum", "turns the stone beside it into gravel", 3, "converts stone-like",
    # glass below, or the floor turns to gravel as well and falls away with the stone
    [put(x, -1, 0, GLASS) for x in (-1, 0, 1)],
    put(1, 0, 0, STONE), put(-1, 0, 0, GLASS), put(0, 0, 0, TE + "petrotheum"), wait(10),
    became(1, 0, 0, "minecraft:gravel"), became(-1, 0, 0, GLASS))

# 12 stands in mana for 400 ticks or more: each stays with a chance of at most 0.37, all of them with about 6 in a million.
STANDS = 12
add("mana", "teleports living entities standing in it", 3, "every 4 ticks",
    walled(0, 0, 0, "mana", 1),
    [{"summon": "minecraft:armor_stand", "at": [0, 0, 0], "nbt": '{Tags:["te_mana"]}'}] * STANDS, wait(400),
    at(0, 0, 0, "command", "execute if entity @e[tag=te_mana,x={x},y={y},z={z},dx=0,dy=0,dz=0]",
       save={"name": "left", "regex": r"(?i)count: (\d+)"}),
    {"expect_value": f"$left < {STANDS}"}, {"command": "kill @e[tag=te_mana]"})


def lit_tank(name, capacity):
    """Lava (light 15): none when empty, 7 at a quarter, 11 at a half, 15 when full."""
    fill = lambda mb: at(0, 0, 0, "command", f"data merge block {{x}} {{y}} {{z}} {{fluids:{water(mb, LAVA)}}}")
    return [put(0, 0, 0, TE + name), wait(5), glows(0), fill(capacity // 4), wait(5), glows(7),
            fill(capacity // 2), wait(5), glows(11), fill(capacity), wait(5), glows(15)]


for tier, cap in (("basic", 8_000), ("hardened", 32_000), ("reinforced", 128_000), ("resonant", 512_000)):
    name = f"tank_{tier}"
    add(name, "lights up with its fill level", 3, "its light rises", lit_tank(name, cap))
    add(name, "keeps its fluid in its item, with a tooltip line", 2, "carries its fluid",
        put(0, 0, 0, TE + name, fluids=water(4000)), wait(2), {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(20),
        {"ctl": ["command", "data get entity @s Inventory"], "expect": rf"water: 4000 / {cap} mB"})


def uncraftable(name):
    """With every recipe given, the player's recipe book holds the basic tank's and none for `name`. (Naming an unknown
    recipe is a command the game cannot read, which the harness fails.)"""
    def book(recipe, verdict):
        line = f'execute if data entity @s recipeBook{{recipes:["{TE}{recipe}"]}}'
        return {"ctl": ["command", line], "expect": verdict}

    return [{"command": "recipe give @s *"}, book("tank_basic", "Test passed"), book(name, "Test failed")]


def mine(x, ticks):
    """Looks at the block at (x, 0, 0) and holds the attack button on it. (A `break` step errors on a block that stays.)"""
    return [{"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [x, 0, 0]}, {"ctl": ["mouse", "left", "down"]},
            wait(ticks), {"ctl": ["mouse", "left", "up"]}]


add("tank_creative", "has no recipe", 2, "creative tank has no recipe", uncraftable("tank_creative"))
add("cell_creative", "has no recipe", 2, "the item cannot be crafted", uncraftable("cell_creative"))
add("tank_resonant", "hand craft from a reinforced tank", 2, "upgraded from a reinforced",
    craft(0, "tank_resonant_from_reinforced"))
add("cell_resonant", "hand craft from a reinforced cell", 2, "upgraded from a reinforced",
    craft(0, "cell_resonant_from_reinforced"))

add("cell_creative", "stands while a survival player mines the stone beside it", 2, "cannot be broken",
    put(0, 0, 0, TE + "cell_creative"), put(2, 0, 0, STONE), SURVIVAL,
    {"give": "minecraft:diamond_pickaxe", "count": 1}, {"hold": "minecraft:diamond_pickaxe"},
    mine(0, 100), mine(2, 40), wait(5),
    became(0, 0, 0, TE + "cell_creative"), became(2, 0, 0, "minecraft:air"))

# A tick pushes at most the send limit, which no cell takes in whole: the two neighbours fill at their own 32000 RF/t.
add("cell_creative", "pushes out of its sides at a send limit of 100000", 3, "each side set to output",
    frozen([put(0, 0, 0, TE + "cell_creative"), put(0, -1, 0, TE + "cell_resonant"), put(0, 0, 1, TE + "cell_resonant")], 20,
           {"expect_data": [0, -1, 0, rf_between(20 * 32_000, 21 * 32_000)]},
           {"expect_data": [0, 0, 1, rf_between(20 * 32_000, 21 * 32_000)]},
           {"expect_data": [0, 0, 0, r"max_extract_rf\W+100000\D"]}))


def cell_state(tier, stored, capacity, rate, sides):
    energy = {"stored_rf": stored, "capacity_rf": capacity, "max_receive_rf": rate, "max_extract_rf": rate}
    return saved({"tier": tier, "energy": energy, "sides": sides, "redstone": "Low"})


# The source above pushes down into the creative cell's top face, set to input: the source empties, the creative cell
# (its store the largest number) keeps what it had.
add("cell_creative", "swallows the RF a source sends into its input side", 3, "energy sent into it",
    put(0, 0, 0, TE + "cell_creative",
        state=cell_state("Creative", MAX_U64, MAX_U64, 100_000, ["Output", "Input"] + ["Output"] * 4)),
    put(0, 1, 0, TE + "cell_resonant",
        state=cell_state("Resonant", 200_000, 80_000_000, 32_000, ["Output"] + ["Off"] * 5)),
    wait(20), {"expect_data": [0, 1, 0, rf_exact(0)]}, {"expect_data": [0, 0, 0, rf_exact(MAX_U64)]})

for tier, metal in (("basic", "lead"), ("hardened", "invar")):
    add(f"cell_{tier}", f"is pulverized into redstone and {metal}", 3, "a pulverizer",
        put(0, 0, 0, TE + "pulverizer", Items=items(TE + f"cell_{tier}")), put(0, 0, 1, TE + "cell_creative"), wait(300),
        holds(0, 0, 0, "minecraft:redstone", "==8"), holds(0, 0, 0, TE + f"{metal}_ingot", "==3"))
