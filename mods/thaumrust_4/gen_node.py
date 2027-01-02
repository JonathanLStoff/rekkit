import struct
import zlib
from pathlib import Path

from gen_lib import ASSETS, DATA, MOD, write

import math

SIZE = 32


def radius(x: int, y: int) -> float:
    return math.hypot(x - 15.5, y - 15.5)


def glow(x: int, y: int) -> tuple:
    edge = max(0.0, 1 - radius(x, y) / 15.5)
    return (255, 255, 255, round(255 * edge * edge))


def swirl(x: int, y: int) -> tuple:
    r = radius(x, y)
    if r >= 15.5:
        return (255, 255, 255, 0)
    arm = int((math.atan2(y - 15.5, x - 15.5) / (2 * math.pi) + 1) * 6 + r / 4) % 6 == 0
    ring = int(r) % 5 == 0
    return (255, 255, 255, 255 if arm or ring else 0)


TEXTURES = {"aura_glow": glow, "aura_swirl": swirl}


def png(path: Path, pixel) -> None:
    rows = b"".join(
        b"\x00" + b"".join(bytes(pixel(x, y)) for x in range(SIZE)) for y in range(SIZE)
    )

    def chunk(tag: bytes, body: bytes) -> bytes:
        return struct.pack(">I", len(body)) + tag + body + struct.pack(">I", zlib.crc32(tag + body) & 0xFFFFFFFF)

    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def main() -> None:
    name = "aura_node"
    write(ASSETS / f"blockstates/{name}.json", {"variants": {"": {"model": f"{MOD}:block/{name}"}}})
    write(ASSETS / f"models/block/{name}.json", {"parent": "minecraft:block/block", "elements": []})
    write(DATA / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": []})
    write(
        DATA / f"horizon/block/{name}.json",
        {
            "template": "minecraft:glass",
            "properties": {
                "hardness": -1.0,
                "explosion_resistance": 3600000.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
                "light": 8,
                "replaceable": False,
            },
            "item": False,
            "shapes": {"default": []},
            "collision_shapes": {"default": []},
        },
    )
    for tex, pixel in TEXTURES.items():
        png(ASSETS / f"textures/block/{tex}.png", pixel)
    print(f"{name}: blockstate, model, loot table, {len(TEXTURES)} textures")


if __name__ == "__main__":
    main()
