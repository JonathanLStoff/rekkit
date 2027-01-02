#!/usr/bin/env python3
"""Writes the missile group's contract files (writer b) from the merged features file.

Attribute lines are read at run time from planning/mods/icbm.features.json. A covers entry
names one line by a part of its text (line() fails unless exactly one line matches), and only
for a scenario whose steps check it. Run from anywhere.
"""
import json
import pathlib

OUT = pathlib.Path(__file__).resolve().parent
FEATURES = OUT.parent / "rustbm.features.json"
SPRITE = "rustbm/textures/items.png#32"
LAUNCHER = "rustbm:rocket_launcher"
TAG_MISSILE = "minecraft:item_display,tag=icbm_missile"
SECTIONS = ("entities", "items", "features", "blocks", "multiblocks")

# (meta, kind)
KINDS = ["condensed", "shrapnel", "incendiary", "chemical", "anvil", "repulsive",
         "attractive", "fragmentation", "contagious", "sonic", "breaching", "rejuvenation",
         "thermobaric", "nuclear", "emp", "exothermic", "endothermic", "anti_gravitational",
         "ender", "hypersonic", "antimatter", "red_matter"]
SPECIALS = [("anti_ballistic_missile", 1, "Anti ballistic missile"),
            ("cluster_missile", 2, "Cluster missile"),
            ("nuclear_cluster_missile", 3, "Nuclear cluster missile"),
            ("homing_missile", 4, "Homing missile")]
ENTITIES = [("missile", "Missile", "rustbm/zhapin/daodan/EDaoDan.java"),
            ("fragment", "Fragment", "rustbm/zhapin/ESuiPian.java"),
            ("flying_block", "Flying block", "rustbm/zhapin/EFeiBlock.java"),
            ("light_beam", "Light beam", "rustbm/zhapin/EGuang.java")]


def feat(item_id):
    data = json.loads(FEATURES.read_text(encoding="utf-8"))
    for sec in SECTIONS:
        v = data.get(sec)
        if isinstance(v, dict) and item_id in v:
            return v[item_id]["attributes"]
        if isinstance(v, list):
            for e in v:
                if isinstance(e, dict) and e.get("id") == item_id:
                    return e["attributes"]
    raise SystemExit("no features entry for " + item_id)


def line(attrs, needle):
    hits = [a for a in attrs if needle in a]
    assert len(hits) == 1, (needle, hits)
    return hits[0]


def charged(item, joules):
    return [{"give": LAUNCHER + "[custom_data={joules:%d}]" % joules, "count": 1},
            {"give": item, "count": 1},
            {"hold": LAUNCHER},
            {"use_item": True},
            {"wait": 40}]


def fires(item):
    return charged(item, 100000) + [{"expect_entity": [TAG_MISSILE, "==1"], "radius": 120},
                                    {"expect_item": [item, "==0"]}]


def refused(item, joules=100000):
    return charged(item, joules) + [{"expect_entity": [TAG_MISSILE, "==0"], "radius": 120},
                                    {"expect_item": [item, "==1"]}]


def scenario(name, for_, covers, steps):
    return {"name": name, "for": for_, "level": 2, "covers": covers, "steps": steps}


def kind(meta, kind_name):
    iid = kind_name + "_missile"
    attrs = feat(iid)
    item = "rustbm:" + iid
    if meta < 13:
        sc = [scenario(iid + ": a charged launcher fires it", [iid, "rocket_launcher"],
                       [line(attrs, "L2: fired by the hand-held")], fires(item))]
    else:
        sc = [scenario(iid + ": a charged launcher does not fire it", [iid, "rocket_launcher"],
                       [line(attrs, "L2: not fired by the hand-held")], refused(item))]
    return {"id": iid, "name": kind_name.replace("_", " ").capitalize() + " missile",
            "java": "rustbm/zhapin/daodan/ItDaoDan.java (meta %d)" % meta, "sprite": SPRITE,
            "max_stack": 1, "durability": None,
            "use": ("right-click with the hand-held rocket launcher: launches a %s missile" % kind_name) if meta < 13 else
            "right-click does nothing: launched by platforms and cruise launchers only",
            "attributes": attrs, "scenarios": sc}


def special(iid, meta, name):
    attrs = feat(iid)
    item = "rustbm:" + iid
    return {"id": iid, "name": name, "java": "rustbm/zhapin/daodan/ItTeBieDaoDan.java (meta %d)" % meta,
            "sprite": SPRITE, "max_stack": 1, "durability": None,
            "use": "not fired by the hand-held launcher; see attributes", "attributes": attrs,
            "scenarios": [scenario(iid + ": a charged launcher does not fire it", [iid, "rocket_launcher"],
                                   [line(attrs, "does not fire specials")], refused(item))]}


def module():
    attrs = feat("missile_module")
    return {"id": "missile_module", "name": "Missile module",
            "java": "rustbm/zhapin/daodan/ItTeBieDaoDan.java (meta 0)", "sprite": SPRITE, "max_stack": 1,
            "durability": None, "use": "ingredient only; no use", "attributes": attrs, "scenarios": []}


def launcher():
    attrs = feat("rocket_launcher")
    charge = line(attrs, "L5: energy in the item NBT")
    return {"id": "rocket_launcher", "name": "Rocket launcher", "java": "rustbm/zhapin/dianqi/ItFaSheQi.java",
            "use": "right-click fires the first kind 0..12 missile in the inventory for 5000.0 J",
            "energy": "IC2 electric item, max joules not read", "attributes": attrs,
            "scenarios": [
                scenario("rocket_launcher: 5000 J fires the first missile", ["rocket_launcher", "condensed_missile"],
                         [charge], fires("rustbm:condensed_missile")),
                scenario("rocket_launcher: 4999 J does not fire", ["rocket_launcher", "condensed_missile"],
                         [charge], refused("rustbm:condensed_missile", 4999)),
            ]}


def entity(eid, name, java):
    return {"id": eid, "name": name, "java": java, "kind": "entity", "attributes": feat(eid), "scenarios": []}


def main():
    files = [kind(meta, name) for meta, name in enumerate(KINDS)]
    files += [special(*s) for s in SPECIALS]
    files.append(module())
    files.append(launcher())
    files += [entity(*e) for e in ENTITIES]
    n_attr = n_cov = n_scen = 0
    for f in files:
        covered = {c for s in f["scenarios"] for c in s["covers"]}
        assert covered <= set(f["attributes"]), f["id"]
        n_attr += len(f["attributes"])
        n_cov += len(covered)
        n_scen += len(f["scenarios"])
        (OUT / (f["id"] + ".json")).write_text(json.dumps(f, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"files {len(files)} attributes {n_attr} covered {n_cov} scenarios {n_scen}")


if __name__ == "__main__":
    main()
