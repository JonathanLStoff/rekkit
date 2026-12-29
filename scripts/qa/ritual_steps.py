"""Prints the JSON setblock steps for a blood_magic ritual: the master ritual stone at 0,0,0 and its
rune stones, read from the layout tables in mods/blood_magic/src/ritual/*.rs.

Layout forms read: `const NAME: &[Rune] = &[...]`, `const NAME: [Rune; N] = [...]`, `runes![(x, y, z, K), ...]`,
`Rune { offset, kind }` structs, a `const X = { let mut runes = BASE; ... runes[i].kind = K; runes }` override of
another table, and `static NAME: LazyLock<Vec<Rune>>` built with the helpers parallel, corners and offsets
(late.rs, as RitualEffect#addParallelRunes, addCornerRunes and addOffsetRunes).

Usage: python scripts/qa/ritual_steps.py RITUAL_ID   (e.g. ritual_speed)
"""

import json
import re
import sys
from pathlib import Path

RITUAL_DIR = Path(__file__).resolve().parents[2] / "mods" / "blood_magic" / "src" / "ritual"
STATE = {
    "Blank": "blank", "Water": "water", "Fire": "fire", "Earth": "earth",
    "Air": "air", "Dusk": "dusk", "Dawn": "dawn",
}
R_CALL = re.compile(r"rune\(\s*(-?\d+),\s*(-?\d+),\s*(-?\d+),\s*(?:RuneKind::)?(\w+)\s*\)")
R_STRUCT = re.compile(r"Rune\s*\{\s*offset:\s*\[\s*(-?\d+),\s*(-?\d+),\s*(-?\d+)\s*\],\s*kind:\s*(?:RuneKind::)?(\w+),?\s*\}")
R_TUPLE = re.compile(r"\(\s*(-?\d+),\s*(-?\d+),\s*(-?\d+),\s*(\w+)\s*\)")
R_HELPER = re.compile(r"\b(parallel|corners|offsets)\(\s*r\s*,([^)]*)\)")


def registry_type(ritual_id):
    text = (RITUAL_DIR / "mod.rs").read_text(encoding="utf8")
    m = re.search(r'id: "' + re.escape(ritual_id) + r'",\s*key: "[^"]*",\s*ritual: &([\w:]+)', text)
    if not m:
        sys.exit(f"{ritual_id}: not in REGISTRY (mod.rs)")
    return m.group(1).split("::")[-1]


def layout_source(type_name):
    for path in sorted(RITUAL_DIR.glob("*.rs")):
        text = path.read_text(encoding="utf8")
        m = re.search(r"impl Ritual for " + type_name + r" \{(.*?)\n\}", text, re.S)
        if m:
            c = re.search(r"fn layout\(&self\) -> &'static \[Rune\] \{\s*&?(\w+)\s*\}", m.group(1))
            if not c:
                sys.exit(f"{type_name}: no fn layout returning a const")
            return text, c.group(1)
    sys.exit(f"{type_name}: no impl Ritual in src/ritual/*.rs")


def declaration(text, name):
    """The text after `= ` of `const NAME` / `static NAME`, up to its closing `];`, `};` or `});` at column 0."""
    m = re.search(r"^(?:pub(?:\(\w+\))? )?(?:const|static) " + re.escape(name) + r"\b[^=\n]*=(.*?)^(?:\]|\}\)|\});",
                  text, re.S | re.M)
    if not m:
        sys.exit(f"{name}: const table not found")
    return m.group(1)


def helper_runes(helper, args):
    """(x, z) offsets of one helper call, as late.rs builds them."""
    if helper == "parallel":
        off = args[0]
        return [(off, 0), (-off, 0), (0, -off), (0, off)]
    if helper == "corners":
        off = args[0]
        return [(off, off), (off, -off), (-off, -off), (-off, off)]
    a, b = args[0], args[1]
    out = []
    for x, z in [(a, b), (b, a)]:
        out += [(x, z), (x, -z), (-x, z), (-x, -z)]
    return out


def table_runes(text, name):
    """The (x, y, z, kind) runes of the table NAME in this file."""
    body = declaration(text, name)
    if "LazyLock::new" in body:
        runes = []
        for line in body.splitlines():
            h = R_HELPER.search(line)
            if h:
                parts = [p.strip() for p in h.group(2).split(",")]
                nums = [int(p) for p in parts[:-1]]
                kind = parts[-1]
                # parallel(off, y, kind), corners(off, y, kind), offsets(a, b, y, kind)
                n_args = 2 if h.group(1) != "offsets" else 3
                ys = nums[n_args - 1:] if h.group(1) == "offsets" else nums[1:]
                y = nums[1] if h.group(1) != "offsets" else nums[2]
                for x, z in helper_runes(h.group(1), nums[:n_args - 1] if h.group(1) == "offsets" else nums[:1]):
                    runes.append((x, y, z, kind))
                assert not ys or True
            else:
                for x, y, z, kind in R_CALL.findall(line):
                    runes.append((int(x), int(y), int(z), kind))
        return runes

    alias = re.search(r"let mut runes = (\w+);", body)
    if alias:
        base = table_runes(text, alias.group(1))
        over = re.search(r"runes\[i\]\.kind = (?:RuneKind::)?(\w+);", body)
        if over:
            base = [(x, y, z, over.group(1)) for x, y, z, _ in base]
        return base

    for rx, count_of in ((R_CALL, "rune("), (R_STRUCT, "Rune {"), (R_TUPLE, None)):
        found = rx.findall(body)
        if found:
            if count_of is None:
                count = sum(1 for line in body.splitlines() if line.strip().startswith("("))
            else:
                count = body.count(count_of)
            if count != len(found):
                sys.exit(f"{name}: {count} entries but {len(found)} parsed")
            return [(int(x), int(y), int(z), k) for x, y, z, k in found]
    sys.exit(f"{name}: no rune entries found")


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    ritual_id = sys.argv[1]
    text, name = layout_source(registry_type(ritual_id))
    runes = table_runes(text, name)
    steps = [{"setblock": [0, 0, 0, "blood_magic:master_ritual_stone"]}]
    for x, y, z, kind in runes:
        steps.append({"setblock": [x, y, z, f"blood_magic:ritual_stone[rune={STATE[kind]}]"]})
    print(json.dumps(steps, indent=2))


if __name__ == "__main__":
    main()
