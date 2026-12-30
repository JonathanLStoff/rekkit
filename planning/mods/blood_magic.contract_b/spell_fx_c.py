"""Ice impact bodies (impactEffects/ice)."""
import gen_spell_fx as g

ICE, AIR = "minecraft:ice", "minecraft:air"


def S(name, key, paradigm, steps, area=None):
    hits = [a.split(": ", 1)[1] for a in g.FEATURES["spell_effect_table"]["attributes"]
            if a.split(": ", 2)[1] == key]
    assert len(hits) == 1, key
    return g.scenario(name, hits, steps, g.CASTERS[paradigm], area)


def cast(paradigm, mod=None, setup=(), after=(), wait=30, **kw):
    """Chain and crystal, `setup` just before the cast, `after` behind it."""
    kw.setdefault("stand", [1, 0, 3])
    steps = g.linked_cast(paradigm, "ice", mod, wait=wait, **kw)
    i = steps.index(g.lp("before"))
    return steps[:i] + list(setup) + steps[i:] + list(after)


def num(who, path, name):
    return {"data": {"entity": who, "path": path}, "save": name}


def cow(at):
    return g.mob("cow", at)


def fx(path, name, who="@e[type=minecraft:cow,limit=1,sort=nearest]", eid="minecraft:slowness"):
    return num(who, 'active_effects[{id:"%s"}].%s' % (eid, path), name)


def water(x, z):
    """A water source walled in so it cannot flow."""
    return [g.put([x + dx, 0, z + dz], "minecraft:stone") for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1))] + [
        g.put([x, 0, z], "minecraft:water")]


wall = [g.put([x, y, 7], "minecraft:stone") for x in (0, 1, 2) for y in (0, 1)]
attack = [{"attack": "minecraft:cow"}, {"wait": 3}]
freeze, unfreeze = [{"command": "tick freeze"}], [{"command": "tick unfreeze"}]
S_ = []
S_.append(S("ice projectile default puts ice on the hit face", "ice_projectile_default", "projectile",
            cast("projectile", None, [*wall, g.block([1, 1, 6], AIR)], [g.block([1, 1, 6], ICE),
                 g.block([1, 1, 7], "minecraft:stone")]), [6, 12]))
S_.append(S("ice projectile defensive snows a box P+1 by Q", "ice_projectile_defensive", "projectile",
            cast("projectile", "defensive", wall,
                 [g.block([1, 0, 5], "minecraft:snow_block"), g.block([3, 0, 6], "minecraft:snow_block"),
                  g.block([1, 0, 4], AIR)], power=1, potency=1), [8, 12]))
S_.append(S("ice projectile environmental freezes water beside its path", "ice_projectile_environmental",
            "projectile",
            cast("projectile", "environmental", [*water(3, 6), *water(7, 6), {"wait": 5}],
                 [g.block([3, 0, 6], ICE), g.block([7, 0, 6], "minecraft:water")], power=1), [12, 12]))
S_.append(S("ice projectile offensive: slow 120 ticks amplifier 1", "ice_projectile_offensive", "projectile",
            cast("projectile", "offensive", [cow([1, 0, 7])],
                 [fx("amplifier", "m"), fx("duration", "d"), {"expect_value": "$m == 1"},
                  {"expect_value": "$d > 70"}], power=1, potency=1, wait=10), [6, 12]))
S_.append(S("ice melee defensive raises a strip at range Q+1", "ice_melee_defensive", "melee",
            cast("melee", "defensive", [],
                 [g.block([0, 0, 5], ICE), g.block([2, 2, 5], ICE), g.block([3, 0, 5], AIR),
                  g.block([1, 3, 5], AIR), g.block([1, 0, 4], AIR)], power=1, potency=1)))
S_.append(S("ice melee environmental spawns P+1 snowballs", "ice_melee_environmental", "melee",
            cast("melee", "environmental", [cow([1, 0, 4]), {"wait": 5}, *freeze],
                 [{"expect_entity": ["minecraft:snowball", "==3"], "radius": 20}, *unfreeze],
                 power=2, wait=0), [8, 10]))
S_.append(S("ice melee offensive launches the target over ice", "ice_melee_offensive", "melee",
            cast("melee", "offensive", [cow([1, 0, 4]), {"wait": 5}, *freeze],
                 [num("@e[type=minecraft:cow,limit=1]", "Motion[1]", "v"), {"expect_value": "$v > 1.15"},
                  {"expect_value": "$v < 1.25"}, g.block([1, 0, 4], ICE), g.block([1, 1, 4], ICE), *unfreeze],
                 power=1, wait=0)))
S_.append(S("ice self default launches the player and leaves ice", "ice_self_default", "self",
            cast("self", None, [], [g.player_num("position.1", "y"), {"expect_value": "$y > 4"},
                 g.block([1, 0, 3], ICE), g.block([1, 1, 3], ICE)], power=1, wait=8), [6, 8, 20]))
CLOAK = "blood_magic:ice_cloak"
S_.append(S("ice self defensive: cloak 900 ticks amplifier 1", "ice_self_defensive", "self",
            cast("self", "defensive", [],
                 [fx("amplifier", "m", "@p", CLOAK), fx("duration", "d", "@p", CLOAK),
                  {"expect_value": "$m == 1"}, {"expect_value": "$d > 800"}], power=1, potency=1, wait=5)))
S_.append(S("ice self environmental lays a path 8 long, 3 wide, under the feet", "ice_self_environmental", "self",
            cast("self", "environmental", [g.put([1, 4, 3], "minecraft:stone"), {"tp": [1, 5, 3]}, {"wait": 5}],
                 [g.block([0, 4, 4], ICE), g.block([2, 4, 10], ICE), g.block([1, 4, 11], AIR),
                  g.block([3, 4, 5], AIR)], power=1, wait=5), [6, 14, 10]))


def count(kind):
    """Marks every slowed `kind` and counts the marks."""
    return [{"command": "kill @e[type=minecraft:marker]"},
            {"command": "execute as @e[type=minecraft:%s] at @s if data entity @s "
                        'active_effects[{id:"minecraft:slowness"}] run summon minecraft:marker' % kind}]


S_.append(S("ice self offensive slows P+1 mobs in range", "ice_self_offensive", "self",
            cast("self", "offensive", [cow([0, 0, 3]), cow([2, 0, 3]), cow([1, 0, 4]), g.mob("pig", [7, 0, 3])],
                 [*count("cow"), {"expect_entity": ["minecraft:marker", "==2"], "radius": 16},
                  fx("amplifier", "m"), fx("duration", "d"), {"expect_value": "$m == 1"},
                  {"expect_value": "$d > 70"}, *g.has_effect("pig", "slowness", False, ns="minecraft")],
                 power=1, potency=1, wait=5), [10, 10]))
S_.append(S("ice tool default: left click slows 200 ticks at amplifier P", "ice_tool_default", "tool",
            cast("tool", None, [cow([1, 0, 5])],
                 [*attack, fx("amplifier", "m"), fx("duration", "d"), {"expect_value": "$m == 1"},
                  {"expect_value": "$d > 150"}], power=1, wait=5)))
S_.append(S("ice tool defensive freezes, snows and slows around the owner", "ice_tool_defensive", "tool",
            cast("tool", "defensive", [*water(8, 6), cow([5, 0, 5]), g.mob("pig", [12, 0, 3]), {"wait": 5}],
                 [g.block([8, 0, 6], ICE), g.block([8, 0, 3], "minecraft:snow"), g.block([11, 0, 3], AIR),
                  fx("amplifier", "m"), fx("duration", "d"), {"expect_value": "$m == 2"},
                  {"expect_value": "$d > 150"}, *g.has_effect("pig", "slowness", False, ns="minecraft")],
                 power=1, potency=1, at=(5, 0, 1), stand=[5, 0, 3], wait=5), [16, 10]))

HURT = [{"command": "damage @e[type=minecraft:cow,limit=1] 2"}]
# invulnerableTime 20, immune above 10: 9 ticks leave 11, and Q+1=2 takes it to 9
S_.append(S("ice melee default shortens the immunity window", "ice_melee_default", "melee",
            cast("melee", None, [cow([1, 0, 4]), {"wait": 5}, *freeze, *HURT, {"command": "tick step 9"},
                                 {"wait": 20}],
                 [*HURT, num("@e[type=minecraft:cow,limit=1]", "Health", "h"), {"expect_value": "$h < 7"},
                  *unfreeze], potency=1, wait=0)))

CONTRACTS = {"spell_fx_ice": {
    "java": ["common/spell/complex/effect/impactEffects/ice/*.java",
             "api/spell/ExtrapolatedMeleeEntityEffect.java:18-44",
             "common/spell/complex/effect/SpellHelper.java:166-204",
             "common/spell/complex/effect/cse/ice/CSE*Ice.java#getCostOfEffect"],
    "notes": "Assumed potion id blood_magic:ice_cloak. ToolOffensiveIce and ToolEnvironmentalIce do not exist. "
             "Quirk kept: ToolDefensiveIce's vertical radius 3P+2 uses power, not potency. Assumes a tick freeze "
             "still lets the player cast (snowball count, launch velocity, immunity window).",
    "for": [g.CASTERS[x] for x in ("melee", "projectile", "self", "tool")],
    "scenarios": S_,
}}
