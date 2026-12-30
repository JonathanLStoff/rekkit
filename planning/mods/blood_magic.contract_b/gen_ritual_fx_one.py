#!/usr/bin/env python3
"""Writes blood_magic's ritual contracts AW001-AW018 (writer b) from the Java.

Run: python planning/mods/blood_magic.contract_b/gen_ritual_fx_one.py [ritual id ...]
The two "starts from its layout" checks are made here from the outline's layout and costs, which each
part's author held against the Java; the effect scenarios are in ritual_fx_one_{a,b,c}.py, each with
RITUALS = {ritual id: {"java", "notes", "effect": [scenario, ...], optional "untested", "stand", "at"}}.
"""
import importlib
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD = "blood_magic"
MASTER = f"{MOD}:master_ritual_stone"
STONE = f"{MOD}:ritual_stone"
OUTLINE = json.loads((HERE.parent / f"{MOD}.features.json").read_text(encoding="utf-8"))
FEATURES = {f["id"]: f for f in OUTLINE["features"]}
BLOCK_ATTRS = next(b for b in OUTLINE["blocks"] if b["id"] == "master_ritual_stone")["attributes"]


def attrs(rid):
    """The master stone's two attributes of this ritual, without their level: [layout, effect]."""
    return [a.split(": ", 1)[1] for a in BLOCK_ATTRS if a.split(": ", 2)[1] == rid]


def radius(rid):
    return max(max(abs(x), abs(z)) for x, _, z, _ in FEATURES[rid]["layout"])


def spot(rid, y=0, reach=0):
    """Where the master stone goes so that everything within `reach` of it lies on the floor (x, z >= -2)."""
    c = max(radius(rid), reach) - 2
    return [max(c, 0), y, max(c, 0)]


def area(rid, reach=0):
    """The plot size for that spot: the floor runs from -2 to size - 3."""
    side = 2 * max(radius(rid), reach, 2) + 2
    return [max(side, 6), max(side, 6)]


def lp_set(n):
    return {"command": f"bloodmagic network set {{player}} {n}"}


def lp(name):
    return {"command": "bloodmagic network get {player}", "save": {"name": name, "regex": r"(\d+)LP"}}


def master(reagents=None):
    """The master stone's block, its tanks holding reagents {registry name: amount}."""
    if not reagents:
        return MASTER
    tanks = ",".join('{Reagent:"%s",amount:%d,capacity:16000}' % kv for kv in reagents.items())
    return MASTER + "{reagentTanks:[%s]}" % tanks


def layout(rid, at, reagents=None, omit=None):
    """The ritual's stones round the master stone at `at`; `omit` leaves out that component (an index)."""
    cells = [[at[0] + x, at[1] + y, at[2] + z, f"{STONE}[meta={t}]"]
             for i, (x, y, z, t) in enumerate(FEATURES[rid]["layout"]) if i != omit]
    return {"build": cells + [at + [master(reagents)]]}


def activate(rid, at, amount, stand, reagents=None, crystal=None, omit=None):
    """Build it, bind a crystal of the ritual's tier, set the owner's LP, click. Saves $before and $after."""
    crystal = crystal or ("weak_activation_crystal" if FEATURES[rid]["crystal"] == 1
                          else "awakened_activation_crystal")
    item = f"{MOD}:{crystal}"
    # the effects are gated on the world's day time, which the harness holds still
    return [{"command": "tick rate 20"}, {"command": "gamerule advance_time true"}, layout(rid, at, reagents, omit), {"wait": 2},
            {"give": item, "count": 1}, {"hold": item}, {"command": "bloodmagic bind"},
            lp_set(amount), lp("before"), {"tp": stand}, {"use": item, "on": at}, {"wait": 2}, lp("after")]


def active(at, on=True):
    return {"expect_data": at + [r"Active:\s*%db" % on]}


def effect(rid, name, steps, reach=0, for_=(), **more):
    """A level 3 scenario of the ritual's effect attribute."""
    return {"name": f"{rid}: {name}", "for": ["master_ritual_stone", *for_], "level": 3,
            "covers": [attrs(rid)[1]], "area": area(rid, reach), "steps": steps, **more}


def starts(rid, part):
    f = FEATURES[rid]
    cost = f["activation_lp"]
    at = part.get("at") or spot(rid, max(0, -min(y for _, y, _, _ in f["layout"])))
    stand = part.get("stand") or [at[0], at[1] + 1, at[2] - 2]

    def sc(name, checks, **kw):
        amount = kw.pop("amount", cost)
        return {"name": f"{rid}: {name}", "for": ["master_ritual_stone"], "level": 2, "covers": [attrs(rid)[0]],
                "area": area(rid), "steps": activate(rid, at, amount, stand, **kw) + checks}

    refused = [active(at, False), {"expect_value": "$before == $after"}]
    out = [sc(f"starts for exactly {cost} LP", [active(at), {"expect_value": "$before == %d" % cost},
                                               {"expect_value": "$after == 0"}]),
           sc("one LP short is refused", refused, amount=cost - 1),
           sc("one stone missing is refused", refused, omit=len(f["layout"]) - 1)]
    if f["crystal"] > 1:
        out.append(sc("a weak crystal is refused", refused, crystal="weak_activation_crystal"))
    return out


def one_check(steps):
    """expect_value knows arithmetic and one comparison: a check joined by "and" or "&&" becomes several."""
    for st in steps:
        if "expect_value" in st:
            for c in st["expect_value"].replace("&&", " and ").split(" and "):
                yield {**st, "expect_value": c.strip()}
        else:
            yield st


def main(only):
    seen = set()
    for name in "abc":
        if not (HERE / f"ritual_fx_one_{name}.py").exists():
            continue
        for rid, part in importlib.import_module(f"ritual_fx_one_{name}").RITUALS.items():
            assert rid not in seen, f"{rid} is in two parts"
            seen.add(rid)
            if only and rid not in only:
                continue
            f = FEATURES[rid]
            assert part["effect"] or part.get("untested"), rid
            data = {"id": rid, "name": f["name"], "for": ["master_ritual_stone"], "java": part["java"],
                    "key": f["key"], "crystal": f["crystal"], "activation_lp": f["activation_lp"],
                    "refresh_lp": f["refresh_lp"], "layout": f["layout"], "notes": part["notes"],
                    "attributes": f["attributes"], "scenarios": starts(rid, part) + part["effect"]}
            for scenario in data["scenarios"]:
                scenario["steps"] = list(one_check(scenario["steps"]))
            if part.get("untested"):
                data["untested"] = part["untested"]
            (HERE / f"{rid}.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n",
                                              encoding="utf-8", newline="\n")
            print(rid, len(data["scenarios"]), "scenarios")


if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
    sys.modules["gen_ritual_fx_one"] = sys.modules["__main__"]  # the parts import this module by its name
    main(sys.argv[1:])
