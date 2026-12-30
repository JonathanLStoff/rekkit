"""Simple spells: Earth Bender, Explosions, Fire Burst, Frozen Water, Holy Blast (facts: scratch facts_a.md)."""
import gen_spell_fx as g

AT = (5, 0, 1)
STAND = (5, 0, 5)
AREA = [16, 14]
T = "spell_table"
M = g.MOD


def cast(spell, paradigm, pre=()):
    return g.simple_cast(spell, paradigm, at=AT, stand=list(STAND), pre=pre)


def at(x=0, y=0, z=0):
    return g.p(STAND, x, y, z)


def sc(spell, name, part, steps):
    """A scenario covering the attribute of `spell` containing `part`."""
    return g.scenario(f"{spell}: {name}", [g.attr(spell, part)], steps, T, AREA)


def count(spell, paradigm, kind, n):
    """Cast at 1 tick per second, so shots that live 2-3 ticks can still be counted."""
    steps = cast(spell, paradigm)
    i = next(k for k, s in enumerate(steps) if "use_item" in s)
    steps.insert(i, {"command": "tick rate 1"})
    steps[i + 2] = {"wait": 1.2}
    steps[i + 3:i + 3] = [{"expect_entity": [f"{M}:{kind}", f"=={n}"], "radius": 16}, {"command": "tick rate 20"}]
    return steps


def hp(kind, name):
    return g.entity_num(kind, "Health", name)


def check(expr):
    return {"expect_value": expr}


def glass(*spots):
    return [g.put(s, "minecraft:glass") for s in spots]


def gone(*spots):
    return [g.block(s, "air|fire") for s in spots]


def energy(spell):
    return g.energy_scenarios(spell, AREA, at=AT, stand=list(STAND))


def contract(spell, java, notes, scenarios):
    return {"java": java, "notes": notes, "for": [T], "scenarios": energy(spell) + scenarios}


SP = "common/spell/simple/"

# ---- Earth Bender
e = "spell_earth_bender"
earth = [
    sc(e, "ranged fires one mud projectile", "ranged use fires", count(e, "ranged", "mud_projectile", 1)),
    sc(e, "melee fires nine mud projectiles", "ranged use fires", count(e, "melee", "mud_projectile", 9)),
    sc(e, "defensive builds stone walls and roof, glass at the roof centre", "energy use",
       cast(e, "defensive") + [g.block(at(x=2), "minecraft:stone"), g.block(at(x=-2), "minecraft:stone"),
                               g.block(at(z=2), "minecraft:stone"), g.block(at(z=-2, y=3), "minecraft:stone"),
                               g.block(at(x=1, y=3), "minecraft:stone"), g.block(at(y=3), "minecraft:glass"),
                               g.block(at(x=1), "air"), check("$before - $after == 700")]),
    sc(e, "environmental turns near water into sand or dirt", "energy use",
       cast(e, "environmental", [g.put(at(x=2), "minecraft:water"), g.put(at(x=6), "minecraft:water")])
       + [g.block(at(x=2), "minecraft:(sand|dirt)"), g.block(at(x=6), "minecraft:water"),
          check("$before - $after == 400")]),
]

# ---- Explosions
x = "spell_explosions"
ring = (at(x=3), at(z=-3), at(x=-3, z=1))  # blasts 0, 36 and 72 (degrees fed as radians)
boom = [
    sc(x, "ranged projectile explodes on a glass pane", "ranged use fires",
       cast(x, "ranged", glass(at(y=1, z=6))) + [{"wait": 2}] + gone(at(y=1, z=6)) + [check("$before - $after == 800")]),
    sc(x, "environmental blasts all around and the blank spell stays held", "ranged use fires",
       cast(x, "environmental", glass(*ring, at(x=8))) + gone(*ring)
       + [g.block(at(x=8), "minecraft:glass"), {"expect_item": [g.BLANK, ">=1"]}]),
    sc(x, "melee blasts four blocks ahead", "energy use",
       cast(x, "melee", glass(at(y=1, z=4), at(x=8))) + gone(at(y=1, z=4))
       + [g.block(at(x=8), "minecraft:glass"), check("$before - $after == 1000")]),
    sc(x, "defensive blasts on the player", "energy use",
       cast(x, "defensive", glass(at(x=2, y=1), at(x=8))) + gone(at(x=2, y=1))
       + [g.block(at(x=8), "minecraft:glass"), check("$before - $after == 3800")]),
]

# ---- Fire Burst
f = "spell_fire_burst"
floor = [STAND[0] - 1, 0, STAND[2] - 1, STAND[0] + 1, 0, STAND[2] + 1]
fire = [
    sc(f, "defensive burns a near husk for 100 seconds, not a far pig", "defensive use",
       cast(f, "defensive", [g.mob("husk", at(x=2)), g.mob("pig", at(x=7))])
       + [g.entity_num("husk", "Fire", "fire"), hp("husk", "h"), hp("pig", "far"),
          check("$fire >= 1500"), check("$h <= 19"), check("$far == 10")]),
    sc(f, "ranged fire projectile burns and hurts", "energy use",
       cast(f, "ranged", [g.mob("husk", at(z=5))])
       + [hp("husk", "h"), check("$h <= 15"), check("$before - $after == 200")]),
    sc(f, "melee fires nine fire projectiles", "energy use", count(f, "melee", "fire_projectile", 9)
       + [check("$before - $after == 600")]),
    sc(f, "environmental lights the floor around the player", "energy use",
       cast(f, "environmental") + [{"expect_blocks": floor + ["minecraft:fire", ">=3"]},
                                   check("$before - $after == 200")]),
]

# ---- Frozen Water
w = "spell_frozen_water"
ice = [
    sc(w, "melee fires five ice projectiles", "melee use fires five", count(w, "melee", "ice_projectile", 5)),
    sc(w, "environmental freezes water within 3, offset one block west", "melee use fires five",
       cast(w, "environmental", [g.put(at(x=-4), "minecraft:water"), g.put(at(x=4), "minecraft:water")])
       + [g.block(at(x=-4), "minecraft:ice"), g.block(at(x=4), "minecraft:water"),
          check("$before - $after == 200")]),
    sc(w, "ranged ice projectile hurts and slows", "energy use",
       cast(w, "ranged", [g.mob("villager", at(z=5))])
       + [hp("villager", "h"), check("$h <= 15")] + g.has_effect("villager", "slowness", True, ns="minecraft")
       + [check("$before - $after == 200")]),
    sc(w, "defensive builds a 5x5 ice wall two blocks south", "energy use",
       cast(w, "defensive") + [g.block(at(x=-2, z=2), "minecraft:ice"), g.block(at(x=2, y=4, z=2), "minecraft:ice"),
                               g.block(at(x=3, z=2), "air"), check("$before - $after == 300")]),
]

# ---- Holy Blast
h = "spell_holy_blast"
holy = [
    sc(h, "defensive fires twenty holy projectiles", "defensive use fires", count(h, "defensive", "holy_projectile", 20)),
    sc(h, "environmental deals 5, and 15 to undead, only near", "defensive use fires",
       cast(h, "environmental", [g.mob("villager", at(x=2)), g.mob("husk", at(x=-2)), g.mob("pig", at(x=8))])
       + [hp("villager", "v"), hp("husk", "u"), hp("pig", "far"),
          check("$v <= 15"), check("$v >= 11"), check("$u <= 7"), check("$far == 10")]),
    sc(h, "ranged holy projectile deals 8", "energy use",
       cast(h, "ranged", [g.mob("villager", at(z=5))])
       + [hp("villager", "v"), check("$v <= 13"), check("$before - $after == 200")]),
    sc(h, "melee hurts two blocks ahead only", "energy use",
       cast(h, "melee", [g.mob("villager", at(z=2)), g.mob("pig", at(x=8))])
       + [hp("villager", "v"), hp("pig", "far"), check("$v <= 15"), check("$far == 10"),
          check("$before - $after == 600")]),
]

IDS = " Assumed ids: blood_magic:{mud,fire,ice,holy}_projectile; minecraft:slowness."
CONTRACTS = {
    e: contract(e, SP + "SpellEarthBender.java:17-203; BlankSpell.java:62-63; MudProjectile.java:66-95",
                "Walls and roof are stone; only the roof centre is glass." + IDS, earth),
    x: contract(x, SP + "SpellExplosions.java:14-105; TEHomHeart.java:34-54; BlankSpell.java:61-67",
                "Quirk: environmental feeds degrees to cos/sin. Its null return is discarded by TEHomHeart.castSpell, "
                "so the held blank spell stays." + IDS, boom),
    f: contract(f, SP + "SpellFireBurst.java:18-137; FireProjectile.java:51-96",
                "setFire(100) is seconds. Box is uneven (-2..+3 horizontally)." + IDS, fire),
    w: contract(w, SP + "SpellFrozenWater.java:16-203; IceProjectile.java:52-85",
                "Quirks: environmental has no syphon of its own and its x centre is -1; defensive has no owner or "
                "sneak check and is a 5x5 wall (pitch past 40 puts it at y-1 / y+3, not covered)." + IDS, ice),
    h: contract(h, SP + "SpellHolyBlast.java:18-187; HolyProjectile.java:64-81",
                "HolyProjectile doubles damage on undead. Environmental blast is centred on the caster." + IDS, holy),
}
