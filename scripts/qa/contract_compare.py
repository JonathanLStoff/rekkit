#!/usr/bin/env python3
"""contract_compare.py MOD [--merge]: the two test writers' contracts against each other (planning/test-plan.md).

Writer A writes planning/mods/<id>.contract/<name>.json, writer B planning/mods/<id>.contract_b/<name>.json, each
from the Java and without seeing the other's. Where they differ one of them misread it: the Java decides, and both
files are corrected. --merge then adds B's scenarios to A's file, so every test either of them thought of is run;
it refuses while a fact differs or a file is missing. An outline entry with "difficulty": "simple" has writer A alone. Exits 1 on any difference, 2 with nothing to compare."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SAME = {"scenarios", "java", "name", "notes"}  # worded by each writer: no fact in them


def read(folder):
    return {p.stem: json.loads(p.read_text(encoding="utf-8")) for p in sorted(folder.glob("*.json"))}


def differ(a, b, at=""):
    """The paths where two values differ; a list is compared whole, in its order (slots, gauges)."""
    if isinstance(a, dict) and isinstance(b, dict):
        for key in sorted(a.keys() | b.keys()):
            if at or key not in SAME:
                where = f"{at}.{key}" if at else key
                if key not in a or key not in b:
                    yield f"{where}: only {'B' if key not in a else 'A'} says ({json.dumps(b.get(key, a.get(key)))[:80]})"
                else:
                    yield from differ(a[key], b[key], where)
    elif a != b:
        yield f"{at}: A says {json.dumps(a)[:80]}, B says {json.dumps(b)[:80]}"


def simple(plan, mod):
    """The ids the outline calls simple (no behaviour of their own): one writer is enough (.agents/at-scale.md)."""
    try:
        outline = json.loads((plan / f"{mod}.features.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return set()
    return {e.get("id") for v in outline.values() if isinstance(v, list) for e in v
            if isinstance(e, dict) and e.get("difficulty") == "simple"}


def main():
    if len(sys.argv) < 2 or sys.argv[1].startswith("-"):
        raise SystemExit(__doc__)
    mod, plan = sys.argv[1], ROOT / "planning" / "mods"
    a, b = read(plan / f"{mod}.contract"), read(plan / f"{mod}.contract_b")
    alone = simple(plan, mod) & (a.keys() - b.keys())
    if not a or not (b or alone == a.keys()):
        print(f"{mod}: {len(a)} contracts by writer A, {len(b)} by writer B: nothing to compare")
        return 2
    problems = [f"{name}: only writer {'B' if name not in a else 'A'} wrote it" for name in sorted((a.keys() ^ b.keys()) - alone)]
    for name in sorted(a.keys() & b.keys()):
        problems += [f"{name}: {line}" for line in differ(a[name], b[name])]
        covers = [{c for sc in one[name].get("scenarios", []) for c in [*sc.get("covers", []), *sc.get("proves", [])]} for one in (a, b)]
        only = [f"only {who} tests {', '.join(sorted(x - y))}" for who, x, y in (("A", *covers), ("B", *covers[::-1])) if x - y]
        if only:  # no disagreement: the merge keeps both, but it shows what one writer alone would have missed
            print(f"  note {name}: {'; '.join(only)}")
    print(f"{mod}: {len(a.keys() & b.keys())} contracts compared, {len(problems)} differences the Java has to settle"
          + (f"; {len(alone)} simple ones by writer A alone" if alone else ""))
    for line in problems:
        print("  DIFFERS", line)
    if problems or "--merge" not in sys.argv:
        return 1 if problems else 0
    for name, mine in a.items():
        have = {json.dumps(sc.get("steps")) for sc in mine.get("scenarios", [])}
        extra = [{**sc, "name": f"{sc['name']} [b]"} for sc in b.get(name, {}).get("scenarios", []) if json.dumps(sc.get("steps")) not in have]
        if extra:
            mine.setdefault("scenarios", []).extend(extra)
            (plan / f"{mod}.contract" / f"{name}.json").write_text(json.dumps(mine, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
            print(f"  {name}: {len(extra)} of B's scenarios added")
    return 0


if __name__ == "__main__":
    sys.exit(main())
