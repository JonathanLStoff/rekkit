"""Wind impact bodies (impactEffects/wind)."""
import gen_spell_fx as g

HH = "heavy_heart"  # assumed potion id
STILL = '{PersistenceRequired:1b,attributes:[{id:"minecraft:movement_speed",base:0.0}]}'  # AI on so velocity moves it
ITEM = '{Item:{id:"minecraft:diamond",count:1},PickupDelay:32767}'


def A(key):
    hits = [a.split(": ", 1)[1] for a in g.FEATURES["spell_effect_table"]["attributes"]
            if a.split(": ", 2)[1] == key]
    assert len(hits) == 1, key
    return hits[0]


def S(name, key, paradigm, steps, area=None):
    return g.scenario(name, [A(key)], steps, g.CASTERS[paradigm], area)


def cow(at):
    return g.mob("cow", at, STILL)


def item(at):
    return {"summon": "minecraft:item", "at": at, "nbt": ITEM}


def num(path, name, at):
    """An NBT number of the cow nearest the spot `at`."""
    return {"data": {"entity": "@e[type=minecraft:cow,limit=1,sort=nearest]", "path": path}, "save": name}


def cast(paradigm, mod=None, setup=(), after=(), wait=30, **kw):
    """Chain and crystal, `setup` just before the cast, `after` behind it."""
    kw.setdefault("stand", [1, 0, 3])
    steps = g.linked_cast(paradigm, "wind", mod, wait=wait, **kw)
    i = steps.index(g.lp("before"))
    return steps[:i] + list(setup) + steps[i:] + list(after)


def move(paradigm, mod, check, axis=2, at=(1, 0, 4), setup=(), after=(), wait=30, **kw):
    """One still cow, its Pos[axis] before and after the cast."""
    path = f"Pos[{axis}]"
    return cast(paradigm, mod, [cow(list(at)), {"wait": 5}, num(path, "a", at), *setup],
                [num(path, "b", at), {"expect_value": check}, *after], wait, **kw)


def effect_twice(paradigm, hit, stand_z):
    """P=1 gives 300 ticks; Q=1 (second chain, far to the side) gives nothing."""
    first = cast(paradigm, "offensive", [cow([1, 0, stand_z])], [*hit, *g.has_effect("cow", HH, True),
                 num("active_effects[0].duration", "d", None), {"expect_value": "$d > 200"}], power=1)
    second = cast(paradigm, "offensive", [{"command": "kill @e[type=minecraft:cow]"}, cow([9, 0, stand_z])],
                  [*hit, *g.has_effect("cow", HH, False), {"expect_value": "$before >= $after"}],
                  potency=1, at=(9, 0, 1), stand=[9, 0, 3])
    return first + [{"command": "clear {player}"}] + second


attack = [{"attack": "minecraft:cow"}, {"wait": 3}]
items_far = [item([1, 0, 9]), item([1, 0, 14])]
S_ = []
S_.append(S("wind melee default pulls the living target, not the item", "wind_melee_default", "melee",
            cast("melee", None, [cow([1, 0, 4]), {"summon": "minecraft:item", "at": [2, 1, 4],
                 "nbt": ITEM[:-1] + ",NoGravity:1b}"}, {"wait": 5}, num("Pos[2]", "a", None),
                 {"data": {"entity": "@e[type=minecraft:item,limit=1]", "path": "Pos[2]"}, "save": "i"}],
                 [num("Pos[2]", "b", None),
                  {"data": {"entity": "@e[type=minecraft:item,limit=1]", "path": "Pos[2]"}, "save": "j"},
                  {"expect_value": "$a - $b > 1.2"}, {"expect_value": "abs($i - $j) < 0.3"}], power=1),
            [8, 10]))
S_.append(S("wind melee defensive lifts the target", "wind_melee_defensive", "melee",
            move("melee", "defensive", "$b - $a > 2.5", axis=1, power=1, wait=8)))
S_.append(S("wind melee offensive throws the target far", "wind_melee_offensive", "melee",
            move("melee", "offensive", "$b - $a > 8", power=1, wait=50), [8, 34]))
S_.append(S("wind melee environmental collects items in 8", "wind_melee_environmental", "melee",
            cast("melee", "environmental", [item([1, 0, 9]), item([1, 0, 16]), {"wait": 5}],
                 [{"expect_item": ["minecraft:diamond", "==1"]},
                  {"expect_entity": ["minecraft:item", "==1"], "radius": 30}], potency=1), [6, 20]))
S_.append(S("wind projectile default hands on its velocity", "wind_projectile_default", "projectile",
            move("projectile", None, "$b - $a > 1", at=(1, 0, 9), look=(0, 5), wait=40), [8, 30]))
S_.append(S("wind projectile environmental collects beside its path", "wind_projectile_environmental",
            "projectile",
            cast("projectile", "environmental", [item([8, 0, 8]), item([0, 0, 8]), {"wait": 5}],
                 [{"expect_item": ["minecraft:diamond", "==1"]},
                  {"expect_entity": ["minecraft:item", "==1"], "radius": 30}],
                 power=2, potency=1, at=(5, 0, 0), stand=[5, 0, 2], wait=40), [12, 30]))
S_.append(S("wind projectile offensive: 300 ticks at P1, nothing at Q1", "wind_projectile_offensive",
            "projectile", effect_twice("projectile", [{"wait": 10}], 8), [14, 30]))
S_.append(S("wind self default extinguishes", "wind_self_default", "self",
            cast("self", None, [{"command": "gamemode survival"}, g.put([3, 0, 4], "minecraft:fire"),
                 {"tp": [3, 0, 4]}, {"wait": 10}, {"tp": [1, 0, 3]},
                 g.put([3, 0, 4], "minecraft:air"), {"data": {"entity": "@p", "path": "Fire"}, "save": "f"},
                 {"expect_value": "$f > 0"}],
                 [{"data": {"entity": "@p", "path": "Fire"}, "save": "e"}, {"expect_value": "$e <= 0"}],
                 wait=2), [8, 8]))


def fall(mod, look=(0, 0)):
    """Cast while falling from 30: the whole fall would kill (20 health)."""
    steps = cast("self", mod, [{"command": "gamemode survival"}], look=look, wait=100)
    i = steps.index({"use_item": 0.2})
    return steps[:i] + [{"tp": [1, 30, 4]}, {"wait": 18}] + steps[i:] + [
        g.player_num("health", "h"), {"expect_value": "$h > 0"}]


S_.append(S("wind self default cancels a fall", "wind_self_default", "self", fall(None), [8, 10, 40]))
S_.append(S("wind self defensive slows mobs in 3, amplifier Q", "wind_self_defensive", "self",
            cast("self", "defensive", [g.mob("cow", [1, 0, 6]), g.mob("pig", [9, 0, 3])],
                 [*g.has_effect("cow", HH, True), num("active_effects[0].amplifier", "m", None),
                  num("active_effects[0].duration", "d", None), {"expect_value": "$m == 1"},
                  {"expect_value": "$d > 100"}, *g.has_effect("pig", HH, False)],
                 power=1, potency=1), [14, 12]))
S_.append(S("wind self environmental pushes mobs away", "wind_self_environmental", "self",
            move("self", "environmental", "$b - $a > 3", at=(1, 0, 6), power=1, potency=1, wait=50,
                 setup=[g.mob("pig", [10, 0, 3]),
                        {"data": {"entity": "@e[type=minecraft:pig,limit=1]", "path": "Pos[0]"}, "save": "p"}],
                 after=[{"data": {"entity": "@e[type=minecraft:pig,limit=1]", "path": "Pos[0]"}, "save": "q"},
                        {"expect_value": "abs($p - $q) < 0.3"}]), [14, 36]))
S_.append(S("wind self offensive launches along the look", "wind_self_offensive", "self",
            cast("self", "offensive", [g.player_num("position.2", "a")],
                 [g.player_num("position.2", "b"), {"expect_value": "$b - $a > 13"}],
                 power=2, look=(0, -45), wait=80), [8, 40, 30]))
S_.append(S("wind self offensive zeroes fall distance", "wind_self_offensive", "self",
            fall("offensive", (0, -90)), [8, 10, 45]))
S_.append(S("wind tool defensive knocks the target far", "wind_tool_defensive", "tool",
            move("tool", "defensive", "$b - $a > 4", at=(1, 0, 5), after=[], power=2, potency=1, wait=5)
            [:-2] + attack + [{"wait": 40}, num("Pos[2]", "b", None), {"expect_value": "$b - $a > 4"}], [8, 30]))
S_.append(S("wind tool environmental collects around the broken block", "wind_tool_environmental", "tool",
            cast("tool", "environmental", [g.put([1, 0, 5], "minecraft:dirt"), item([4, 0, 5]),
                 item([10, 0, 5])],
                 [{"break": [1, 0, 5]}, {"wait": 10}, {"expect_item": ["minecraft:diamond", "==1"]},
                  {"expect_entity": ["minecraft:item", ">=1"], "radius": 20}], power=2), [14, 10]))
S_.append(S("wind tool offensive: 300 ticks at P1, nothing at Q1", "wind_tool_offensive", "tool",
            effect_twice("tool", attack, 5), [14, 12]))

CONTRACTS = {"spell_fx_wind": {
    "java": ["common/spell/complex/effect/impactEffects/wind/*.java",
             "api/spell/ExtrapolatedMeleeEntityEffect.java:18-44",
             "api/spell/MeleeSpellCenteredWorldEffect.java:15-21",
             "common/spell/complex/effect/cse/wind/CSE*Wind.java#getCostOfEffect"],
    "notes": "Assumed potion id blood_magic:heavy_heart. Quirks kept: heavy heart duration "
             "100*(2P+1)*(1/(Q+1)) is 0 when Q>=1, so a nonzero amplifier is never seen there; melee and self "
             "pushes divide by sqrt(distance); melee has no reach (box 1 block ahead, one target; the item "
             "sweep centres on the player's eye block). ToolOffensive's returned int has no observed caller.",
    "for": [g.CASTERS[x] for x in ("melee", "projectile", "self", "tool")],
    "scenarios": S_,
}}
