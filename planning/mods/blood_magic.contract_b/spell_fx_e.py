"""Earth spell effect bodies (impactEffects/earth) for spell_fx_earth.json."""
import gen_spell_fx as g

PRE = "earth_"
MELEE = "melee_aggregator"
FAR = (7, 0, 0)  # the chain column, out of every effect's reach
AREA = [12, 12]


def text(start):
    hits = [a for a in (x.split(": ", 1)[1] for x in g.FEATURES["spell_effect_table"]["attributes"])
            if a.startswith(PRE + start + ":")]
    assert hits, start
    return hits[0]


def solid(xs, ys, zs, block):
    return {"build": [[x, y, z, block] for x in xs for y in ys for z in zs]}


def count(a, b, block, n):
    return {"expect_blocks": a + b + [block, n]}


def cost(n):
    return {"expect_value": "$before - $after == %d" % n}


def run(name, covers, paradigm, modifier, pre, checks, lp, stand, power=0, potency=0, look=(0, 0), wait=20,
        for_=None, area=AREA):
    steps = g.linked_cast(paradigm, "earth", modifier, power=power, potency=potency, at=FAR, stand=stand, look=look,
                          pre=pre, wait=wait)
    return g.scenario(name, covers, steps + checks + [cost(lp)], for_ or g.CASTERS[paradigm], area)


def tool(name, covers, modifier, after, lp, power=0, potency=0):
    steps = g.linked_cast("tool", "earth", modifier, power=power, potency=potency, at=FAR, stand=[2, 0, 0])
    return g.scenario(name, covers, steps + [cost(lp)] + after, "tool_forger", AREA)


S = []

# Melee: the centre is the block at eye + look * (3P+2); from [2,0,0] looking south with P=0 it is [2,1,2].
S.append(run(
    "earth melee default: blocks in the air fall, outside the cube stays", [text("melee_default")], "melee", "default",
    [{"build": [[2, 2, 2, "minecraft:stone"], [3, 2, 2, "minecraft:chest"], [5, 2, 2, "minecraft:stone"]]}],
    [g.block([2, 2, 2], "air"), g.block([2, 0, 2], "stone"), g.block([3, 2, 2], "chest"), g.block([5, 2, 2], "stone")],
    781, [2, 0, 0], potency=1))

# Player on a pillar at y 3: centre [2,4,2], depth int(2+0.5+0.5)=3, so y 4..6 swaps with y 1..3.
S.append(run(
    "earth melee defensive: the row of half-width 2 sinks three blocks", [text("melee_defensive")], "melee",
    "defensive",
    [g.put([2, 2, 0], "minecraft:obsidian"), solid(range(0, 6), [4], [2], "minecraft:stone")],
    [count([0, 1, 2], [4, 1, 2], "minecraft:stone", "==5"), count([0, 4, 2], [4, 4, 2], "minecraft:stone", "==0"),
     g.block([5, 4, 2], "stone")],
    14, [2, 3, 0], potency=1))

# P=1: range 5, centre [2,1,5].
S.append(run(
    "earth melee offensive: one step down the stone chain, only inside the cube", [text("melee_offensive")], "melee",
    "offensive",
    [{"build": [[1, 0, 5, "minecraft:stone"], [2, 0, 5, "minecraft:cobblestone"], [3, 0, 5, "minecraft:gravel"],
                [2, 0, 6, "minecraft:oak_planks"], [4, 0, 5, "minecraft:stone"]]}],
    [g.block([1, 0, 5], "cobblestone"), g.block([2, 0, 5], "gravel"), g.block([3, 0, 5], "sand"),
     g.block([2, 0, 6], "oak_planks"), g.block([4, 0, 5], r"minecraft:stone\b")],
    390, [2, 0, 0], power=1, potency=1))

# Tool Environmental: P=1, Q=1 breaks a 3x3 face, 2Q=2 further blocks deep; creative only removes, so survival.
S.append(tool(
    "earth tool environmental: a 3x3x3 hole, breaking costs no LP", [text("tool_environmental")], "environmental",
    [solid(range(0, 5), range(0, 3), range(0, 5), "minecraft:dirt"), {"tp": [2, 3, 2]}, {"look": [0, 90]},
     {"command": "gamemode survival"}, {"wait": 5}, {"break": [2, 2, 2]}, {"wait": 10},
     count([0, 0, 0], [4, 2, 4], "minecraft:dirt", "==48"), g.block([4, 2, 2], "dirt"),
     g.lp("end"), {"expect_value": "$after == $end"}],
    364, power=1, potency=1))

S.append(tool(
    "earth tool offensive: dirt drops are removed, a log still drops", [text("tool_offensive")], "offensive",
    [{"build": [[2, 1, 3, "minecraft:dirt"], [2, 0, 3, "minecraft:obsidian"]]}, {"command": "gamemode survival"},
     {"tp": [2, 0, 0]}, {"look": [0, 3]}, {"wait": 5}, {"break": [2, 1, 3]}, {"wait": 10},
     g.block([2, 1, 3], "air"), {"expect_entity": ["minecraft:item", "==0"], "radius": 8},
     g.put([2, 1, 3], "minecraft:oak_log"), {"tp": [2, 0, 0]}, {"look": [0, 3]}, {"break": [2, 1, 3]}, {"wait": 10},
     {"expect_entity": ["minecraft:item", "==1"], "radius": 8}],
    1000))

# Projectile bodies (no outlined attribute).
WALL = solid(range(1, 6), range(0, 5), [6], "minecraft:stone")
S.append(run(
    "earth projectile default body: the impact removes a cube of radius 1", [], "projectile", "default", [WALL],
    [count([1, 0, 6], [5, 4, 6], "minecraft:stone", "==16")], 270, [3, 0, 0]))
S.append(run(
    "earth projectile defensive body: the impact smashes part of the box to cobblestone", [], "projectile",
    "defensive", [WALL],
    [count([2, 0, 6], [4, 2, 6], "minecraft:cobblestone", ">=1"), g.block([5, 4, 6], "stone")],
    81, [3, 0, 0], power=1, potency=1))
S.append(run(
    "earth projectile environmental body: breaks six blocks in flight, then stops", [], "projectile",
    "environmental", [solid([4], [1], range(2, 12), "minecraft:stone")],
    [count([4, 1, 2], [4, 1, 11], "minecraft:stone", "==4")], 13, [3, 0, 0], potency=1, wait=40, area=[12, 16]))
S.append(run(
    "earth projectile offensive body: removes the ground under the struck mob", [], "projectile", "offensive",
    [solid(range(2, 5), [0], range(5, 8), "minecraft:stone"), g.mob("pig", [3, 1, 6])],
    [count([2, 0, 5], [4, 0, 7], "minecraft:stone", "==0")], 40, [3, 0, 0], power=1))

# Self bodies (no outlined attribute).
S.append(run(
    "earth self default body: the ground rises to the block under the player", [], "self", "default",
    [solid(range(2, 5), [1], range(2, 5), "minecraft:stone"), g.put([3, 3, 3], "minecraft:obsidian")],
    [count([2, 3, 2], [4, 3, 4], "minecraft:stone", "==8"), g.block([2, 1, 2], "air")],
    125, [3, 4, 3], power=1))
S.append(run(
    "earth self defensive body: health boost and heavy heart", [], "self", "defensive", [],
    [g.player_effect("health_boost"), g.player_effect("heavy_heart")], 1125, [3, 0, 3], potency=1))
S.append(run(
    "earth self environmental body: weakness near, none far", [], "self", "environmental",
    [g.mob("pig", [5, 0, 3]), g.mob("cow", [11, 0, 3])],
    g.has_effect("pig", "weakness", True, ns="minecraft") + g.has_effect("cow", "weakness", False, ns="minecraft"),
    3025, [3, 0, 3], power=1, potency=1, wait=2, area=[16, 12]))
S.append(run(
    "earth self offensive body: smashes the ground under the player", [], "self", "offensive",
    [solid(range(2, 5), range(0, 2), range(2, 5), "minecraft:stone"), g.put([6, 1, 3], "minecraft:stone")],
    [count([2, 0, 2], [4, 1, 4], "minecraft:cobblestone", ">=6"), g.block([6, 1, 3], "stone")],
    180, [3, 2, 3], power=1, potency=1))

CONTRACTS = {"spell_fx_earth": {
    "for": ["melee_aggregator", "tool_forger", "particle_generator", "self_augmentator"],
    "java": [
        "common/spell/complex/effect/impactEffects/earth/*.java (all 14 bodies)",
        "api/spell/MeleeSpellCenteredWorldEffect.java:15-20",
        "common/spell/complex/effect/SpellHelper.java:306-354",
        "api/items/ItemSpellMultiTool.java:79-159",
        "common/spell/complex/effect/cse/earth/*.java getCostOfEffect",
    ],
    "notes": "Quirk: the melee centre is truncated toward zero (int cast), so at negative world coordinates it "
             "shifts one block. Range is 3P+2. Tool break effects run only in survival (ItemSpellMultiTool.java:117). "
             "Melee environmental needs a dust registered by another mod (SpellHelper.java:346-349). Assumed ids: "
             "blood_magic:heavy_heart, field_76434_w = health_boost, field_76437_t = weakness. No ToolDefault or "
             "ToolDefensive body exists.",
    "scenarios": S,
    "untested": {
        text("melee_environmental"): "SpellHelper.java:334-343 drops only ores whose name contains an allowed entry; the "
                                     "default (BloodMagicConfiguration.java:131-134) is iron, gold, copper, tin, lead, "
                                     "silver, osmium, so oreRedstone returns null, and no vanilla dustIron/dustGold exists",
    },
}}
