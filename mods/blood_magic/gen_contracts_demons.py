#!/usr/bin/env python3
"""Writes planning/mods/blood_magic.contract/<id>.json for the demon-side ids (writer a).

Usage: python mods/blood_magic/gen_contracts_demons.py
Attributes come from planning/mods/blood_magic.features.json. A scenario's covers are
fragments of attribute text; the generator fails unless each fragment matches exactly
one attribute and all of a scenario's covers share one level (the scenario's level).
Mob health is the untamed value the Java constructors give (outline text).
"""
import json
import os
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
OUT = os.path.join(ROOT, "planning", "mods", "blood_magic.contract")
FEAT = os.path.join(ROOT, "planning", "mods", "blood_magic.features.json")
NS = "blood_magic"
AW = "AlchemicalWizardry:"
STONE = "minecraft:stone"

FEATURES = json.load(open(FEAT, encoding="utf-8"))
OUTLINE = {}
for group in ("blocks", "items", "entities"):
    for e in FEATURES.get(group, []):
        OUTLINE[e["id"]] = e

# Untamed max health from the Java constructors (outline "health" text, first number).
HP = {"fallen_angel": 50, "lower_guardian": 30, "bile_demon": 200, "winged_fire_demon": 200,
      "small_earth_golem": 10, "ice_demon": 30, "boulder_fist": 50, "shade": 100,
      "minor_demon_grunt": 200, "air_elemental": 100, "water_elemental": 100, "earth_elemental": 100,
      "fire_elemental": 100, "shade_elemental": 100, "holy_elemental": 100}
for g in ("fire", "wind", "ice", "earth", "guardian", "guardian_wind", "guardian_fire",
          "guardian_ice", "guardian_earth"):
    HP[f"minor_demon_grunt_{g}"] = 200

BLOCKS = ["arcane_pedestal", "arcane_plinth", "demon_portal", "demon_chest"]
ITEMS = ["demon_crystal"]
ENTITIES = ["fallen_angel", "lower_guardian", "bile_demon", "winged_fire_demon", "small_earth_golem",
            "ice_demon", "boulder_fist", "shade", "minor_demon_grunt", "air_elemental", "water_elemental",
            "earth_elemental", "fire_elemental", "shade_elemental", "holy_elemental",
            "minor_demon_grunt_fire", "minor_demon_grunt_wind", "minor_demon_grunt_ice",
            "minor_demon_grunt_earth", "minor_demon_grunt_guardian", "minor_demon_grunt_guardian_wind",
            "minor_demon_grunt_guardian_fire", "minor_demon_grunt_guardian_ice",
            "minor_demon_grunt_guardian_earth", "energy_blast_projectile", "fire_projectile",
            "ice_projectile", "explosion_projectile", "holy_projectile", "wind_gust_projectile",
            "lightning_bolt_projectile", "water_projectile", "mud_projectile", "teleport_projectile",
            "energy_bazooka_main", "energy_bazooka_secondary", "blood_light_projectile", "meteor"]


def level_of(text):
    return int(text.split(":")[0].lstrip("L"))


def find(eid, frag):
    hits = [a for a in OUTLINE[eid]["attributes"] if frag in a]
    if len(hits) != 1:
        sys.exit(f"{eid}: fragment {frag!r} matches {len(hits)} attributes")
    return hits[0]


def sc(eid, name, covers, steps):
    full = [find(eid, c) for c in covers]
    levels = {level_of(a) for a in full}
    if len(levels) != 1:
        sys.exit(f"{eid}: scenario {name!r} mixes levels {levels}")
    return {"name": name, "level": levels.pop(), "covers": full, "steps": steps}


def rid(i):
    return f"{NS}:{i}"


def pedestal(bid, name, java, shape, top):
    r = rid(bid)
    return {"kind": "block", "id": bid, "name": name, "java": java, "shape": shape, "facing": "none",
            "faces": {"top": AW + top, "side": AW + "BloodSocket", "bottom": AW + "BloodSocket"},
            "gui": None, "energy": None, "attributes": OUTLINE[bid]["attributes"],
            "scenarios": [
                sc(bid, "holds one item: use places it, empty hand gives it back", ["holds one item"], [
                    {"setblock": [0, 0, 0, r]}, {"give": STONE, "count": 2},
                    {"use": STONE, "on": [0, 0, 0]},
                    {"expect_container": [0, 0, 0, STONE, "==1"]},
                    {"interact": [0, 0, 0]}, {"expect_item": [STONE, "==2"]}]),
                sc(bid, "its item drops when broken", ["item drops when broken"], [
                    {"setblock": [0, 0, 0, r]}, {"insert": [0, 0, 0, STONE, 1]},
                    {"break": [0, 0, 0]}, {"tp": [0, 1, 0]}, {"wait": 40},
                    {"expect_item": [STONE, ">=1"]}])]}


def entity_entry(eid):
    o = OUTLINE[eid]
    r = rid(eid)
    attrs = o["attributes"]
    scen = []
    if any("spawns as" in a for a in attrs) or any("registered only" in a for a in attrs):
        frag = "spawns as" if any("spawns as" in a for a in attrs) else "registered only"
        hp = HP[eid]
        scen.append(sc(eid, f"{eid} spawns with its untamed health", [frag], [
            {"summon": r, "at": [2, 0, 0], "nbt": "{NoAI:1b}"}, {"wait": 20},
            {"expect_entity": [r, ">=1"], "radius": 4},
            {"data": {"entity": f"@e[type={r},limit=1]", "path": "Health"}, "save": "h"},
            {"expect_value": f"$h == {hp}"}]))
    elif any("flies and hits" in a for a in attrs):
        scen.append(sc(eid, f"{eid} flies out of a summon", ["flies and hits"], [
            {"summon": r, "at": [2, 0, 0]}, {"wait": 2},
            {"expect_entity": [r, ">=1"], "radius": 4}]))
    if any("attacks players in aggro range" in a for a in attrs):
        scen.append(sc(eid, f"{eid} hurts a player in aggro range", ["attacks players in aggro range"], [
            {"data": {"entity": "@p", "path": "Health"}, "save": "hp0"},
            {"summon": r, "at": [3, 0, 0]}, {"wait": 200},
            {"data": {"entity": "@p", "path": "Health"}, "save": "hp1"},
            {"expect_value": "$hp1 < $hp0"}]))
    out = {"kind": "entity", "id": eid, "name": o["name"], "java": o["java"],
           "attributes": attrs, "scenarios": scen}
    if eid in HP:
        out["attributes_values"] = {"minecraft:max_health": HP[eid]}
    return out


def build():
    entries = {
        "arcane_pedestal": pedestal("arcane_pedestal", "Arcane Pedestal",
                                    OUTLINE["arcane_pedestal"]["java"], [3, 0, 3, 13, 9.6, 13], "ArcanePedestal"),
        "arcane_plinth": pedestal("arcane_plinth", "Arcane Plinth",
                                  OUTLINE["arcane_plinth"]["java"], [1, 0, 1, 15, 14, 15], "ArcanePlinth"),
    }
    r = rid("demon_portal")
    entries["demon_portal"] = {
        "kind": "block", "id": "demon_portal", "name": "Demon Portal", "java": OUTLINE["demon_portal"]["java"],
        "shape": "full", "facing": "none", "faces": {"all": AW + "DemonPortal"}, "gui": None, "energy": None,
        "attributes": OUTLINE["demon_portal"]["attributes"],
        "scenarios": [sc("demon_portal", "demon portal survives a player break", ["very hard to break"], [
            {"setblock": [0, 0, 0, r]}, {"break": [0, 0, 0]}, {"wait": 40},
            {"expect_block": [0, 0, 0, r]}])]}
    r = rid("demon_chest")
    slots = [[8 + 18 * c, 18 + 18 * row] for row in range(3) for c in range(9)]
    entries["demon_chest"] = {
        "kind": "block", "id": "demon_chest", "name": "Demon's Chest", "java": OUTLINE["demon_chest"]["java"],
        "shape": [1, 0, 1, 15, 14, 15], "facing": "horizontal", "faces": {"all": "minecraft:block/oak_planks"},
        "gui": {"size": [176, 222], "title": "Demon's Chest", "slots": slots}, "energy": None,
        "attributes": OUTLINE["demon_chest"]["attributes"],
        "scenarios": [sc("demon_chest", "demon chest holds items like a chest", ["opens like BlockChest"], [
            {"setblock": [0, 0, 0, r]}, {"insert": [0, 0, 0, STONE, 1]},
            {"expect_container": [0, 0, 0, STONE, ">=1"]}])]}
    entries["demon_crystal"] = {
        "kind": "item", "id": "demon_crystal", "name": "Demon Crystal", "java": "DemonPlacer",
        "sprite": AW + "DemonPlacer", "max_stack": 1, "durability": None,
        "use": "right-click a block: places a demon (not mine)",
        "attributes": OUTLINE["demon_crystal"]["attributes"],
        "scenarios": [
            sc("demon_crystal", "demon_crystal max stack is 1", ["max stack 1"], [
                {"give": rid("demon_crystal"), "count": 2}, {"wait": 5},
                {"expect_slot": [0, rid("demon_crystal"), "==1"]}]),
            sc("demon_crystal", "demon_crystal is in the inventory with its placer sprite", ["sprite DemonPlacer"], [
                {"give": rid("demon_crystal"), "count": 1}, {"wait": 5},
                {"expect_item": [rid("demon_crystal"), "==1"]}]),
            sc("demon_crystal", "demon_crystal placement uses the crystal up", ["places a demon"], [
                {"setblock": [0, 0, 0, STONE]}, {"give": rid("demon_crystal"), "count": 1}, {"wait": 5},
                {"use": rid("demon_crystal"), "on": [0, 0, 0]}, {"wait": 20},
                {"expect_item": [rid("demon_crystal"), "==0"]}])]}
    for eid in ENTITIES:
        entries[eid] = entity_entry(eid)
    return entries


def main():
    entries = build()
    wanted = BLOCKS + ITEMS + ENTITIES
    missing = [i for i in wanted if i not in entries]
    if missing:
        sys.exit(f"no entry for {missing}")
    os.makedirs(OUT, exist_ok=True)
    for eid in wanted:
        with open(os.path.join(OUT, f"{eid}.json"), "w", encoding="utf-8") as f:
            json.dump(entries[eid], f, indent=2, ensure_ascii=False)
            f.write("\n")
    print(f"wrote {len(wanted)} contracts to {OUT}")


if __name__ == "__main__":
    main()
