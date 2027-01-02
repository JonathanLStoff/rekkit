#!/usr/bin/env python3
"""tool_matrix.py [--write]   every tool of tconstruct built from every combination of materials.

The numbers come from the original, never from the port: the material table of planning/mods/tconstruct.md and each tool's
part roles, base damage and multipliers below. A scenario that had copied the port's own 375 for an iron pickaxe (the
original's is 250) passed for as long as the port was wrong.

Without --write: works out all combinations (about 1.3 million) and compares the port's mods/tconstruct/src with each.
--write: also puts a scenario in each tool's contract that builds it at its station in the game, with every material in
every part once, and reads the stats off the item and, once per tool, off its tooltip."""
from __future__ import annotations

import itertools
import json
import re
import subprocess
import sys
from math import trunc
from pathlib import Path
from struct import pack, unpack

ROOT = Path(__file__).resolve().parents[1]
H, F, N = 1, 2, 0  # a handle, a full part, a part that adds nothing
# tool: (base damage, durability multiplier, damage multiplier, the role of each part after the head)
TOOLS = {
    "pickaxe": (1, 1, 1, (H, N)), "shovel": (2, 1, 1, (H,)), "hatchet": (3, 1, 1, (H,)), "mattock": (3, 1, 1, (H, F)),
    "broadsword": (4, 1.2, 1, (H, N)), "longsword": (4, 1, 1, (H, N)), "rapier": (2, 0.7, 0.8, (H, N)),
    "dagger": (1, 1, 1, (H, N)), "cutlass": (4, 1, 1, (H, H)), "frypan": (2, 1, 1, (H,)), "battlesign": (1, 1, 1, (H,)),
    "chisel": (0, 1, 1, (H,)), "scythe": (4, 3, 0.75, (H, H, H)), "lumber_axe": (0, 2.5, 1, (H, F, H)),
    "cleaver": (5, 2.5, 1.4, (H, F, H)), "excavator": (2, 2.75, 1, (H, F, H)), "hammer": (2, 4.5, 1, (H, F, F)),
    "battleaxe": (4, 2.5, 1, (H, F, H))}
DUMP = '''use rekkit_tconstruct::{materials::MATERIALS, tools::{build::build, TOOLS}};
use std::io::Write;
fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for m in MATERIALS { writeln!(out, "material {} {}", m.index, m.id).unwrap(); }
    for t in TOOLS {
        writeln!(out, "tool {} {}", t.id, t.parts.join(" ")).unwrap();
        let n = MATERIALS.len();
        for mut i in 0..n.pow(t.parts.len() as u32) {
            let mut ids = vec![""; t.parts.len()];
            for slot in ids.iter_mut().rev() { *slot = MATERIALS[i % n].id; i /= n; }
            let b = build(t.id, &ids).expect("a tool of known parts");
            writeln!(out, "{} {} {} {}", b.durability(), b.speed(), b.harvest_level(), b.attack()).unwrap();
        }
    }
}
'''


def f32(value: float) -> float:
    return unpack("f", pack("f", value))[0]


def table() -> dict[int, dict]:
    text = (ROOT / "planning/mods/tconstruct.md").read_text(encoding="utf-8")
    rows = re.findall(r"^\| (\d+) \| [^|]+ \| (\d+) \| (\d+) \| (\d+) \| (\d+) \| ([\d.]+) \| \d+ \|", text, re.M)
    return {int(i): {"harvest": int(h), "durability": int(d), "speed": int(s), "attack": int(a), "handle": f32(float(k))} for i, h, d, s, a, k in rows}


def stats(tool: str, mats: tuple[dict, ...]) -> tuple[int, int, int, int]:
    base, last, hit, roles = TOOLS[tool]
    full = [mats[0]] + [m for m, r in zip(mats[1:], roles) if r == F]
    handles = [m["handle"] for m, r in zip(mats[1:], roles) if r == H]
    heads, n = len(full), len(handles)
    handle = 0.0
    for h in handles:
        handle = f32(handle + h)
    handle = f32(f32(handle * (0.5 + n * 0.5)) / n)
    attack = sum(m["attack"] for m in full) // heads + base
    attack += attack % heads != 0
    durability = trunc(sum(m["durability"] for m in full) // heads * (0.5 + heads * 0.5) * handle * f32(last))
    return durability, mats[0]["speed"], mats[0]["harvest"], trunc(f32(attack * f32(hit)))


def port() -> list[str]:
    """What the port makes of every combination, from a small program built outside the mod."""
    work = ROOT / "target" / "tool_matrix"
    (work / "src").mkdir(parents=True, exist_ok=True)
    name = re.search(r'^name = "([^"]+)"', (ROOT / "mods/tconstruct/Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
    (work / "Cargo.toml").write_text('[package]\nname = "tool_matrix"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n[dependencies]\n'
                                     f'rekkit_tconstruct = {{ package = "{name}", path = "../../mods/tconstruct" }}\n', encoding="utf-8")
    (work / "src/main.rs").write_text(DUMP, encoding="utf-8")
    run = subprocess.run(["cargo", "run", "-q", "--release", "--manifest-path", str(work / "Cargo.toml")], capture_output=True, text=True)
    if run.returncode:
        raise SystemExit(run.stderr[-2000:])
    return run.stdout.splitlines()


def scenario(tool: str, parts: list[str], ids: dict[int, str], turn: int) -> dict:
    """The tool built once for each material, a different one in each part, so every (part, material) pair is made."""
    known, order = table(), sorted(ids)
    station = "tool_forge" if len(parts) > 3 else "tool_station"
    columns = [f"m{i}" for i in range(len(parts))] + ["attack"]
    rows = []
    for k in range(len(order)):
        mats = [order[(k + i * 7) % len(order)] for i in range(len(parts))]
        *_, attack = stats(tool, tuple(known[m] for m in mats))
        rows.append([ids[m] for m in mats] + [f"{attack - 1:.1f}d"])
    steps = [{"command": "clear @s"}]
    steps += [{"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{i + 2} with tconstruct:{p}[minecraft:custom_data={{tconstruct_material:\"<m{i}>\"}}] 1"],
               "at": [0, 1, 0], "expect": "Replaced 1 slot"}
              for i, p in enumerate(parts)]
    steps += [{"wait": 2}, {"click_slot": 300, "shift": True}, {"wait": 3},
              {"ctl": ["command", f"execute if items entity @s container.* tconstruct:{tool}[minecraft:attribute_modifiers~{{modifiers:"
                       "{contains:[{id:\"tconstruct:attack_damage\",amount:<attack>}]}}]"], "expect": "Test passed"}]
    k = turn % len(rows)
    mats = [order[(k + i * 7) % len(order)] for i in range(len(parts))]
    durability = stats(tool, tuple(known[m] for m in mats))[0]
    state = json.dumps({"kind": tool, "materials": rows[k][:len(parts)], "modifiers": [], "free_modifiers": 0, "damage": 0,
                        "broken": False, "repairs": 0, "name": None}, separators=(",", ":"))
    return {"for": [tool], "name": f"tconstruct:{tool}: every material works in every part", "level": 4, "covers": [],
            "steps": [{"setblock": [0, 1, 0, f"tconstruct:{station}[facing=north]"]}, {"setblock": [2, 1, 0, "minecraft:chest"]}, {"wait": 2},
                      {"interact": [0, 1, 0], "keep": True}, {"wait": 10}],
            "rows": {"columns": columns, "values": rows, "steps": steps},
            "then": [{"ctl": ["close"]}, {"wait": 3}, {"command": "clear @s"}, {"command": f"give @s tconstruct:{tool}[minecraft:custom_data={{tconstruct_tool:'{state}'}}]"},
                     {"interact": [2, 1, 0], "keep": True}, {"wait": 10},
                     {"expect_tooltip": {"slot": 0, "lines": 3, "text": [f"Durability: {durability}/{durability}"], "name": f"matrix_{tool}"}},
                     {"ctl": ["close"]}, {"wait": 3}]}


def main() -> int:
    known, ids, parts, tool = table(), {}, {}, ""
    wrong: dict[str, list] = {}
    combos = iter(())
    total = 0
    for line in port():
        word, *rest = line.split()
        if word == "material":
            ids[int(rest[0])] = rest[1]
            if int(rest[0]) not in known:
                raise SystemExit(f"{rest[1]}: the port's material {rest[0]} is not in the original's table")
        elif word == "tool":
            tool, parts[rest[0]] = rest[0], rest[1:]
            combos = itertools.product(ids, repeat=len(rest) - 1)
        else:
            mats = next(combos)
            want, got = stats(tool, tuple(known[m] for m in mats)), (int(word), int(rest[0]), int(rest[1]), float(rest[2]))
            total += 1
            if want != got:
                wrong.setdefault(tool, []).append(f"{'+'.join(ids[m] for m in mats)}: {got}, the original's {want}")
    print(f"{total} combinations of {len(ids)} materials in {len(parts)} tools (durability, speed, harvest level, attack)")
    for name, faults in wrong.items():
        print(f"  {name}: {len(faults)} wrong, such as {faults[len(faults) // 2]}")
    for name in sorted(set(TOOLS) ^ set(parts)):
        print(f"  {name}: is not in both the original and the port")
    if set(known) - set(ids):
        print(f"  materials the port lacks: {sorted(set(known) - set(ids))}")
    if "--write" in sys.argv:
        for turn, name in enumerate(parts):
            path = ROOT / f"planning/mods/tconstruct.contract/{name}.json"
            raw = path.read_text(encoding="utf-8")
            contract, made = json.loads(raw), scenario(name, parts[name], ids, turn * 3)
            contract["scenarios"] = [s for s in contract["scenarios"] if s["name"] != made["name"]] + [made]
            path.write_text(json.dumps(contract, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    return 1 if wrong or set(TOOLS) ^ set(parts) else 0


if __name__ == "__main__":
    raise SystemExit(main())
