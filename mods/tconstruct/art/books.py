import math
import struct
import sys
import zlib

SIZE = 16
CLEAR = (0, 0, 0, 0)
PAGE = (238, 230, 200, 255)
PAGE_EDGE = (196, 186, 150, 255)
BOW = (142, 92, 46, 255)
BOW_LIGHT = (178, 124, 66, 255)
STRING = (222, 218, 200, 255)
ARROW = (120, 120, 128, 255)
FLETCH = (196, 60, 52, 255)
FLAME = (244, 140, 40, 255)
FLAME_CORE = (255, 220, 110, 255)
INGOT = (176, 182, 190, 255)
INGOT_LIGHT = (214, 220, 226, 255)
BINDING = (34, 36, 40, 255)

COVERS = {
    "weaponry": ((34, 98, 48, 255), (58, 140, 72, 255), (20, 62, 30, 255)),
    "smeltery": ((122, 48, 34, 255), (160, 72, 50, 255), (76, 26, 18, 255)),
    "materials": ((42, 70, 130, 255), (66, 98, 164, 255), (24, 40, 82, 255)),
}


def bow_x(y):
    return 4 + round(2.2 * math.sin(math.pi * (y - 4) / 8))


def mark_weaponry(x, y):
    if 4 <= y <= 12 and x == bow_x(y):
        return BOW_LIGHT if y in (4, 12) else BOW
    if 4 <= y <= 12 and x == bow_x(y) + 1 and y not in (4, 12):
        return STRING
    if 4 <= x <= 12 and 5 <= y <= 12 and x + y == 16 and x >= 5:
        return ARROW
    if x in (11, 12) and y == 4:
        return FLETCH
    return None


def mark_smeltery(x, y):
    if 6 <= x <= 9 and 9 <= y <= 12:
        return FLAME
    if 7 <= x <= 8 and 7 <= y <= 12:
        return FLAME
    if 7 <= x <= 8 and 10 <= y <= 12:
        return FLAME_CORE
    if x in (7, 8) and y == 6:
        return FLAME
    return None


def mark_materials(x, y):
    for top in (5, 8, 11):
        if top <= y <= top + 1 and 5 <= x <= 10:
            return INGOT_LIGHT if y == top else INGOT
    return None


MARKS = {"weaponry": mark_weaponry, "smeltery": mark_smeltery, "materials": mark_materials}


def pixel(kind, x, y):
    cover, light, edge = COVERS[kind]
    if 2 <= x <= 13 and 1 <= y <= 14:
        if x == 2 or y in (1, 14) or x == 3:
            return edge
        if 4 <= x <= 12 and 2 <= y <= 13:
            if x == 12 or y == 13:
                return PAGE_EDGE
            if y == 4 and x > 4:
                return light
            mark = MARKS[kind](x, y)
            if mark is not None and kind == "weaponry" and y == 4 and x <= 4:
                return cover
            return mark if mark is not None else cover
    return CLEAR


def chunk(tag, data):
    body = tag + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def png(kind, path):
    rows = b""
    for y in range(SIZE):
        rows += b"\x00"
        for x in range(SIZE):
            rows += bytes(pixel(kind, x, y))
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")
    with open(path, "wb") as out:
        out.write(data)


if __name__ == "__main__":
    png(sys.argv[2], sys.argv[1])
