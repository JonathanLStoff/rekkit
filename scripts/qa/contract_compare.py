#!/usr/bin/env python3
"""contract_compare.py MOD [--merge]: the two test writers' contracts against each other (planning/test-plan.md).

Writer A writes planning/mods/<id>.contract/<name>.json, facts and scenarios, writer B the facts alone in
planning/mods/<id>.contract_b/<name>.json, each from the Java and without seeing the other's. Where a fact differs
one of them misread it: the Java decides, and both files are corrected (contract_check.py lists them too, until they are). Wording is not compared. --merge then adds B's
scenarios, and the facts only B gives, to A's file, so every test either of them thought of is run; it refuses while a
fact differs or a file is missing. What simple() names has writer A alone. Exits 1 on any difference, 2 with nothing to compare."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# What a check or the harness reads. The rest (attributes, use, quirks) each writer words alone: 1,000 lines of it hid
# that the two had named different textures for the demon chest.
FACTS = ("shape", "facing", "faces", "gui", "energy", "sprite", "max_stack", "durability", "armor", "toughness", "armor_slot",
         "worn", "held", "attributes_values")
BY_CODE = "drawn by the original's code"


def read(folder):
    return {p.stem: json.loads(p.read_text(encoding="utf-8")) for p in sorted(folder.glob("*.json"))}


def differ(a, b, at=""):
    """The paths where both writers give a fact and not the same one; a list is compared whole, in its order (slots, gauges)."""
    if isinstance(a, dict) and isinstance(b, dict):
        for key in sorted(a.keys() & b.keys()) if at else [k for k in FACTS if k in a and k in b]:
            yield from differ(a[key], b[key], f"{at}.{key}" if at else key)
    elif a != b and BY_CODE not in (a, b) and {json.dumps(a), json.dumps(b)} != {'"full"', "[0, 0, 0, 16, 16, 16]"}:
        yield f"{at}: A says {json.dumps(a)[:80]}, B says {json.dumps(b)[:80]}"


def simple(outline):
    """The ids with no behaviour of their own: the outline says "difficulty": "simple", or gives a block or item nothing above level 1. One writer is enough (.agents/at-scale.md)."""
    return ({e.get("id") for v in outline.values() if isinstance(v, list) for e in v if isinstance(e, dict) and e.get("difficulty") == "simple"}
            | {e.get("id") for kind in ("blocks", "items") for e in outline.get(kind, [])
               if e.get("attributes") and all(str(a).startswith("L1") for a in e["attributes"])})


def unsettled(mod, plan=ROOT / "planning" / "mods"):
    """(name, difference) for every fact the two writers read differently."""
    a, b = read(plan / f"{mod}.contract"), read(plan / f"{mod}.contract_b")
    return [(name, line) for name in sorted(a.keys() & b.keys()) for line in differ(a[name], b[name])]


def main():
    if len(sys.argv) < 2 or sys.argv[1].startswith("-"):
        raise SystemExit(__doc__)
    mod, plan = sys.argv[1], ROOT / "planning" / "mods"
    a, b = read(plan / f"{mod}.contract"), read(plan / f"{mod}.contract_b")
    try:
        outline = json.loads((plan / f"{mod}.features.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        outline = {}
    alone = simple(outline) & (a.keys() - b.keys())
    if not a or not (b or alone == a.keys()):
        print(f"{mod}: {len(a)} contracts by writer A, {len(b)} by writer B: nothing to compare")
        return 2
    problems = [f"{name}: only writer {'B' if name not in a else 'A'} wrote it" for name in sorted((a.keys() ^ b.keys()) - alone)]
    for name in sorted(a.keys() & b.keys()):
        covers = [{c for sc in one[name].get("scenarios", []) for c in [*sc.get("covers", []), *sc.get("proves", [])]} for one in (a, b)]
        only = [f"only {who} tests {', '.join(sorted(x - y))}" for who, x, y in (("A", *covers), ("B", *covers[::-1])) if x - y]
        if only and b[name].get("scenarios"):  # no disagreement: the merge keeps both, but it shows what one writer alone would have missed
            print(f"  note {name}: {'; '.join(only)}")
    problems += [f"{name}: {line}" for name, line in unsettled(mod)]
    print(f"{mod}: {len(a.keys() & b.keys())} contracts compared, {len(problems)} differences the Java has to settle"
          + (f"; {len(alone)} simple ones by writer A alone" if alone else ""))
    for line in problems:
        print("  DIFFERS", line)
    if problems or "--merge" not in sys.argv:
        return 1 if problems else 0
    for name, mine in a.items():
        have = {json.dumps(sc.get("steps")) for sc in mine.get("scenarios", [])}
        extra = [{**sc, "name": f"{sc['name']} [b]"} for sc in b.get(name, {}).get("scenarios", []) if json.dumps(sc.get("steps")) not in have]
        facts = {key: b[name][key] for key in FACTS if key in b.get(name, {}) and key not in mine}
        if extra or facts:
            mine.update(facts)
            mine.setdefault("scenarios", []).extend(extra)
            (plan / f"{mod}.contract" / f"{name}.json").write_text(json.dumps(mine, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
            print(f"  {name}: {len(extra)} of B's scenarios and {len(facts)} facts added")
    return 0


if __name__ == "__main__":
    sys.exit(main())
