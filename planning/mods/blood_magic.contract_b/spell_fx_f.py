"""Fire spell effect bodies (impactEffects/fire) for spell_fx_fire.json."""
import gen_spell_fx as g

PRE = "fire_"
FAR = (8, 0, 0)  # the chain column, out of every effect's reach
AREA = [12, 14]
MARK = {"command": "kill @e[type=minecraft:marker]"}


def text(start):
    hits = [a for a in (x.split(": ", 1)[1] for x in g.FEATURES["spell_effect_table"]["attributes"])
            if a.startswith(PRE + start + ":")]
    assert hits, start
    return hits[0]


def solid(xs, ys, zs, block):
    return {"build": [[x, y, z, block] for x in xs for y in ys for z in zs]}


def cup(x, z):
    """A water source at y 1 held by stone below and on four sides."""
    return {"build": [[x, 0, z, "minecraft:stone"], [x - 1, 1, z, "minecraft:stone"], [x + 1, 1, z, "minecraft:stone"],
                      [x, 1, z - 1, "minecraft:stone"], [x, 1, z + 1, "minecraft:stone"], [x, 1, z, "minecraft:water"]]}


def count(a, b, block, n):
    return {"expect_blocks": a + b + [block, n]}


def cost(n):
    return {"expect_value": "$before - $after == %d" % n}


def clear(xs, ys, zs):
    """Removes fire, lava and the rig so nothing spreads to other plots."""
    return [solid(xs, ys, zs, "minecraft:air"), {"command": "kill @e[type=!minecraft:player,distance=..24]"}]


CLEAN = clear(range(0, 8), range(0, 4), range(0, 12))


def run(name, covers, paradigm, modifier, pre, checks, lp, stand, power=0, potency=0, look=(0, 0), wait=20,
        area=AREA):
    steps = g.linked_cast(paradigm, "fire", modifier, power=power, potency=potency, at=FAR, stand=stand, look=look,
                          pre=pre, wait=wait)
    return g.scenario(name, covers, steps + checks + [cost(lp)] + CLEAN, g.CASTERS[paradigm], area)


def tool(name, covers, modifier, after, lp, power=0, potency=0):
    steps = g.linked_cast("tool", "fire", modifier, power=power, potency=potency, at=FAR, stand=[2, 0, 0])
    return g.scenario(name, covers, steps + [cost(lp)] + after + CLEAN, "tool_forger", AREA)


def burn(kind, name):
    return g.entity_num(kind, "Fire", name)


S = []

# Melee entity box: eye + look, half-size 2.5 + 0.3Q; at most Q+1 living targets.
S.append(run(
    "fire melee default: two of three mobs in reach burn for six seconds, the far one does not",
    [text("melee_default")], "melee", "default",
    [g.mob("pig", [2, 0, 2]), g.mob("cow", [3, 0, 3]), g.mob("sheep", [4, 0, 2]), g.mob("chicken", [3, 0, 10])],
    [burn("pig", "a"), burn("cow", "b"), burn("sheep", "c"), burn("chicken", "d"),
     {"expect_value": "$a + $b + $c >= 150"}, {"expect_value": "$a + $b + $c <= 250"}, {"expect_value": "$d <= 0"}],
    247, [3, 0, 0], power=1, potency=1, wait=10))

# P=1: width 2 (Q=1), length 8, one block ahead; the fire that stays is the floor layer.
S.append(run(
    "fire melee defensive: a strip of fire five wide and eight long ahead of the player", [text("melee_defensive")],
    "melee", "defensive", [],
    [count([1, 0, 1], [5, 0, 8], "minecraft:fire", ">=36"), count([0, 0, 0], [0, 0, 9], "minecraft:fire", "==0"),
     count([6, 0, 0], [6, 0, 9], "minecraft:fire", "==0"), count([1, 0, 9], [5, 0, 9], "minecraft:fire", "==0")],
    300, [3, 0, 0], power=1, potency=1, wait=2))

# P=1: range 5, centre [2,1,5]; Q=1: cube of radius 1.
S.append(run(
    "fire melee environmental: the water cube at the hit point evaporates, water outside stays",
    [text("melee_environmental")], "melee", "environmental",
    [solid(range(0, 5), range(0, 3), range(3, 8), "minecraft:stone"),
     solid(range(1, 4), range(0, 3), range(4, 7), "minecraft:water"), cup(6, 5)],
    [count([1, 0, 4], [3, 2, 6], "minecraft:water", "==0"), count([6, 1, 5], [6, 1, 5], "minecraft:water", "==1"),
     g.block([0, 1, 5], "stone")],
    488, [2, 0, 0], power=1, potency=1))

S.append(run(
    "fire melee offensive: one mob gets the fire fuse for six seconds at amplifier 1", [text("melee_offensive")],
    "melee", "offensive", [g.mob("pig", [3, 0, 2]), g.mob("cow", [3, 0, 10])],
    g.has_effect("pig", "fire_fuse", True) + g.has_effect("cow", "fire_fuse", False)
    + [g.entity_num("pig", "active_effects[0].duration", "d"), g.entity_num("pig", "active_effects[0].amplifier", "amp"),
       {"expect_value": "$d <= 120"}, {"expect_value": "$d >= 80"}, {"expect_value": "$amp == 1"}],
    2000, [3, 0, 0], power=1, potency=1, wait=2))

BREAK = [{"command": "gamemode survival"}, {"tp": [2, 0, 0]}, {"look": [0, 3]}, {"wait": 5}]
MARK_ITEM = 'execute at @e[type=minecraft:item,nbt={Item:{id:"minecraft:%s"}}] run summon minecraft:marker'


def drop(item, n):
    return [MARK, {"command": MARK_ITEM % item}, {"expect_entity": ["minecraft:marker", n], "radius": 12}]


S.append(tool(
    "fire tool default: sand drops as glass, dirt stays dirt", [text("tool_default")], "default",
    [{"build": [[2, 0, 3, "minecraft:obsidian"], [2, 1, 3, "minecraft:sand"]]}] + BREAK
    + [{"break": [2, 1, 3]}, {"wait": 5}] + drop("glass", "==1") + drop("sand", "==0")
    + [{"command": "kill @e[type=minecraft:item]"}, g.put([2, 1, 3], "minecraft:dirt"), {"break": [2, 1, 3]},
       {"wait": 5}] + drop("dirt", "==1"),
    1000))

S.append(tool(
    "fire tool offensive: a left click sets the mob on fire for seven seconds", [text("tool_offensive")], "offensive",
    [g.mob("cow", [2, 0, 2]), g.mob("pig", [6, 0, 6]), {"tp": [2, 0, 0]}, {"look": [0, 20]}, {"wait": 5},
     {"attack": "minecraft:cow"}, {"wait": 5}, burn("cow", "a"), burn("pig", "b"),
     {"expect_value": "$a >= 100"}, {"expect_value": "$a <= 140"}, {"expect_value": "$b <= 0"}],
    1300, power=1))

# Q=5: chance 1.1, every listed block changes. The cube is centred one block behind the broken sand:
# x 1..3, y 0..2, z 3..5 = 27 cells, less the broken one and one dirt = 25 blocks at 225 LP each.
S.append(tool(
    "fire tool environmental: stone, cobblestone and gravel around the dug block turn to lava",
    [text("tool_environmental")], "environmental",
    [solid(range(1, 4), range(0, 3), range(3, 6), "minecraft:stone"),
     {"build": [[2, 1, 3, "minecraft:sand"], [1, 0, 3, "minecraft:gravel"], [3, 0, 3, "minecraft:cobblestone"],
                [3, 2, 5, "minecraft:dirt"], [5, 1, 4, "minecraft:stone"]]}] + BREAK
    + [{"break": [2, 1, 3]}, {"wait": 5}, count([1, 0, 3], [3, 2, 5], "minecraft:lava", "==25"),
       g.block([3, 2, 5], "dirt"), g.block([5, 1, 4], "stone"), g.lp("end"),
       {"expect_value": "$after - $end == 5625"}],
    0, power=1, potency=5))

# Projectile bodies (no outlined attribute).
WALL = solid(range(1, 6), range(0, 5), [6], "minecraft:cobblestone")
S.append(run(
    "fire projectile default body: fire where the struck mob stands", [], "projectile", "default",
    [g.put([3, 0, 6], "minecraft:stone"), g.mob("pig", [3, 1, 6])],
    [g.block([3, 1, 6], "fire")], 93, [3, 0, 0], power=1, potency=1, wait=10))
S.append(run(
    "fire projectile defensive body: the impact smelts a 3x3 of cobblestone", [], "projectile", "defensive", [WALL],
    [count([1, 0, 6], [5, 4, 6], "minecraft:stone", "==9"), g.block([5, 4, 6], "cobblestone")],
    100, [3, 0, 0], power=1))
S.append(run(
    "fire projectile environmental body: water passed in flight evaporates", [], "projectile", "environmental",
    [cup(5, 5), cup(0, 9)],
    [count([5, 1, 5], [5, 1, 5], "minecraft:water", "==0"), count([0, 1, 9], [0, 1, 9], "minecraft:water", "==1")],
    112, [3, 0, 0], power=1))
S.append(run(
    "fire projectile offensive body: flowing lava around the block under the struck mob", [], "projectile",
    "offensive", [g.put([3, 0, 6], "minecraft:stone"), g.mob("pig", [3, 1, 6])],
    [count([2, 0, 5], [4, 0, 7], "minecraft:lava", "==8")], 52, [3, 0, 0], power=1, wait=10))

# Self bodies (no outlined attribute).
S.append(run(
    "fire self default body: the player burns for fifteen seconds", [], "self", "default",
    [{"command": "gamemode survival"}],
    [{"data": {"entity": "@p", "path": "Fire"}, "save": "f"}, {"expect_value": "$f >= 250"},
     {"expect_value": "$f <= 300"}, {"command": "gamemode creative"}],
    150, [3, 0, 3], power=1, wait=5))
S.append(run(
    "fire self defensive body: flowing lava around the block under the player", [], "self", "defensive",
    [g.put([3, 1, 3], "minecraft:obsidian")],
    [count([2, 1, 2], [4, 1, 4], "minecraft:lava", "==8")], 75, [3, 2, 3], power=1, wait=5))
S.append(run(
    "fire self environmental body: fire around the player, the floor under him smelted", [], "self", "environmental",
    [solid(range(2, 5), [0], range(2, 5), "minecraft:cobblestone")],
    [count([2, 0, 2], [4, 0, 4], "minecraft:stone", "==9"), count([2, 1, 2], [4, 1, 4], "minecraft:fire", ">=7")],
    60, [3, 1, 3], power=1, potency=2, wait=2))
S.append(run(
    "fire self offensive body: the flame cloak", [], "self", "offensive", [],
    [g.player_effect("flame_cloak")], 3600, [3, 0, 3], power=1, potency=1, wait=5))

CONTRACTS = {"spell_fx_fire": {
    "for": ["melee_aggregator", "tool_forger", "particle_generator", "self_augmentator"],
    "java": [
        "common/spell/complex/effect/impactEffects/fire/*.java (all 15 bodies)",
        "api/spell/ExtrapolatedMeleeEntityEffect.java:28-44",
        "common/spell/complex/effect/SpellHelper.java:76-86,166-172,321-326",
        "api/items/ItemSpellMultiTool.java:70-159",
        "common/spell/complex/effect/cse/fire/*.java getCostOfEffect",
    ],
    "notes": "Quirks: ProjectileDefaultFire's tile hit tests the struck block for air, so it never places fire; "
             "MeleeEnvironmentalFire's cost uses power twice and ignores potency; the melee centre is truncated "
             "toward zero. Tool break effects run only in survival (ItemSpellMultiTool.java:117). The cube of "
             "ToolEnvironmentalFire is offset away from the struck face in x/z and turns stone, cobblestone and "
             "gravel into lava. Assumed ids: blood_magic:fire_fuse, blood_magic:flame_cloak; field_150480_ab = "
             "minecraft:fire, field_150356_k meta 7 = lava[level=7]. No ToolDefensive body exists.",
    "scenarios": S,
}}
