#!/usr/bin/env python3
"""Writes blood_magic's ritual_fx_two contracts (writer b) from the Java.

Run: python planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py [ritual id ...]
The runes are in fx_two_layouts.py, the effects in fx_two_a.py, fx_two_b.py and fx_two_c.py: each has
RITUALS = {ritual id: {"java", "notes", "start": {...} (see start_scenarios), "effects": [scenario, ...]}}.
"""
import json
import math
import sys
from importlib import import_module
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from fx_two_layouts import LAYOUTS  # noqa: E402

MOD = "blood_magic"
PLAYER = "{player}"  # the test player's name: the LP network is keyed by name
STONE = f"{MOD}:ritual_stone"
MASTER = f"{MOD}:master_ritual_stone"
CRYSTAL = {1: "weak_activation_crystal", 2: "awakened_activation_crystal", 3: "creative_activation_crystal"}
# id: (activation LP, crystal level), AlchemicalWizardry#initRituals and BloodMagicConfiguration#syncConfig.
COST = {
    "ritual_falling_tower": (1000000, 2), "ritual_ballad_of_alchemy": (20000, 1), "ritual_expulsion": (1000000, 1),
    "ritual_supression": (10000, 1), "ritual_zephyr": (25000, 1), "ritual_harvest": (20000, 1),
    "ritual_conduit": (2000000, 2), "ritual_ellipsoid": (25000, 1), "ritual_evaporation": (20000, 1),
    "ritual_spawn_ward": (150000, 1), "ritual_veil_of_evil": (150000, 1), "ritual_full_stomach": (100000, 1),
    "ritual_convocation": (15000000, 2), "ritual_symmetry": (15000000, 2), "ritual_stalling": (15000000, 2),
    "ritual_crafting": (15000, 1), "ritual_phantom_hands": (10000, 1), "ritual_sphere_island": (10000, 2),
}


def attrs(rid):
    """The outline's attributes of this ritual: the text a scenario's covers repeats."""
    data = json.loads((HERE.parent / "blood_magic.features.json").read_text(encoding="utf-8"))
    block = next(b for b in data["blocks"] if b["id"] == "master_ritual_stone")
    return [a for a in block["attributes"] if f" {rid}: " in a]


def attr(rid, start):
    """The one attribute whose text after 'Ln: <rid>: ' starts with `start`."""
    hits = [a for a in attrs(rid) if a.split(f"{rid}: ", 1)[1].startswith(start)]
    assert len(hits) == 1, (rid, start, hits)
    return hits[0]


def sc(rid, name, starts, steps, margin=0, area=None):
    """A scenario covering the attributes that start with each of `starts`; its level is the highest of theirs."""
    full = [attr(rid, s) for s in starts]
    # contract-check reads a covers entry that keeps its "Ln: " as untested
    out = {"name": name, "for": ["master_ritual_stone"], "level": max(int(a[1]) for a in full),
           "covers": [a.split(": ", 1)[1] for a in full]}
    out["area"] = area or size(rid, margin)
    return out | {"steps": steps}


def size(rid, margin=0):
    """[w, d] whose floor holds the layout and `margin` more blocks all round."""
    side = 2 * (radius(rid) + margin) + 4
    return [side, side]


def radius(rid):
    return max(max(abs(c[0]), abs(c[2])) for c in LAYOUTS[rid])


def centre(rid, margin=0, lift=0):
    """The master stone's position: the lowest rune sits on the floor (y 0), `lift` blocks higher if asked."""
    r = radius(rid) + margin
    return [r, lift - min([0] + [c[1] for c in LAYOUTS[rid]]), r]


def at(c, dx=0, dy=0, dz=0):
    return [c[0] + dx, c[1] + dy, c[2] + dz]


def stand(rid, c, blocked=()):
    """A free spot in reach that sees the master stone: on the floor or on a rune; `blocked`: other solid cells."""
    solid = {tuple(at(c, *k[:3])) for k in LAYOUTS[rid]} | {tuple(c)} | {tuple(b) for b in blocked}
    spots = sorted((dx * dx + dz * dz, dy * dy, dx, dy, dz) for dx in range(-3, 4) for dz in range(-3, 4)
                   for dy in range(-c[1], 3) if dx or dz)
    for _, _, dx, dy, dz in spots:
        x, y, z = at(c, dx, dy, dz)
        if (x, y, z) in solid or (x, y + 1, z) in solid or (y > 0 and (x, y - 1, z) not in solid):
            continue
        eye, aim = (x + .5, y + 1.62, z + .5), (c[0] + .5, c[1] + .5, c[2] + .5)
        ray = [tuple(math.floor(e + (a - e) * t / 100) for e, a in zip(eye, aim)) for t in range(101)]
        if next(p for p in ray if p in solid) == tuple(c):
            return [x, y, z]
    raise AssertionError(f"{rid}: nowhere to stand")


def build(rid, c, master_nbt="", omit=None):
    """The whole layout round the master stone at `c`; `master_nbt` e.g. from tanks(); `omit` leaves one rune out."""
    cells = [at(c, *k[:3]) + [f"{STONE}[meta={k[3]}]"] for i, k in enumerate(LAYOUTS[rid]) if i != omit]
    return {"build": cells + [c + [MASTER + master_nbt]]}


def tanks(**amounts):
    """The master stone's reagents as its NBT (TEMasterStone#writeToNBT): tanks(terrae=1000)."""
    return "{reagentTanks:[%s]}" % ",".join(f'{{Reagent:"{k}",amount:{v},capacity:16000}}' for k, v in amounts.items())


def lp_set(n):
    return {"command": f"bloodmagic network set {PLAYER} {n}"}


def lp(name):
    return {"command": f"bloodmagic network get {PLAYER}", "save": {"name": name, "regex": r"(\d+)LP"}}


def crystal(level):
    """The bound crystal of a level in the player's hand."""
    item = f"{MOD}:{CRYSTAL[level]}"
    return [{"give": item, "count": 1}, {"hold": item}, {"command": "bloodmagic bind"}]


def activate(rid, c, amount=None, level=None, nbt="", omit=None, before_use=(), blocked=()):
    """Build, pay in `amount` LP (default: the activation cost and 1,000,000 more), click the master with the crystal.

    Saves the LP as $before (just before the click) and $after (just after). `before_use`: steps that set up the
    effect (chests, items) after the layout stands. The player ends at stand()."""
    cost, need = COST[rid]
    item = f"{MOD}:{CRYSTAL[level or need]}"
    # the effects count world time (worldTime % n), which the harness holds still
    return ([{"command": "tick rate 20"}, {"command": "gamerule advance_time true"}] + crystal(level or need) + [build(rid, c, nbt, omit), {"wait": 2}]
            + list(before_use) + [lp_set(cost + 1000000 if amount is None else amount), {"tp": stand(rid, c, blocked)},
                                  lp("before"), {"use": item, "on": c}, lp("after")])


ACTIVE = r"Active:\s*1b"
IDLE = r"Active:\s*0b"


def start_scenarios(rid, slack=2000, one_shot=False, setup=(), nbt="", blocked=(), margin=0, extra=None):
    """The start attribute: the full layout takes the activation LP (at most `slack` more, for the first ticks of the
    effect), a layout without one rune, a crystal one level too low and one LP too little take none.

    one_shot: the effect switches the stone off at once, so only the LP is checked. setup: steps before the click
    (startRitual conditions). `extra`: checks after the start, on top of these."""
    cost, need = COST[rid]
    c = centre(rid, margin)
    text = "starts from its"
    kw = {"nbt": nbt, "before_use": setup, "blocked": blocked}
    refused = [{"expect_value": "$after == $before"}, {"expect_data": c + [IDLE]}]
    on = [] if one_shot else [{"expect_data": c + [ACTIVE]}]
    out = [sc(rid, f"{rid}: the {len(LAYOUTS[rid])}-stone layout starts for {cost} LP", [text],
              activate(rid, c, **kw) + on + [{"expect_value": f"$before - $after >= {cost}"},
                                             {"expect_value": f"$before - $after <= {cost + slack}"}] + list(extra or []),
              margin),
           sc(rid, f"{rid}: a layout without its last rune does not start", [text],
              activate(rid, c, omit=len(LAYOUTS[rid]) - 1, **kw) + refused, margin),
           sc(rid, f"{rid}: one LP under the cost does not start it", [text],
              activate(rid, c, amount=cost - 1, **kw) + refused, margin)]
    if need > 1:
        out.append(sc(rid, f"{rid}: a weak crystal does not start it", [text],
                      activate(rid, c, level=1, **kw) + refused, margin))
    return out


def by_level(rid, scenarios):
    """contract-check counts a scenario only for attributes of its own level: each keeps the covers of its highest
    level, and an attribute left without one gets a copy, at its level, of the scenario that covers the most."""
    level = {a.split(": ", 1)[1]: int(a[1]) for a in attrs(rid)}
    out = [s | {"covers": [c for c in s["covers"] if level[c] == s["level"]]} for s in scenarios]
    for text, n in level.items():
        if not any(text in s["covers"] for s in out):
            best = max((s for s in scenarios if text in s["covers"]), key=lambda s: len(s["covers"]), default=None)
            if best:
                out.append(best | {"name": f"{best['name']} (level {n})", "level": n,
                                   "covers": [c for c in best["covers"] if level[c] == n]})
    return out


def main():
    want = set(sys.argv[1:])
    done = {}
    for part in ("fx_two_a", "fx_two_b", "fx_two_c"):
        if (HERE / f"{part}.py").exists():
            done |= import_module(part).RITUALS
    for rid, r in done.items():
        if want and rid not in want:
            continue
        data = {"for": ["master_ritual_stone"], "java": r["java"], "notes": r["notes"],
                "scenarios": by_level(rid, start_scenarios(rid, **r.get("start", {})) + r["effects"])}
        covered = {c for s in data["scenarios"] for c in s["covers"]}
        missing = [a[:70] for a in attrs(rid) if a.split(": ", 1)[1] not in covered]
        (HERE / f"{rid}.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print("wrote", rid, len(data["scenarios"]), "scenarios", f"NOT COVERED {missing}" if missing else "")
    print("missing rituals:", sorted(set(COST) - set(done)) or "none")


if __name__ == "__main__":
    main()
