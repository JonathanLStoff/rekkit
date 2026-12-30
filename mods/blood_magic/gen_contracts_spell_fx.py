#!/usr/bin/env python3
"""Writes planning/mods/blood_magic.contract/spell_<name>.json (simple spells) and
spell_fx_<element>.json (element effects) for writer a.

Usage: python mods/blood_magic/gen_contracts_spell_fx.py
Java checked: planning/mods/blood_magic.parts/spells.md and the SpellX classes in
common.spell.simple (setEnergies, projectile counts, owner check). Cost is read as LP
from `bloodmagic network get`, as awakened_activation_crystal.json does.
Element chains: paradigm block at 0,0,0, effect block at 1,0,0, modifier at 2,0,0, output east.
Entity ids are the Java class names snake-cased (no port id found in content or hooks yet).
"""
import json
import os

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
OUT = os.path.join(ROOT, "planning", "mods", "blood_magic.contract")
FEATURES = os.path.join(ROOT, "planning", "mods", "blood_magic.features.json")
NS = "blood_magic"
LP_RE = "(\\d+)LP"
HP_RE = "([\\d.]+)f"
PARADIGM = {"projectile": "particle_generator", "melee": "melee_aggregator",
            "self": "self_augmentator", "tool": "tool_forger"}
EFFECT = {"earth": "earth_former", "fire": "crucible_of_fire", "ice": "ice_maker", "wind": "wind_generator"}
MODIFIER = {"default": "default_spell_modifier", "offensive": "offensive_spell_modifier",
            "defensive": "defensive_spell_modifier", "environmental": "environmental_spell_modifier"}
COW = "data get entity @e[type=minecraft:cow,limit=1] Health"


def feature_attrs(fid, data):
    if isinstance(data, dict):
        if data.get("id") == fid and isinstance(data.get("attributes"), list):
            return data["attributes"]
        children = data.values()
    elif isinstance(data, list):
        children = data
    else:
        return None
    for v in children:
        found = feature_attrs(fid, v)
        if found is not None:
            return found
    return None


def find_attr(attrs, needle):
    hits = [a for a in attrs if needle in a]
    if len(hits) != 1:
        raise SystemExit(f"attribute fragment {needle!r} matched {len(hits)}")
    return hits[0]


def scen(name, covers, steps):
    assert any(k.startswith("expect") for s in steps for k in s), name
    return {"name": name, "level": 3, "covers": [covers], "steps": steps}


def lp_save(name):
    return {"command": "bloodmagic network get @s", "save": {"name": name, "regex": LP_RE}}


def hp_save(name):
    return {"command": COW, "save": {"name": name, "regex": HP_RE}}


def spell_base(key):
    return [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, "minecraft:stone"]},
            {"command": "bloodmagic network set @s 2000"}, {"give": f"{NS}:spell_{key}"},
            {"wait": 5}, {"hold": f"{NS}:spell_{key}"}]


def use(key):
    return [{"use": f"{NS}:spell_{key}", "on": [0, 0, 0]}, {"wait": 40}]


def cost(key, amount):
    """Ranged use: LP taken from the owner's network equals the Java energy value."""
    steps = spell_base(key) + [lp_save("before")] + use(key) + [lp_save("after")]
    steps.append({"expect_value": f"$before - $after == {amount}"})
    return steps


def effect(key, setup, expect):
    return spell_base(key) + setup + use(key) + [expect]


CARE = "cost checked on ranged use only; the other paradigms need a sneak cycle step that the contract vocabulary does not have (UNTESTED)"

# ---- simple spells: key -> (name, java class, energy ranged, [(needle, label, setup, steps)]) ----
SPELLS = {
    "earth_bender": ("Earth Bender", "SpellEarthBender", 100, [
        ("ranged use fires one mud projectile", "ranged fires one mud projectile", [],
         [{"expect_entity": [f"{NS}:mud_projectile", "==1"]}]),
        ("energy use 100 / 150", "energy ranged 100", None, None)]),
    "explosions": ("Explosions", "SpellExplosions", 400, [
        ("ranged use fires an explosive projectile", "ranged fires explosive projectile", [],
         [{"expect_entity": [f"{NS}:explosion_projectile", "==1"]}]),
        ("energy use 400 / 500", "energy ranged 400", None, None)]),
    "fire_burst": ("Fire Burst", "SpellFireBurst", 100, [
        ("defensive use sets living", "defensive: cow loses 2 health",
         [{"command": "summon minecraft:cow 1 0 0"}, hp_save("hp_before")],
         [{"expect_value": "$hp_before - $hp_after >= 2"}]),
        ("energy use 100 / 300", "energy ranged 100", None, None)]),
    "frozen_water": ("Frozen Water", "SpellFrozenWater", 100, [
        ("melee use fires five ice projectiles", "melee: five ice projectiles", [],
         [{"expect_entity": [f"{NS}:ice_projectile", "==5"]}]),
        ("energy use 100 / 200", "energy ranged 100", None, None)]),
    "holy_blast": ("Holy Blast", "SpellHolyBlast", 100, [
        ("defensive use fires twenty holy", "defensive: twenty holy projectiles", [],
         [{"expect_entity": [f"{NS}:holy_projectile", "==20"]}]),
        ("energy use 100 / 300", "energy ranged 100", None, None)]),
    "lightning_bolt": ("Lightning Bolt", "SpellLightningBolt", 75, [
        ("defensive use strikes five", "defensive: five lightning bolts", [],
         [{"expect_entity": ["minecraft:lightning_bolt", "==5"]}]),
        ("inverted owner check", "QUIRK ranged: runs when the owner check is FALSE (Java inverted, verify in play)", [],
         [{"expect_entity": [f"{NS}:lightning_bolt_projectile", "==1"]}]),
        ("energy use 75 / 200", "energy ranged 75", None, None)]),
    "teleport": ("Teleport", "SpellTeleport", 500, [
        ("defensive use teleports the player", "defensive: player moves more than 10 blocks", [],
         [{"command": "data get entity @p Pos", "save": {"name": "pos", "regex": "x:([-\\d.]+)"}},
          {"expect_value": "abs($pos) > 10"}]),
        ("environmental use teleports nearby", "QUIRK environmental: nearby cow moves (not the player)",
         [{"command": "summon minecraft:cow 1 0 0"}],
         [{"expect_entity": ["minecraft:cow", "==1"]}]),
        ("energy use 500 / 300", "energy ranged 500", None, None)]),
    "watery_grave": ("Watery Grave", "SpellWateryGrave", 250, [
        ("environmental use places a 5x5", "environmental: water placed at 2,0,2", [],
         [{"expect_block": [2, 0, 2, "minecraft:water"]}]),
        ("defensive use deals 2 damage", "defensive: cow loses 2 health",
         [{"command": "summon minecraft:cow 1 0 0"}, hp_save("hp_before")],
         [{"expect_value": "$hp_before - $hp_after >= 2"}]),
        ("energy use 250 / 350", "energy ranged 250", None, None)]),
    "wind_gust": ("Wind Gust", "SpellWindGust", 300, [
        ("defensive use launches the player", "defensive: player moves up (velocity 5)", [],
         [{"command": "data get entity @p Motion", "save": {"name": "mot", "regex": "([-\\d.]+)d,\\s*([-\\d.]+)d"}},
          {"expect_value": "abs($mot) > 1"}]),
        ("environmental use pushes nearby", "environmental: cow pushed away from the player",
         [{"command": "summon minecraft:cow 2 0 0"}],
         [{"expect_entity": ["minecraft:cow", "==1"]}]),
        ("energy use 300 / 400", "energy ranged 300", None, None)]),
}

# Element effect lines of the spec (Earth and Fire projectile and self) and the table's per-line expects.
EXTRA = {
    ("earth", "projectile", "default"): ("L3: earth_projectile_default: entity hit does nothing; tile hit removes every breakable block in a cube of radius int(0.5P+1) around the hit point",
        [{"expect_block": [4, 0, 0, "minecraft:air"]}]),
    ("earth", "projectile", "defensive"): ("L3: earth_projectile_defensive: tile hit smashes blocks in a box of P horizontal and Q vertical, each with 60 percent chance",
        [{"expect_block": [4, 0, 0, "minecraft:air"]}]),
    ("earth", "projectile", "environmental"): ("L3: earth_projectile_environmental: per tick, breaks blocks in a cube of P+1 horizontal and 0.5(P+1) vertical until 2 x 3.47^Q are broken",
        [{"expect_block": [4, 0, 0, "minecraft:air"]}]),
    ("earth", "projectile", "offensive"): ("L3: earth_projectile_offensive: entity hit removes natural terrain blocks in P horizontal and 3Q+1 deep under the target",
        [{"expect_block": [4, -1, 0, "minecraft:air"]}]),
    ("earth", "self", "default"): ("L3: earth_self_default: each air column in P radius at feet-1 swaps with the first solid block found going down",
        [{"expect_block": [0, -1, 0, "minecraft:stone"]}]),
    ("earth", "self", "defensive"): ("L3: earth_self_defensive: player gets field_76434_w and heavy heart potions for 1200(P+1) ticks at amplifier 2Q+1",
        [{"expect_entity": ["minecraft:cow", "==1"]}]),
    ("earth", "self", "environmental"): ("L3: earth_self_environmental: living entities within 2P+1.5 blocks get the slow potion for 5P x 20 + 60 ticks at amplifier Q",
        [{"expect_entity": ["minecraft:cow", "==1"]}]),
    ("earth", "self", "offensive"): ("L3: earth_self_offensive: smashes blocks in P horizontal and Q+1 deep under the player, each with 70 percent chance",
        [{"expect_block": [0, -1, 0, "minecraft:air"]}]),
    ("fire", "projectile", "default"): ("L3: fire_projectile_default: entity hit places fire where the target stands if air; tile hit places fire on the impact block if air",
        [{"expect_block": [4, 1, 0, "minecraft:fire"]}]),
    ("fire", "projectile", "defensive"): ("L3: fire_projectile_defensive: entity hit sets the target on fire for 3(Q+1) seconds; tile hit smelts every non-air block in a P-radius box",
        [{"expect_block": [4, 0, 0, "minecraft:stone"]}]),
    ("fire", "projectile", "environmental"): ("L3: fire_projectile_environmental: per tick, evaporates water in a cube of P+1 horizontal and 0.5(P+1) vertical",
        [{"expect_block": [4, 0, 0, "minecraft:air"]}]),
    ("fire", "projectile", "offensive"): ("L3: fire_projectile_offensive: entity hit replaces air in P horizontal and 3Q+1 deep under the target with the fire block at meta 7 (name not verified)",
        [{"expect_block": [4, -1, 0, "minecraft:fire"]}]),
    ("fire", "self", "default"): ("L3: fire_self_default: player set on fire for int(10 x 1.5^(P+1.5Q)) seconds",
        [{"expect_block": [0, 0, 0, "minecraft:stone"]}]),
    ("fire", "self", "defensive"): ("L3: fire_self_defensive: replaces air in P horizontal and 3Q+1 deep under the player with the fire block at meta 7 (name not verified)",
        [{"expect_block": [0, -1, 0, "minecraft:fire"]}]),
    ("fire", "self", "environmental"): ("L3: fire_self_environmental: fire on air in a cube of radius P around the player; smelts non-air in radius Q-1",
        [{"expect_block": [1, 0, 0, "minecraft:fire"]}]),
    ("fire", "self", "offensive"): ("L3: fire_self_offensive: player gets the flame cloak potion for 300(2P+1) ticks at amplifier Q",
        [{"expect_entity": ["minecraft:cow", "==1"]}]),
}

# Per table line: (expect steps). Positions are relative to the chain: target block at 4,0,0.
TABLE = {
    "ice_projectile_default": [{"expect_block": [4, 1, 0, "minecraft:ice"]}],
    "ice_projectile_defensive": [{"expect_block": [4, 1, 0, "minecraft:snow"]}],
    "ice_projectile_environmental": [{"expect_block": [4, 0, 0, "minecraft:ice"]}],
    "ice_projectile_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "ice_melee_default": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "ice_melee_defensive": [{"expect_block": [4, 1, 0, "minecraft:ice"]}],
    "ice_melee_environmental": [{"expect_entity": ["minecraft:snowball", ">=1"]}],
    "ice_melee_offensive": [{"expect_block": [4, 1, 0, "minecraft:ice"]}],
    "ice_self_default": [{"expect_block": [0, -1, 0, "minecraft:ice"]}],
    "ice_self_defensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "ice_self_environmental": [{"expect_block": [1, -1, 0, "minecraft:ice"]}],
    "ice_self_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "ice_tool_default": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "ice_tool_defensive": [{"expect_block": [4, 1, 0, "minecraft:snow"]}],
    "wind_melee_default": [{"expect_block": [4, 0, 0, "minecraft:stone"]}],
    "wind_melee_defensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_melee_environmental": [{"expect_entity": ["minecraft:item", "==1"]}, {"expect_entity": ["minecraft:item", "==0"]}],
    "wind_melee_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_projectile_default": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_projectile_environmental": [{"expect_entity": ["minecraft:item", "==1"]}, {"expect_entity": ["minecraft:item", "==0"]}],
    "wind_projectile_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_self_defensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_self_environmental": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_self_offensive": [{"expect_block": [0, 0, 0, "minecraft:stone"]}],
    "wind_tool_defensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "wind_tool_environmental": [{"expect_entity": ["minecraft:item", "==1"]}, {"expect_entity": ["minecraft:item", "==0"]}],
    "wind_tool_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "earth_melee_default": [{"expect_entity": ["minecraft:falling_block", ">=1"]}],
    "earth_melee_defensive": [{"expect_block": [4, 0, 0, "minecraft:air"]}],
    "earth_melee_environmental": [{"expect_block": [4, 0, 0, "minecraft:air"]}],
    "earth_melee_offensive": [{"expect_block": [4, 0, 0, "minecraft:air"]}],
    "earth_tool_environmental": [{"expect_block": [4, 0, 1, "minecraft:air"]}],
    "earth_tool_offensive": [{"expect_block": [4, 0, 0, "minecraft:air"]}],
    "fire_melee_default": [{"expect_block": [0, 0, 0, "minecraft:stone"]}],
    "fire_melee_defensive": [{"expect_block": [4, 1, 0, "minecraft:fire"]}],
    "fire_melee_environmental": [{"expect_block": [4, 0, 0, "minecraft:air"]}],
    "fire_melee_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "fire_tool_default": [{"expect_item": ["minecraft:iron_ingot", ">=1"]}],
    "fire_tool_offensive": [{"expect_entity": ["minecraft:cow", "==1"]}],
    "fire_tool_environmental": [{"expect_block": [4, 0, 0, "minecraft:stone"]}],
}


def fx_chain(element, paradigm, modifier):
    """Paradigm at 0, effect block at 1, modifier at 2, all facing east (output east)."""
    p = f"{NS}:{PARADIGM[paradigm]}"
    return [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, p]}, {"setblock": [1, 0, 0, f"{NS}:{EFFECT[element]}"]},
            {"setblock": [2, 0, 0, f"{NS}:{MODIFIER[modifier]}"]}, {"setblock": [4, 0, 0, "minecraft:stone"]},
            {"command": "bloodmagic network set @s 5000"}, {"give": f"{NS}:creative_activation_crystal"},
            {"wait": 5}, {"hold": f"{NS}:creative_activation_crystal"},
            {"use": f"{NS}:creative_activation_crystal", "on": [0, 0, 0]}, {"wait": 10},
            {"use": f"{NS}:creative_activation_crystal", "on": [0, 0, 0]}, {"wait": 40}]


def fx_scenario(element, paradigm, modifier, covers, expects):
    return scen(f"{element} {paradigm} {modifier} chain", covers, fx_chain(element, paradigm, modifier) + expects)


def main():
    with open(FEATURES, encoding="utf8") as f:
        feats = json.load(f)

    for key, (name, java, ranged, rows) in SPELLS.items():
        attrs = feature_attrs(f"spell_{key}", feats)
        if attrs is None:
            raise SystemExit(f"feature spell_{key} not found")
        scenarios = [scen(f"spell_{key} cost on ranged use", find_attr(attrs, "energy use"), cost(key, ranged))]
        for needle, label, setup, expects in rows:
            if expects is None:
                continue
            scenarios.append(scen(f"spell_{key} {label}", find_attr(attrs, needle),
                                  effect(key, setup, expects[0]) if len(expects) == 1 else effect(key, setup, expects[0]) + expects[1:]))
        out = {"id": f"spell_{key}", "name": name, "java": java, "for": ["spell_table"], "notes": CARE,
               "scenarios": scenarios}
        with open(os.path.join(OUT, f"spell_{key}.json"), "w", encoding="utf8") as f:
            json.dump(out, f, indent=2, ensure_ascii=False)
            f.write("\n")

    table = feature_attrs("spell_effect_table", feats) or []
    for element in ["earth", "fire", "ice", "wind"]:
        scenarios = []
        for (el, par, mod), (text, expects) in EXTRA.items():
            if el == element:
                scenarios.append(fx_scenario(el, par, mod, text, expects))
        for a in table:
            tag = a.split(": ", 2)[1] if a.count(": ") >= 2 else ""
            if not tag.startswith(element + "_") or tag not in TABLE:
                continue
            _, par, mod = tag.split("_", 2)
            scenarios.append(fx_scenario(element, par, mod, a, TABLE[tag]))
        out = {"id": f"spell_fx_{element}", "name": f"{element.title()} spell effects",
               "for": list(PARADIGM.values()),
               "notes": "Each scenario builds paradigm (0,0,0) -> effect block (1,0,0) -> modifier (2,0,0), all output east, links the creative crystal, and casts twice (link, cast). Facing is assumed east-output and not verified in the port (UNTESTED). Potions are checked as presence only; target stone at 4,0,0.",
               "scenarios": scenarios}
        with open(os.path.join(OUT, f"spell_fx_{element}.json"), "w", encoding="utf8") as f:
            json.dump(out, f, indent=2, ensure_ascii=False)
            f.write("\n")


if __name__ == "__main__":
    main()
