#!/usr/bin/env python3
"""Turn Thaumcraft 3's burial mound into a structure template for the port.

`WorldGenMound` (1.4.7) places its 19x16x19 mound with about 2,450 single calls. This script reads
those calls from the decompiled class and writes the same blocks as a gzipped structure .nbt. It
prints counts only, never the source, and stops on any line it does not know, so nothing is dropped
or guessed. A person approved it for this one class (2026-12-27).

    convert_mound.py --mod-id thaumrust_3 --out mods/thaumrust_3/content/data/thaumrust_3/structure/burial_mound.nbt

Run it again with the new id after `make rename-mod`: the third chest names the mod's own loot table.
"""
from __future__ import annotations

import argparse
import collections
import gzip
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "assets/decompiled/Thaumcraft/thaumcraft/common/world/WorldGenMound.java"
DATA_VERSION = 5141  # Minecraft 26.4.1 (horizon-core version.rs)

PLACE = re.compile(r"world\.([ecd])\(i \+ (\d+), j \+ (\d+), k \+ (\d+), ([\w.]+)(?:, (\d+))?\);")
AT = r"\(i \+ (\d+), j \+ (\d+), k \+ (\d+)\)"
CHEST = re.compile(r"(?:anm )?chest = \(anm\)world\.q" + AT + ";")
SPAWNER = re.compile(r"(?:ans )?var12 = \(ans\)world\.q" + AT + ";")
MOB = re.compile(r'var12\.a\("(\w+)"\);')
LOOT = re.compile(r'ChestGenHooks (info\d?) = ChestGenHooks\.getInfo\("(\w+)"\);')
FILL = re.compile(r"kw\.a\(rand, (info\d?)\.getItems\(rand\), chest, \1\.getCount\(rand\)\);")
# Code around the placements that puts no block down (the 1 in 20 tool is in the mod's loot table).
KNOWN = [re.compile(p) for p in (
    r"[{}]|\} else \{", r"public boolean (a|generate2)\(yc world, Random rand, int i, int j, int k\) \{",
    r"(if \(|&& )this\.LocationIsValidSpawn\(world, i( \+ \d+)?, j \+ \d+, k( \+ \d+)?\)(\) \{)?",
    r"this\.generate2\(world, rand, i, j, k\);", r"return (true|false);", r"if \((chest|var12) != null\) \{",
    r"if \(rand\.nextInt\(20\) == 13\) \{", r"ur item = null;", r"switch \(rand\.nextInt\(5\)\) \{",
    r"case \d:", r"break;", r"item = new ur\(Config\.item\w+Elemental\);",
    r"chest\.a\(rand\.nextInt\(chest\.k_\(\)\), item\);")]

# 1.4.7 names its blocks in id order (amq.x is 2, amq.aa is 31, amq.aV is 78).
STAIRS = {0: "east", 1: "west", 2: "south", 3: "north"}
LADDER = {2: "north", 3: "south", 4: "west", 5: "east"}
SIMPLE = {
    ("0", 0): "air", ("amq.x.cm", 0): "grass_block", ("amq.y.cm", 0): "dirt", ("amq.z.cm", 0): "cobblestone",
    ("amq.aa.cm", 1): "short_grass", ("amq.ar.cm", 0): "mossy_cobblestone", ("amq.av.cm", 0): "spawner",
    ("amq.ax.cm", 0): "chest", ("amq.bp.cm", 3): "chiseled_stone_bricks", ("amq.bs.cm", 0): "iron_bars",
}
OPAQUE = {"grass_block", "dirt", "cobblestone", "mossy_cobblestone", "chiseled_stone_bricks"}
VANILLA_LOOT = {"pyramidJungleChest": "minecraft:chests/jungle_temple",
                "strongholdLibrary": "minecraft:chests/stronghold_library"}


def state(block: str, meta: int) -> tuple[str, tuple[tuple[str, str], ...]]:
    if block == "0":
        meta = 0  # air with leftover metadata
    if block == "amq.aK.cm":
        return "cobblestone_stairs", (("facing", STAIRS[meta & 3]), ("half", "top" if meta & 4 else "bottom"))
    if block == "amq.aI.cm":
        return "ladder", (("facing", LADDER[meta]),)
    return SIMPLE[block, meta], ()


def chest_facing(cells: dict, pos: tuple[int, int, int]) -> str:
    """BlockChest's own choice when placed: away from a solid neighbour, else south."""
    x, y, z = pos
    solid = lambda dx, dz: cells.get((x + dx, y, z + dz), ("", ()))[0] in OPAQUE  # noqa: E731
    north, south, west, east = solid(0, -1), solid(0, 1), solid(-1, 0), solid(1, 0)
    facing = "south"
    if south and not north:
        facing = "north"
    if west and not east:
        facing = "east"
    if east and not west:
        facing = "west"
    return facing


def read(source: Path, mod_id: str) -> tuple[dict, dict]:
    cells: dict[tuple[int, int, int], tuple] = {}
    data: dict[tuple[int, int, int], dict] = {}
    loot: dict[str, str] = {}
    target = None
    inside = False
    for number, raw in enumerate(source.read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        inside = inside or line.startswith("public boolean a(yc world")
        if not inside or not line:
            continue
        if m := PLACE.fullmatch(line):
            pos = (int(m[2]), int(m[3]), int(m[4]))
            if pos in cells:
                raise SystemExit(f"line {number}: {pos} is placed twice")
            name, props = state(m[5], int(m[6] or 0))
            if name == "chest":
                props = (("facing", chest_facing(cells, pos)),)
            cells[pos] = (name, props)
        elif m := CHEST.fullmatch(line) or SPAWNER.fullmatch(line):
            target = (int(m[1]), int(m[2]), int(m[3]))
        elif m := LOOT.fullmatch(line):
            loot[m[1]] = VANILLA_LOOT.get(m[2], f"{mod_id}:chests/burial_mound")
        elif m := FILL.fullmatch(line):
            data[target] = {"id": "minecraft:chest", "LootTable": loot[m[1]]}
        elif m := MOB.fullmatch(line):
            mob = {"entity": {"id": f"minecraft:{m[1].lower()}"}}
            data[target] = {"id": "minecraft:mob_spawner", "SpawnData": mob}
        elif not any(p.fullmatch(line) for p in KNOWN):
            raise SystemExit(f"line {number}: not a line this converter knows")
    holders = {p for p, (name, _) in cells.items() if name in ("chest", "spawner")}
    if holders != set(data):
        raise SystemExit(f"chests and spawners without their data, or the reverse: {sorted(holders ^ set(data))}")
    return cells, data


def tag(value) -> tuple[int, bytes]:
    if isinstance(value, int):
        return 3, struct.pack(">i", value)
    if isinstance(value, str):
        text = value.encode()
        return 8, struct.pack(">H", len(text)) + text
    if isinstance(value, list):
        items = [tag(v) for v in value]
        return 9, struct.pack(">bi", items[0][0] if items else 0, len(items)) + b"".join(b for _, b in items)
    body = b""
    for key, item in value.items():
        kind, payload = tag(item)
        body += struct.pack(">b", kind) + tag(key)[1] + payload
    return 10, body + b"\0"


def template(cells: dict, data: dict) -> dict:
    palette = sorted(set(cells.values()))
    index = {s: i for i, s in enumerate(palette)}
    blocks = []
    for pos in sorted(cells, key=lambda p: (p[1], p[2], p[0])):
        block = {"pos": list(pos), "state": index[cells[pos]]}
        if pos in data:
            block["nbt"] = data[pos]
        blocks.append(block)
    return {
        "DataVersion": DATA_VERSION, "size": [max(p[a] for p in cells) + 1 for a in range(3)],
        "palette": [{"id": f"minecraft:{n}", **({"properties": dict(p)} if p else {})} for n, p in palette],
        "blocks": blocks, "entities": [],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--mod-id", required=True, help="namespace of the mod's own loot table")
    parser.add_argument("--out", required=True, type=Path, help="the .nbt to write")
    parser.add_argument("--source", type=Path, default=SOURCE)
    args = parser.parse_args()
    if not args.source.is_file():
        print("No decompiled class: make decompile JAR=assets/direwolf20/mods/Thaumcraft.zip", file=sys.stderr)
        return 1
    cells, data = read(args.source, args.mod_id)
    root = template(cells, data)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(gzip.compress(b"\x0a\0\0" + tag(root)[1], mtime=0))
    print(f"{args.out}: {len(cells)} blocks, size {root['size']}")
    for name, count in collections.Counter(n for n, _ in cells.values()).most_common():
        print(f"  {count:5} {name}")
    for pos, nbt in sorted(data.items()):
        what = nbt.get("LootTable") or nbt["SpawnData"]["entity"]["id"]
        print(f"  {pos} {cells[pos][0]} {dict(cells[pos][1]) or ''} {what}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
