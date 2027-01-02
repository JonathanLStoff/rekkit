import random
import struct
import zlib
from pathlib import Path

OUT = Path("content/assets/tconstruct/textures/block/slime_explosive.png")
SIZE = 16
BASE = (88, 186, 92)
DARK = (44, 118, 50)
LIGHT = (150, 232, 140)
BAND = (206, 214, 170)


def pixel(x, y, rng):
    if x in (0, SIZE - 1) or y in (0, SIZE - 1):
        return DARK
    if 6 <= y <= 9 and 1 <= x <= SIZE - 2:
        return BAND if (x + y) % 5 else DARK
    roll = rng.random()
    if roll < 0.10:
        return DARK
    if roll < 0.18:
        return LIGHT
    if x + y < 6 and roll < 0.35:
        return LIGHT
    return BASE


def png(rows):
    raw = b"".join(b"\x00" + bytes(c for px in row for c in px) for row in rows)

    def chunk(tag, data):
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


rng = random.Random(20261231)
rows = [[pixel(x, y, rng) for x in range(SIZE)] for y in range(SIZE)]
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_bytes(png(rows))
print("wrote", OUT)
