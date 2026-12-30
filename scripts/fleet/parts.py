#!/usr/bin/env python3
"""Split a mod's decompiled code into passes by type, each small enough for one spec-writer (~200k tokens).

Step 1 goes through the PASSES in order: one kind of thing at a time, so nothing is skimmed over. Every
Java file is in exactly one pass; what no pattern knows lands in the last one, `other`, whose writer also
looks for what the passes before it missed. A pass longer than PART_LINES lines of Java is several parts
(`blocks`, `blocks2`): reading costs about 12 tokens a line, and the writer needs room left to think and
write. Each part's file list is saved in target/fleet/parts/<id>/<part>.txt.

Usage:
  make fleet-parts MOD=<id>
  python3 scripts/fleet/parts.py <id>
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

import context

ROOT = Path(__file__).resolve().parents[2]
PART_LINES = 9000  # ~110k tokens of Java read in full; most parts are skimmed, so this is conservative
# In the order they are read. A file's class name (then what it extends) picks its pass; the name can lie or be
# obfuscated, so a wrong guess only moves a file to another pass, never out of the list.
PASSES = ["entities", "block_entities", "structure_gen", "biome_gen", "ore_gen", "mobs", "items", "blocks",
          "multiblocks", "other"]
KINDS = [
    ("multiblocks", r"Multi[Bb]lock|StructurePattern|Altar|Ritual"),
    ("biome_gen", r"Biome"),
    ("structure_gen", r"^Component[A-Z]|^Structure|^MapGen|Village|Schematic"),
    ("ore_gen", r"WorldGen|OreGen|^Gen[A-Z]|Populat|WorldGenerator"),
    ("block_entities", r"^Tile[A-Z]|TileEntity|^TE(SR)?[A-Z][a-z]|^Container[A-Z]|^G(ui|UI)[A-Z]|^Slot[A-Z]"),
    ("mobs", r"^EntityAI|^(Model|Render)?(Mob|Monster|Villager|Creature)|Entity(Mob|Monster|Animal|Creature|Living|Villager|Tameable)"),
    ("entities", r"^Entity|^(Render|Model)Entity|Cart|Projectile"),
    ("items", r"^Item"),
    ("blocks", r"^Block|^(Render|Model)Block"),
]
DECLARED = re.compile(r"\b(?:class|interface|enum)\s+(\w+)([^{;]*)")


def java_lines(path: Path) -> int:
    try:
        return path.read_text(encoding="utf-8", errors="replace").count("\n") + 1
    except OSError:
        return 0


def pass_of(java: Path) -> str:
    """The pass that reads this file: by its class's name, else by what the class extends or implements."""
    declared = DECLARED.search(java.read_text(encoding="utf-8", errors="replace"))
    above = re.findall(r"\w+", declared[2]) if declared else []
    # A mob is an entity by name; only what it extends tells the two apart.
    mobs = dict(KINDS)["mobs"]
    if any(re.search(mobs, name) for name in above) and java.stem.startswith("Entity"):
        return "mobs"
    for names in ([java.stem], above):
        for kind, pattern in KINDS:
            if any(re.search(pattern, name) for name in names):
                return kind
    return "other"


def parts(mod: str) -> list[dict]:
    """The files of each decompiled archive by pass, in path order (so a package stays together where it
    fits), packed up to PART_LINES lines."""
    spec_path = ROOT / "planning" / "mods" / f"{mod}.md"
    spec = spec_path.read_text(encoding="utf-8", errors="replace") if spec_path.is_file() else ""
    out: list[dict] = []
    for _, _, _, archive in context.archives(mod, spec):
        dec = context.ROOT / "assets" / "decompiled" / Path(archive).stem
        if not dec.is_dir():
            continue
        current: dict | None = None
        found = sorted(((PASSES.index(pass_of(java)), java) for java in dec.rglob("*.java")))
        for index, java in found:
            size = java_lines(java)
            kind = PASSES[index]
            if current is None or current["pass"] != kind or current["lines"] + size > PART_LINES:
                current = {"archive": dec.relative_to(context.ROOT).as_posix(), "pass": kind, "files": [], "lines": 0}
                out.append(current)
            current["files"].append(java.relative_to(dec).as_posix())
            current["lines"] += size
    listing = ROOT / "target" / "fleet" / "parts" / mod
    listing.mkdir(parents=True, exist_ok=True)
    for old in listing.glob("*.txt"):
        old.unlink()
    out.sort(key=lambda part: PASSES.index(part["pass"]))  # every archive's blocks before any `other`
    count: dict[str, int] = {}
    for part in out:
        n = count[part["pass"]] = count.get(part["pass"], 0) + 1
        part["name"] = part["pass"] + (str(n) if n > 1 else "")
        part["list"] = listing / f"{part['name']}.txt"
        part["list"].write_text("\n".join(f"{part['archive']}/{f}" for f in part["files"]) + "\n", encoding="utf-8")
        part["packages"] = sorted({str(Path(f).parent) for f in part["files"]})
    return out


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: make fleet-parts MOD=<id>", file=sys.stderr)
        return 1
    mod = sys.argv[1]
    found = parts(mod)
    if not found:
        print(f"No decompiled code for {mod}: make decompile JAR=<archive> for each archive "
              f"(make fleet-context MOD={mod} lists them).")
        return 1
    for p in found:
        print(f"{p['name']}: {p['archive']} ({p['lines']:,} lines, {len(p['files'])} files in "
              f"{', '.join(p['packages'])}): {p['list'].relative_to(ROOT).as_posix()}")
    empty = [kind for kind in PASSES if kind not in {p["pass"] for p in found}]
    if empty:
        print(f"No file is named like: {', '.join(empty)}. The `other` pass must say whether the mod has any.")
    print(f"\n{len(found)} part(s), in the order of the passes: start one spec-writer per part, at most 2 at a "
          f"time, and `other` only when the rest have reported. Each writes "
          f"planning/mods/{mod}.tickets/<part>.json; then `make fleet-tickets MOD={mod}` checks and files them.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
