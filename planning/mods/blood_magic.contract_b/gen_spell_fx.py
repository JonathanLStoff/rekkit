#!/usr/bin/env python3
"""Writes blood_magic's spell contracts (writer b): nine spell_<name>.json and spell_fx_{ice,wind,earth,fire}.json.

Run: python planning/mods/blood_magic.contract_b/gen_spell_fx.py [name ...]
Data is in spell_fx_{a..f}.py, each with
CONTRACTS = {file name: {"java", "notes", "for": [block ids], "scenarios": [...], optional "untested": {covers: why}}}.
Use `import gen_spell_fx as g`. A scenario is g.scenario(name, [covers], steps, for_=block id).
"""
# Scenario facts (planning/harness.md):
# - Positions [dx,dy,dz] from the patch; y 0 stands on the floor. Floor x, z from -2 to area-3 (area default [6,6],
#   [w,d,h] for tall). Player starts at [0,0,-1.5], creative, empty inventory, no effects, time frozen at day.
# - tp/summon add 0.5 to x and z themselves: give whole-block coordinates.
# - use (on a block) and interact CLEAR the inventory unless "keep": true. use takes the item given/held before.
# - use_item seconds = right-click in the air. look [yaw,pitch]: yaw 0 = +z (south), 90 = -x, pitch -90 = up.
# - expect_blocks never counts air (use expect_block). expect_value: arithmetic and ONE comparison.
# - Numbers: "data" step on {"entity": "@e[type=..,limit=1]", "path": "Motion[1]"} with "save"; {"state": "health"}.
# - "execute if items entity @e.." says "No entity was found" or "Test failed".
# - Patches keep leftovers around them: effects reaching far need their reach cleared/killed first.
# - Set "tick rate 20" before counting ticks; "wait" overruns (tick freeze / tick step N for an exact moment).
# - /kill and /tp do nothing to a mod's non-living entity: wait for projectiles to finish.
# - Summon mobs with NoAI. Hurt-the-player scenarios need gamemode survival (and no natural regeneration).
# - A commandline the game cannot read fails the run. A scenario must fail when the effect does nothing.
import importlib
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD = "blood_magic"
OUTLINE = json.loads((HERE.parent / f"{MOD}.features.json").read_text(encoding="utf-8"))
FEATURES = {f["id"]: f for f in OUTLINE["features"]}
BLOCKS = {b["id"]: [a.split(": ", 1)[1] for a in b["attributes"]] for b in OUTLINE["blocks"]}

# ---- Java tables
# AlchemicalWizardry.java:1434-1442 (trigger in the altar); each Spell*.java ctor setEnergies (ranged, melee, def, env)
SPELLS = {
    "spell_fire_burst": ("minecraft:flint_and_steel", (100, 300, 400, 100)),
    "spell_frozen_water": ("minecraft:ice", (100, 200, 150, 100)),
    "spell_explosions": ("minecraft:tnt", (400, 500, 1900, 1500)),
    "spell_holy_blast": (f"{MOD}:apprentice_blood_orb", (100, 300, 500, 400)),
    "spell_wind_gust": ("minecraft:ghast_tear", (300, 400, 300, 500)),
    "spell_lightning_bolt": ("minecraft:glowstone_dust", (75, 200, 700, 700)),
    "spell_watery_grave": ("minecraft:water_bucket", (250, 350, 500, 750)),
    "spell_earth_bender": ("minecraft:obsidian", (100, 150, 350, 200)),
    "spell_teleport": ("minecraft:ender_pearl", (500, 300, 500, 1000)),
}
PARADIGMS = ("ranged", "melee", "defensive", "environmental")
# TEHomHeart.java:104-123: skull types 0, 1, 2, 4 above the table (3, the player head, casts nothing)
SKULLS = {"ranged": "minecraft:skeleton_skull", "melee": "minecraft:wither_skeleton_skull",
          "defensive": "minecraft:zombie_head", "environmental": "minecraft:creeper_head"}
BLANK = f"{MOD}:unbound_crystal"  # the original's BlankSpell
CRYSTAL = f"{MOD}:complex_spell_crystal"
CASTERS = {"projectile": "particle_generator", "self": "self_augmentator",
           "melee": "melee_aggregator", "tool": "tool_forger"}
ELEMENTS = {"fire": "crucible_of_fire", "ice": "ice_maker", "wind": "wind_generator", "earth": "earth_former"}
MODIFIERS = ("default", "offensive", "defensive", "environmental")


# ---- step idioms
def p(at, x=0, y=0, z=0):
    """The position `at` moved by x, y, z."""
    return [at[0] + x, at[1] + y, at[2] + z]


def put(at, block):
    """setblock step."""
    return {"setblock": at + [block]}


def block(at, regex):
    """Block state check (the only way to check for air)."""
    return {"expect_block": at + [regex]}


def lp_set(n):
    """Sets the player's soul network."""
    return {"command": f"bloodmagic network set {{player}} {n}"}


def lp(name):
    """Saves the player's LP as $name."""
    return {"command": "bloodmagic network get {player}", "save": {"name": name, "regex": r"(\d+)LP"}}


def mob(kind, at, nbt="{NoAI:1b,PersistenceRequired:1b}"):
    """Summons a still vanilla mob."""
    return {"summon": "minecraft:" + kind, "at": at, "nbt": nbt}


def has_effect(kind, effect, yes, ns=MOD):
    """Steps: the nearest mob of `kind` has (or lacks) the potion `ns:effect` (ids assumed unless checked)."""
    return [{"command": "kill @e[type=minecraft:marker]"},
            {"command": 'execute as @e[type=minecraft:%s,limit=1,sort=nearest] at @s if data entity @s '
                        'active_effects[{id:"%s:%s"}] run summon minecraft:marker' % (kind, ns, effect)},
            {"expect_entity": ["minecraft:marker", "==1" if yes else "==0"], "radius": 16}]


def player_effect(regex):
    """The player has an effect matching `regex`."""
    return {"expect_effect": regex}


def entity_num(kind, path, name):
    """Saves a number of the entity's NBT (Pos[0], Motion[1], Health, Fire) as $name."""
    return {"data": {"entity": f"@e[type=minecraft:{kind},limit=1,sort=nearest]", "path": path}, "save": name}


def player_num(path, name):
    """Saves a value of the player's state reply (position.0, position.1, health, on_ground) as $name."""
    return {"state": path, "save": name}


def box(reach, y=0):
    """(at, area): a spot for the rig and a plot so that everything within `reach` of it is on the floor."""
    c = max(reach - 2, 0)
    side = max(2 * max(reach, 2) + 2, 6)
    return [c, y, c], [side, side]


def scenario(name, covers, steps, for_, area=None, level=3):
    """A scenario dict; `covers` are attribute texts without "L3: ", `for_` a block id."""
    out = {"name": name, "for": [for_], "level": level, "covers": list(covers), "steps": steps}
    if area:
        out["area"] = area
    return out


def attr(spell, contains):
    """The spell_table attribute of `spell` containing the text, as `covers` wants it."""
    hits = [a for a in BLOCKS["spell_table"] if a.startswith(spell + ": ") and contains in a]
    assert len(hits) == 1, (spell, contains, hits)
    return hits[0]


# ---- simple spells: spell table
def rig(spell, paradigm, at=(1, 0, 1)):
    """Steps: table at `at`, altar west of it holding the trigger item (put by hand), the paradigm's skull above.

    TEHomHeart.java:56-101 looks at the altars west, east, north, south in that order; paradigm None = no skull."""
    at = list(at)
    altar = p(at, x=-1)
    steps = [put(at, f"{MOD}:spell_table"), put(altar, f"{MOD}:blood_altar")]
    if paradigm:
        steps.append(put(p(at, y=1), SKULLS[paradigm]))
    return steps + [{"wait": 2}, {"use": SPELLS[spell][0], "on": altar}, {"wait": 2}]


def bind_blank(at):
    """Steps: a blank spell in hand stores the table's position (BlockHomHeart.java:53-74)."""
    return [{"give": BLANK}, {"hold": BLANK}, {"use": BLANK, "on": list(at), "keep": True}, {"wait": 2}]


def cast(wait=2):
    """Steps: right-click the held spell item in the air, not sneaking; the look must miss every block."""
    return [{"use_item": 0.2}, {"wait": wait}]


def simple_cast(spell, paradigm, at=(1, 0, 1), stand=None, look=(0, 0), lp_amount=10000, pre=(), wait=2):
    """Steps: pre, rig, bind, set LP, stand (default 2 south of the table), look, save $before, cast, save $after.

    Creative: $before - $after == 2 * cost (BlankSpell.java:62-63 charges twice). Survival: the spell's own method
    usually charges a third time (e.g. SpellFireBurst.java:24-26; check the method you test)."""
    at = list(at)
    return ([{"command": "tick rate 20"}] + list(pre) + rig(spell, paradigm, at) + bind_blank(at)
            + [lp_set(lp_amount), {"tp": list(stand or p(at, z=2))}, {"look": list(look)}, lp("before")]
            + cast(wait) + [lp("after")])


def energy_scenarios(spell, area=None, **kw):
    """One scenario per paradigm (creative, costs twice the Java's number) plus short LP in survival.

    Short LP is NOT refused (SoulNetworkHandler.java:109-126): the spell casts, LP stays, the player loses
    ceil(cost/100) health per charge."""
    text = attr(spell, "energy use")
    costs = SPELLS[spell][1]
    out = [scenario(f"{spell}: {n} costs {c} LP, charged twice", [text],
                    simple_cast(spell, n, **kw) + [{"expect_value": "$before - $after == %d" % (2 * c)}],
                    "spell_table", area)
           for n, c in zip(PARADIGMS, costs)]
    i = 1 if spell == "spell_lightning_bolt" else 0  # its ranged and melee owner checks are inverted
    cost = costs[i]
    hurt = 1 if cost < 100 else (cost + 99) // 100
    pre = [{"command": "gamemode survival"}, {"command": "gamerule natural_health_regeneration false"}]
    steps = simple_cast(spell, PARADIGMS[i], lp_amount=cost - 1, pre=pre, **kw)
    steps.insert(steps.index(lp("before")), player_num("health", "h0"))
    steps += [player_num("health", "h1"), {"expect_value": "$before == $after"},
              {"expect_value": "$h0 - $h1 >= %d" % (2 * hurt)}]
    out.append(scenario(f"{spell}: short LP is paid in health", [text], steps, "spell_table", area))
    return out


# ---- linked spells: paradigm column
def chain(paradigm, element=None, modifier=None, power=0, potency=0, cost=0, at=(1, 0, 1)):
    """[[x, y, z, block], ...] bottom to top: paradigm, element, modifier, then enhancement blocks, one per level.

    All stand in one column with input down, output up (TEOrientable.java:11-12, TESpellBlock.java:21-37).
    Enhancements are the demonic tier (limit 5): power=empowerer, potency=augmentor, cost=dampener."""
    names = [CASTERS[paradigm]]
    if element:
        names.append(ELEMENTS[element])
    if modifier:
        assert modifier in MODIFIERS
        names.append(f"{modifier}_spell_modifier")
    names += (["demonic_spell_empowerer"] * power + ["demonic_spell_augmentor"] * potency
              + ["demonic_spell_dampener"] * cost)
    return [p(at, y=i) + [f"{MOD}:{n}{{inputFace:0,outputFace:1}}"] for i, n in enumerate(names)]


def bind_crystal(at):
    """Steps: a Complex Spell Crystal in hand stores the paradigm block's position (BlockSpellParadigm.java:40-52)."""
    return [{"give": CRYSTAL}, {"hold": CRYSTAL}, {"use": CRYSTAL, "on": list(at), "keep": True}, {"wait": 2}]


def linked_cast(paradigm, element=None, modifier=None, power=0, potency=0, cost=0, at=(1, 0, 1), stand=None,
                look=(0, 0), lp_amount=100000, pre=(), wait=2):
    """Steps: pre, build the chain, bind the crystal, set LP, stand, look, save $before, cast, save $after.

    Short LP is not refused either: the cast goes through and the player is hurt once."""
    at = list(at)
    return ([{"command": "tick rate 20"}] + list(pre)
            + [{"build": chain(paradigm, element, modifier, power, potency, cost, at)}, {"wait": 2}]
            + bind_crystal(at)
            + [lp_set(lp_amount), {"tp": list(stand or p(at, z=2))}, {"look": list(look)}, lp("before")]
            + cast(wait) + [lp("after")])


# ---- writing
def contract(name, part):
    """The JSON of one file, after checking that every covers text exists and every attribute is accounted for."""
    if name.startswith("spell_fx_"):
        element = name[len("spell_fx_"):]
        title = f"Spell effects: {element}"
        raw = [a for a in FEATURES["spell_effect_table"]["attributes"] if a.split(": ", 1)[1].startswith(element + "_")]
        mine = [a.split(": ", 1)[1] for a in raw]
        assert element in ELEMENTS and mine, name
    else:
        assert name in SPELLS, name
        title, raw = FEATURES[name]["name"], FEATURES[name]["attributes"]
        mine = [f"{name}: {a.split(': ', 1)[1]}" for a in raw]
    covered = set()
    for s in part["scenarios"]:
        for text in s["covers"]:
            assert any(text in BLOCKS[b.split(":")[-1]] for b in s["for"]), (name, s["name"], text)
            covered.add(text)
    untested = part.get("untested", {})
    missing = [a for a in mine if a not in covered and a not in untested]
    assert not missing, (name, "neither covered nor untested", missing)
    assert set(untested) <= set(mine), (name, "unknown untested", set(untested) - set(mine))
    names = [s["name"] for s in part["scenarios"]]
    assert len(names) == len(set(names)), (name, "duplicate scenario names")
    data = {"id": name, "name": title, "for": part["for"], "java": part["java"], "notes": part["notes"],
            "attributes": raw, "scenarios": part["scenarios"]}
    if untested:
        data["untested"] = untested
    return data


def main(only):
    seen = set()
    for letter in "abcdef":
        if not (HERE / f"spell_fx_{letter}.py").exists():
            continue
        for name, part in importlib.import_module(f"spell_fx_{letter}").CONTRACTS.items():
            assert name not in seen, f"{name} is in two parts"
            seen.add(name)
            if only and name not in only:
                continue
            data = contract(name, part)
            (HERE / f"{name}.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n",
                                               encoding="utf-8", newline="\n")
            print(name, len(data["scenarios"]), "scenarios")


if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
    sys.modules["gen_spell_fx"] = sys.modules["__main__"]  # the parts import this module by its name
    sys.dont_write_bytecode = True
    main(sys.argv[1:])
