"""Magic: the charged stones, lenses, catalysts, amulets and rings. Not covered, see the report: projectiles and their
fuel, the mercurial eye and tablet screens, the alchemical bags (their contents are not reachable by any step), the
stones that feed food or XP (no step reads food or XP), the rods' scan values, and per-tick chances."""

from gen_steps import check, put, test, use, wait
from scenario_text import FEATURES, attr, charge_of, item

STONE = "minecraft:stone"
COAL = "equivalent_rust_2:alchemical_coal"
LOOT = "equivalent_rust_2:loot_ball"
COVALENCE = "equivalent_rust_2:medium_covalence_dust"


SEEN = {}


def T(name, start, *steps, area=None):
    """The attribute of `name` that starts with `start`, tested at the level the outline gives it."""
    full = next(a for a in FEATURES[name] if a.endswith(attr(name, start)))
    base = f"{name} {start[:40]}"
    SEEN[base] = SEEN.get(base, 0) + 1
    return test(f"{base} #{SEEN[base]}", int(full[1]), attr(name, start), *steps, area=area)


def use_fuel(item, x, y, z):
    """Right-click with the fuel kept in the inventory (the harness clears it otherwise)."""
    return {"use": item, "on": [x, y, z], "keep": True}


def is_(x, y, z, block):
    """Exactly this block is here now (a state the action changed)."""
    if block == "minecraft:air":  # `blocks` lists no air, so a count can't see it
        return {"ctl": ["command", "execute if block {x} {y} {z} minecraft:air"], "at": [x, y, z], "expect": "Test passed"}
    return {"expect_blocks": [x, y, z, x, y, z, block, "==1"]}


def hold(name, charge=None):
    return {"hold": item(name, charge)}


def slab(x1, x2, y1, y2, z1, z2, block=STONE):
    """A solid box of `block`, from its lowest north-west corner, laid bottom to top, rows north to south."""
    layer = ["S" * (x2 - x1 + 1) for _ in range(z2 - z1 + 1)]
    return {"build": {"layers": [layer for _ in range(y2 - y1 + 1)], "key": {"S": block}, "at": [x1, y1, z1]}}


def count(x1, y1, z1, x2, y2, z2, block, expected):
    """Counts `block` in the box and checks the number, which the scenario saved as `n`."""
    if block == "minecraft:air":  # `blocks` lists no air: count what is left in the box instead
        left = (x2 - x1 + 1) * (y2 - y1 + 1) * (z2 - z1 + 1) - expected
        return [{"blocks": [x1, y1, z1, x2, y2, z2], "save": "n"}, check(f"$n == {left}")]
    return [{"blocks": [x1, y1, z1, x2, y2, z2, block], "save": "n"}, check(f"$n == {expected}")]


def fall(name, start, charge=None):
    """A fall of 9 blocks bare, then with the item carried: the carried one takes none."""
    return T(name, start, {"fall": 9, "save": "bare"}, hold(name, charge), wait(5), {"fall": 9, "save": "worn"},
             check("$bare > 0"), check("$worn == 0"))


def fireproof(name, worn=False):
    """4 fire damage hurts a bare player and not one with this item in the hotbar (or worn)."""
    fire = {"damage": 4, "type": "minecraft:on_fire"}
    put_on = {"equip": item(name), "slot": "chest"} if worn else hold(name)
    return T(name, "worn, gives fire immunity" if worn else "gives fire immunity", {"command": "gamemode survival"}, {**fire, "save": "bare"}, put_on, wait(5),
             {**fire, "save": "guarded"}, check("$bare > 0"), check("$guarded < 1"))


SCENARIOS = {
    "infernal_armor": [fireproof("infernal_armor", worn=True)],
    "philosophers_stone": [
        T("philosophers_stone", "right click on stone gives", put(0, 0, 0, STONE), use(item("philosophers_stone"), 0, 0, 0),
          wait(12), is_(0, 0, 0, "minecraft:cobblestone"), use(item("philosophers_stone"), 0, 0, 0), wait(12),
          is_(0, 0, 0, STONE)),
        T("philosophers_stone", "right click on stone gives", put(0, 0, 0, "minecraft:cobblestone"),
          {"key": "shift", "action": "down"}, use(item("philosophers_stone"), 0, 0, 0), wait(5),
          {"key": "shift", "action": "up"}, is_(0, 0, 0, "minecraft:grass_block")),
        T("philosophers_stone", "right click on stone gives", put(0, 0, 0, "minecraft:cobblestone"), put(0, 1, 0, STONE),
          {"key": "shift", "action": "down"}, use(item("philosophers_stone"), 0, 0, 0), wait(5),
          {"key": "shift", "action": "up"}, is_(0, 0, 0, "minecraft:dirt")),
        T("philosophers_stone", "the area is a cube", slab(-1, 1, -1, 1, 0, 2), put(0, 0, 3, STONE),
          use(item("philosophers_stone", 1), 0, 0, 0), wait(10), count(-1, -1, 0, 1, 1, 2, "minecraft:cobblestone", 27),
          is_(0, 0, 3, STONE)),
        T("philosophers_stone", "the area is a cube", slab(-1, 1, -1, 1, 0, 4), put(0, 0, 5, STONE),
          hold("philosophers_stone", 2), {"key": "g"}, {"interact": [0, 0, 0]}, wait(10),
          count(-1, -1, 0, 1, 1, 4, "minecraft:cobblestone", 45), is_(0, 0, 5, STONE)),
        T("philosophers_stone", "the area is a cube", slab(-1, 1, -1, 1, 0, 0), put(0, 0, 1, STONE),
          hold("philosophers_stone", 1), {"key": "g"}, {"key": "g"}, {"interact": [0, 0, 0]}, wait(10),
          count(-1, -1, 0, 1, 1, 0, "minecraft:cobblestone", 9), is_(0, 0, 1, STONE)),
        T("philosophers_stone", "the mode key cycles", hold("philosophers_stone"), {"key": "g"},
          {"expect_message": "transmuting in a line"}, {"key": "g"}, {"expect_message": "transmuting in a panel"}),
        T("philosophers_stone", "each charge step", hold("philosophers_stone", 0), {"key": "v"}, wait(12), {"key": "v"},
          wait(12), {"key": "v"}, wait(12), {"key": "v"}, wait(12), charge_of("up"), check("$up == 4"),
          {"key": "shift", "action": "down"}, {"key": "v"}, {"key": "shift", "action": "up"}, wait(12),
          charge_of("down"), check("$down == 3")),
    ],
    "destruction_catalyst": [
        T("destruction_catalyst", "right click on a block breaks", slab(-1, 1, -1, 1, 0, 3), put(0, 0, 4, STONE),
          {"give": COAL, "count": 1}, use_fuel(item("destruction_catalyst", 1), 0, 0, 0), wait(10),
          count(-1, -1, 0, 1, 1, 3, "minecraft:air", 36), is_(0, 0, 4, STONE)),
        T("destruction_catalyst", "breaks only blocks", slab(-1, 1, -1, 1, 0, 3), put(1, 0, 2, "minecraft:bedrock"),
          {"give": COAL, "count": 1}, use_fuel(item("destruction_catalyst", 1), 0, 0, 0), wait(10),
          count(-1, -1, 0, 1, 1, 3, "minecraft:air", 35), is_(1, 0, 2, "minecraft:bedrock")),
        T("destruction_catalyst", "each broken block costs one fuel", slab(-1, 1, -1, 1, 0, 8),
          {"give": COAL, "count": 1}, use_fuel(item("destruction_catalyst", 2), 0, 0, 0), wait(20),
          count(-1, -1, 0, 1, 1, 8, "minecraft:air", 64)),
        T("destruction_catalyst", "the drops of one use", slab(-1, 1, -2, 1, 2, 5), {"give": COAL, "count": 1},
          use_fuel(item("destruction_catalyst", 1), 0, 0, 2), wait(20),  # out of reach: a ball picked up opens
          {"expect_entity": ["minecraft:item", "==1"], "radius": 6}),
    ],
    "catalytic_lens": [
        T("catalytic_lens", "right click on a block breaks", slab(-1, 1, -1, 1, 0, 3), put(0, 0, 4, STONE),
          {"give": COAL, "count": 1}, use_fuel(item("catalytic_lens", 1), 0, 0, 0), wait(10),
          count(-1, -1, 0, 1, 1, 3, "minecraft:air", 36), is_(0, 0, 4, STONE)),
        T("catalytic_lens", "its maximum charge is 7", hold("catalytic_lens", 0), *[{"key": "v"} for _ in range(9)],
          wait(12), charge_of("up"), check("$up == 7")),
    ],
    "evertide_amulet": [
        T("evertide_amulet", "right click on air or snow at charge 0", put(0, 0, 0, "minecraft:snow"),
          use(item("evertide_amulet"), 0, 0, 0), wait(5), [{"blocks": [-1, 0, -1, 1, 0, 1, "minecraft:water"], "save": "n"}, check("$n >= 1")],  # placed water spreads over the ticks
          is_(0, 0, 0, "minecraft:water")),
        T("evertide_amulet", "right click at charge 1 to 4", put(0, 0, 1, "minecraft:snow"), {"look": [0, 90]},
          use(item("evertide_amulet", 2), 0, 0, 1), wait(5), count(-1, 0, 0, 1, 0, 2, "minecraft:water", 9)),
        T("evertide_amulet", "air right click places", put(0, 1, 1, STONE), hold("evertide_amulet"), {"use_item": True},
          wait(5), is_(0, 1, 0, "minecraft:water")),
    ],
    "volcanite_amulet": [
        T("volcanite_amulet", "right click on air at charge 0", put(0, 1, 1, STONE), {"give": "minecraft:redstone", "count": 1},
          hold("volcanite_amulet"), {"use_item": True}, wait(5), is_(0, 1, 0, "minecraft:lava"),
          {"expect_item": ["minecraft:redstone", "==0"]}),
        T("volcanite_amulet", "the extra key removes all water", put(0, 0, 0, "minecraft:water"),
          put(2, 0, 1, "minecraft:water"), {"blocks": [0, 0, 0, 3, 1, 2, "minecraft:water"], "save": "before"},
          hold("volcanite_amulet", 2), {"key": "c"}, wait(5),
          {"blocks": [0, 0, 0, 3, 1, 2, "minecraft:water"], "save": "after"}, check("$before == 2"), check("$after == 0")),
        fireproof("volcanite_amulet"),
    ],
    "divining_rod": [
        T("divining_rod", "right click on a block sends chat", put(0, 0, 0, STONE), use(item("divining_rod"), 0, 0, 0), wait(5),
          {"expect_message": "Divining suggests a value around\\.\\.\\. \\d+"}),
    ],
    "ring_of_ignition": [
        fireproof("ring_of_ignition"),
        T("ring_of_ignition", "right click in air or release makes a fire wall", slab(-3, 3, -1, -1, -4, 4),
          hold("ring_of_ignition", 1), {"use_item": True}, wait(5),
          {"blocks": [-3, 0, -4, 3, 1, 4, "minecraft:fire"], "save": "n"}, check("$n >= 20")),
    ],
    "harvest_goddess_band": [
        T("harvest_goddess_band", "right click on farmland plants wheat", {"build": {"layers": [["F" * 11] * 11],
          "key": {"F": "minecraft:farmland[moisture=7]"}, "at": [0, 0, 0]}}, {"give": "minecraft:wheat_seeds", "count": 200},
          {"tp": [5, 1, 4]}, use_fuel(item("harvest_goddess_band"), 5, 0, 5), wait(10), count(0, 1, 0, 10, 1, 10, "minecraft:wheat", 121),
          {"expect_item": ["minecraft:wheat_seeds", "==79"]}),
    ],
    "black_hole_band": [
        T("black_hole_band", "right click in air removes the water", hold("black_hole_band"), {"command": "tick rate 20"},
          # Walled in, so the water cannot flow: the ring takes the first water in sight. The player looks over the slab.
          put(0, 0, 1, STONE), put(-1, 1, 1, STONE), put(1, 1, 1, STONE), put(0, 1, 0, "minecraft:stone_slab"), put(0, 1, 2, STONE),
          put(0, 1, 1, "minecraft:water"), {"use_item": True}, wait(5), {"command": "tick rate 60"}, is_(0, 1, 1, "minecraft:air")),
    ],
    "void_ring": [
        T("void_ring", "release teleports the player", put(0, 1, 6, STONE), {"state": "position.2", "save": "before"},
          hold("void_ring"), {"key": "r"}, wait(5), {"state": "position.2", "save": "after"},
          check("$after - $before >= 4")),
        T("void_ring", "right click in air removes the water", hold("void_ring"), {"command": "tick rate 20"},
          put(0, 1, 1, "minecraft:water"), {"use_item": True}, wait(5), {"command": "tick rate 60"}, is_(0, 1, 1, "minecraft:air")),
    ],
    "swiftwolfs_rending_gale": [
        fall("swiftwolfs_rending_gale", "passive cancels fall distance"),
    ],
    "ring_of_arcana": [
        fireproof("ring_of_arcana"),
        fall("ring_of_arcana", "it never takes fall damage"),
    ],
    "archangels_smite": [
        T("archangels_smite", "right click in air fires one grim arrow", {"give": "minecraft:arrow", "count": 1},
          {"give": "minecraft:dirt", "count": 14}, hold("archangels_smite"), {"use_item": True}, wait(5),
          {"expect_item": ["minecraft:arrow", "==0"]}, {"expect_item": ["minecraft:dirt", "==14"]}),
        T("archangels_smite", "release toggles the active bit", {"give": "minecraft:arrow", "count": 20},
          hold("archangels_smite"), {"key": "r"}, wait(10), {"expect_item": ["minecraft:arrow", "<=15"]}),
    ],
    "talisman_of_repair": [
        T("talisman_of_repair", "while carried, repairs every item", {"give": "minecraft:iron_pickaxe[damage=200]", "count": 1},
          {"ctl": ["inventory"], "save": {"name": "before", "regex": r"damage\D+(\d+)"}},
          {"give": COVALENCE, "count": 10}, {"give": "equivalent_rust_2:talisman_of_repair", "count": 1}, wait(2),
          {"ctl": ["inventory"], "save": {"name": "after", "regex": r"damage\D+(\d+)"}},
          check("$before - $after >= 85")),
        T("talisman_of_repair", "each repair uses one covalence dust", {"give": "minecraft:iron_pickaxe[damage=200]", "count": 1},
          {"give": COVALENCE, "count": 10}, {"give": "equivalent_rust_2:talisman_of_repair", "count": 1}, wait(2),
          {"expect_item": [COVALENCE, "<=9"]}),
    ],
    "watch_of_flowing_time": [
        T("watch_of_flowing_time", "the extra key advances", {"command": "time set 1000"},
          {"ctl": ["command", "time query daytime"], "save": "t0"}, hold("watch_of_flowing_time", 2), {"key": "c"}, wait(20),
          {"ctl": ["command", "time query daytime"], "save": "t1"}, check("$t1 - $t0 > 60")),
    ],
    "soul_stone": [
        T("soul_stone", "right click or release heals 2", {"command": "difficulty easy"}, {"command": "gamemode survival"},
          {"command": "gamerule natural_health_regeneration false"},
          {"give": COAL, "count": 1}, hold("soul_stone"),
          {"command": "gamemode survival"}, {"command": "damage @s 6 minecraft:generic"}, wait(3),
          {"state": "health", "save": "before"}, {"use_item": True}, wait(5), {"state": "health", "save": "after"},
          check("$after - $before == 2"), {"command": "gamerule natural_health_regeneration true"}),
        T("soul_stone", "while active and health is below 20", {"command": "gamemode survival"},
          {"damage": 6, "type": "minecraft:generic"}, {"give": COAL, "count": 1}, hold("soul_stone"), {"key": "g"},
          {"state": "health", "save": "before"}, wait(60), {"state": "health", "save": "after"},
          check("$after - $before >= 4")),
    ],
    "gem_of_eternal_density": [
        T("gem_of_eternal_density", "while on, it takes one item per tick", {"give": "minecraft:cobblestone", "count": 64},
          {"give": "minecraft:cobblestone", "count": 64}, hold("gem_of_eternal_density"), {"key": "g"}, wait(20),
          {"expect_item": ["minecraft:cobblestone", "<=110"]}),
    ],
}

# The slab starts one below the floor: the hammer takes the floor too, and its ball would fall through the hole.
SCENARIOS["dark_matter_hammer"] = [
    test("dark_matter_hammer right click on stone drops one loot ball for the whole area", 2, [],
         slab(-1, 1, -2, 1, 2, 5), {"give": COAL, "count": 1}, use_fuel(item("dark_matter_hammer", 1), 0, 0, 2), wait(20),
         {"ctl": ["entities", "16", "minecraft:item"]}, {"ctl": ["inventory"]},
         count(-1, -1, 2, 1, 1, 4, "minecraft:air", 27),
         {"expect_entity": ["minecraft:item", "==1"], "radius": 6}),  # out of reach: one ball, not one item per block
]
