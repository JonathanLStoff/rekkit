"""Armour: the points a piece gives, what a suit piece takes off a hit, and what the boots do to a fall."""

from gen_steps import check, test, wait
from scenario_text import attr, charge_of, item

HIT = 10


def points(name, slot, start, amount):
    """The player's armour bare, then with the piece on: the piece's points."""
    return test(f"{name} gives {amount} armour", 2, attr(name, start), {"attribute": "minecraft:armor", "target": "@s", "save": "bare"},
                {"equip": item(name), "slot": slot}, {"attribute": "minecraft:armor", "target": "@s", "save": "worn"},
                check(f"$worn - $bare == {amount}"))


def absorbs(name, slot, charge, share, start):
    """A hit of 10 takes `share` off with the suit piece on; the piece spends 800 EU (QuantumSuit 900) per whole point it takes (Forge's int cast, at least 1)."""
    # Natural regeneration and hurt immunity (20 ticks after a hit) moved the bare hit by 1 to 3: stop both, heal before each hit.
    heal = {"command": "effect give @s minecraft:instant_health 1 255"}
    return test(f"{name} takes {share} off a hit", 2, attr(name, start),
                {"command": "gamerule natural_health_regeneration false"}, heal, wait(25),
                {"damage": HIT, "type": "minecraft:mob_attack", "save": "bare"},
                {"equip": item(name, charge), "slot": slot}, charge_of("before"), heal, wait(25),
                {"damage": HIT, "type": "minecraft:mob_attack", "save": "worn"}, charge_of("after"),
                {"command": "gamerule natural_health_regeneration true"},
                check(f"abs($worn - $bare * {1 - share}) <= 0.5"),
                check(f"abs($before - $after - {max(1, int(share * HIT)) * (900 if name.startswith('quantum') else 800)}) <= 150"))


def falls(name, slot, charge, start, expect):
    """A fall of 9 blocks bare, then with the piece on: `expect` compares them."""
    if charge is None:
        return test(f"{name} changes a fall of 9", 2, attr(name, start), {"fall": 9, "save": "bare"},
                    {"equip": item(name), "slot": slot}, {"fall": 9, "save": "worn"}, check("$bare > 0"), check(expect))
    return test(f"{name} changes a fall of 9", 2, attr(name, start), {"fall": 9, "save": "bare"},
                {"equip": item(name, charge), "slot": slot}, charge_of("before"), {"fall": 9, "save": "worn"}, charge_of("after"),
                check("$bare > 0"), check(expect))


SCENARIOS = {
    "bronze_helmet": [points("bronze_helmet", "head", "165 durability", 3)],
    "bronze_chestplate": [points("bronze_chestplate", "chest", "240 durability", 8)],
    "bronze_leggings": [points("bronze_leggings", "legs", "225 durability", 6)],
    "bronze_boots": [points("bronze_boots", "feet", "195 durability", 3)],
    "composite_vest": [
        test("a composite vest is chest armour", 2, attr("composite_vest", "chest armour"),
             {"attribute": "minecraft:armor", "target": "@s", "save": "bare"}, {"equip": item("composite_vest"), "slot": "chest"},
             {"attribute": "minecraft:armor", "target": "@s", "save": "worn"}, check("$worn > $bare")),
    ],
    "nanosuit_helmet": [absorbs("nanosuit_helmet", "head", 100000, 0.135, "absorbs 13.5%")],
    "nanosuit_bodyarmor": [absorbs("nanosuit_bodyarmor", "chest", 100000, 0.36, "absorbs 36%")],
    "nanosuit_leggings": [absorbs("nanosuit_leggings", "legs", 100000, 0.27, "absorbs 27%")],
    "nanosuit_boots": [
        absorbs("nanosuit_boots", "feet", 100000, 0.135, "absorbs 13.5%"),
        falls("nanosuit_boots", "feet", 100000, "a fall under 8", "$worn == 0"),
    ],
    "quantumsuit_helmet": [absorbs("quantumsuit_helmet", "head", 1000000, 0.15, "absorbs 15%")],
    "quantumsuit_bodyarmor": [absorbs("quantumsuit_bodyarmor", "chest", 1000000, 0.44, "absorbs 44%")],
    "quantumsuit_boots": [falls("quantumsuit_boots", "feet", 1000000, "falls cost 900 EU", "$before - $after == 5400")],
    "rubber_boots": [falls("rubber_boots", "feet", None, "64 durability", "$worn == 0")],
}
