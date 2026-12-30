"""Spell contracts, writer b: lightning bolt, teleport, watery grave, wind gust."""
import gen_spell_fx as g

COW = '{PersistenceRequired:1b,attributes:[{id:"minecraft:movement_speed",base:0.0d}]}'  # NoAI would ignore velocity
AREA = [14, 16]
AT = [6, 0, 1]
STAND = g.p(AT, z=2)
DEAD = ("original quirk: `!checkAndSetItemOwner(..) && !isSneaking()` (SoulNetworkHandler.java:271-287 is true for any "
        "bound stack), so the effect never runs; the table still charges (BlankSpell.java:62-63)")


def fx(spell, paradigm, name, covers, pre, before, after, wait=20, look=(0, 0), area=AREA):
    """A table cast; `before` steps run just before the click, `after` steps after it."""
    steps = g.simple_cast(spell, paradigm, at=AT, stand=STAND, look=look, pre=pre, wait=wait)
    i = steps.index(g.lp("before"))
    steps[i:i] = before
    return g.scenario(f"{spell}: {name}", covers, steps + after, "spell_table", area)


def mob(kind, dz, nbt=None, dx=0):
    at = g.p(STAND, x=dx, z=dz)
    return g.mob(kind, at, nbt) if nbt else g.mob(kind, at)


def clear(*kinds):
    return [{"command": f"kill @e[type=minecraft:{k}]"} for k in kinds]


def paid():
    return [{"expect_value": "$before > $after"}]


def hurt_check(spell, paradigm, text, dz):
    """Dead paradigm: a husk that the effect would hurt keeps its health."""
    return fx(spell, paradigm, f"{paradigm} is paid but hurts nothing (quirk)", [text],
              clear("husk") + [mob("husk", dz)], [g.entity_num("husk", "Health", "h0")],
              paid() + [g.entity_num("husk", "Health", "h1"), {"expect_value": "$h0 == $h1"}], wait=40)


def moved_check(paradigm, dz):
    """Dead teleport: neither the player nor a husk moves."""
    text = g.attr("spell_teleport", "energy use")
    before = [g.player_num("position.0", "px0"), g.player_num("position.2", "pz0"),
              g.entity_num("husk", "Pos[0]", "mx0"), g.entity_num("husk", "Pos[2]", "mz0")]
    after = paid() + [g.player_num("position.0", "px1"), g.player_num("position.2", "pz1"),
                      g.entity_num("husk", "Pos[0]", "mx1"), g.entity_num("husk", "Pos[2]", "mz1")]
    after += [{"expect_value": f"${a}0 == ${a}1"} for a in ("px", "pz", "mx", "mz")]
    return fx("spell_teleport", paradigm, f"{paradigm} is paid but teleports nothing (quirk)", [text],
              clear("husk") + [mob("husk", dz)], before, after, wait=40)


# lightning bolt
L = "spell_lightning_bolt"
L_DEF = g.attr(L, "five lightning bolts")
L_INV = g.attr(L, "inverted owner check")
L_ENERGY = g.attr(L, "energy use")

bolts = fx(L, "defensive", "defensive strikes five bolts", [L_DEF], [],
           [{"expect_entity": ["minecraft:lightning_bolt", "==0"], "radius": 64}], [], wait=1)
i = bolts["steps"].index({"use_item": 0.2})
bolts["steps"].insert(i, {"command": "tick rate 2"})  # keeps the short-lived bolts countable
bolts["steps"] += [{"expect_entity": ["minecraft:lightning_bolt", "==5"], "radius": 64}, {"command": "tick rate 20"}]

RAINING = ('execute if predicate {condition:"minecraft:weather_check",raining:true} '
           'run summon minecraft:marker 0 100 0')
storm = fx(L, "melee", "melee is paid but starts no rain (quirk)", [L_INV],
           [{"command": "weather clear"}] + clear("marker"), [], paid()
           + [{"command": "execute at @p run " + RAINING.replace("0 100 0", "~ ~ ~")},
              {"expect_entity": ["minecraft:marker", "==0"], "radius": 16},
              {"command": "weather clear"}], wait=60)

# watery grave
W = "spell_watery_grave"
W_ENERGY = g.attr(W, "energy use")
water = [g.p(STAND, x=2), g.p(STAND, x=-2), g.p(STAND, z=2), g.p(STAND, x=2, z=2)]

# wind gust
G = "spell_wind_gust"
G_DEF = g.attr(G, "velocity 5")
G_ENV = g.attr(G, "pushes nearby")
G_ENERGY = g.attr(G, "energy use")


def flung(paradigm, name, text, dz, wait, checks):
    return fx(G, paradigm, name, [text], clear("cow") + [mob("cow", dz, COW)],
              [g.entity_num("cow", "Pos[1]", "y0"), g.entity_num("cow", "Pos[2]", "z0")],
              paid() + [g.entity_num("cow", "Pos[1]", "y1"), g.entity_num("cow", "Pos[2]", "z1")]
              + [{"expect_value": c} for c in checks], wait=wait)


CONTRACTS = {
    L: {
        "java": "SpellLightningBolt.java:15-138, LightningBoltProjectile.java:51-84, BlankSpell.java:49-80",
        "notes": "Ranged and melee are dead (quirk, " + DEAD + "). Defensive bolts land 1 to 8 blocks BELOW the player "
                 "(nextInt(8)-8, SpellLightningBolt.java:94). Environmental projectile strikes lightning instead of "
                 "damage. Predicate syntax and vanilla lightning_bolt entity are assumed.",
        "for": ["spell_table"],
        "scenarios": [
            bolts,
            hurt_check(L, "ranged", L_INV, 5),
            storm,
            fx(L, "environmental", "environmental strikes lightning on the target", [L_ENERGY],
               clear("husk") + [mob("husk", 5)], [g.entity_num("husk", "Health", "h0")],
               paid() + [g.entity_num("husk", "Health", "h1"), {"expect_value": "$h0 > $h1"}], wait=30),
        ] + g.energy_scenarios(L),
    },
    "spell_teleport": {
        "java": "SpellTeleport.java:21-142, TeleportProjectile.java:66-119, BlankSpell.java:49-80",
        "notes": "All four paradigms are dead (quirk, " + DEAD + ").",
        "for": ["spell_table"],
        "scenarios": [moved_check(n, dz) for n, dz in
                      (("ranged", 5), ("melee", 5), ("defensive", 2), ("environmental", 2))]
                     + g.energy_scenarios("spell_teleport"),
        "untested": {
            g.attr("spell_teleport", "teleports the player randomly"):
                "never happens: inverted guard at SpellTeleport.java:56",
            g.attr("spell_teleport", "teleports nearby living"):
                "never happens: inverted guard at SpellTeleport.java:92",
        },
    },
    W: {
        "java": "SpellWateryGrave.java:20-181, WaterProjectile.java:46-75, BlankSpell.java:49-80",
        "notes": "All four paradigms are dead (quirk, " + DEAD + "). The unreachable defensive code doubles damage for "
                 "fire-immune targets, not wet ones (SpellWateryGrave.java:93).",
        "for": ["spell_table"],
        "scenarios": [
            hurt_check(W, "ranged", W_ENERGY, 5),
            hurt_check(W, "melee", W_ENERGY, 3),
            hurt_check(W, "defensive", W_ENERGY, 2),
            fx(W, "environmental", "environmental is paid but places no water (quirk)", [W_ENERGY], [], [],
               paid() + [g.block(at, "minecraft:air") for at in water]),
        ] + g.energy_scenarios(W),
        "untested": {
            g.attr(W, "5x5 layer of water"): "never happens: inverted guard at SpellWateryGrave.java:132",
            g.attr(W, "2 damage and Drowning"): "never happens: inverted guard at SpellWateryGrave.java:74",
        },
    },
    G: {
        "java": "SpellWindGust.java:19-212, WindGustProjectile.java:63-75, BlankSpell.java:49-80",
        "notes": "All four owner checks are normal. Melee ignores pitch for the horizontal push. Cows with zero walk "
                 "speed are targets because NoAI mobs ignore velocity.",
        "for": ["spell_table"],
        "scenarios": [
            fx(G, "defensive", "defensive launches the player along the look", [G_DEF], [],
               [g.player_num("position.0", "x0"), g.player_num("position.2", "z0")],
               paid() + [g.player_num("position.0", "x1"), g.player_num("position.2", "z1"),
                         {"expect_value": "$z1 - $z0 >= 8"}, {"expect_value": "($x1 - $x0) * ($x1 - $x0) < 1"}],
               wait=40, area=[14, 40]),
            flung("environmental", "environmental pushes a mob up and away", G_ENV, 2, 8,
                  ["$z1 - $z0 >= 3"]),
            fx(G, "environmental", "environmental leaves a mob outside 3 blocks", [G_ENV],
               clear("cow") + [mob("cow", 0, COW, dx=-6)], [g.entity_num("cow", "Pos[0]", "x0")],
               paid() + [g.entity_num("cow", "Pos[0]", "x1"), {"expect_value": "$x0 == $x1"}]),
            flung("melee", "melee flings a mob 3 blocks ahead", G_ENERGY, 3, 7, ["$y1 - $y0 >= 2"]),
            flung("ranged", "ranged gust lifts the target", G_ENERGY, 4, 10, ["$y1 - $y0 >= 1"]),
        ] + g.energy_scenarios(G),
    },
}
