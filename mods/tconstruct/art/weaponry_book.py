import math
import struct
import sys
import zlib

SIZE = 16
CLEAR = (0, 0, 0, 0)
COVER = (34, 98, 48, 255)
COVER_LIGHT = (58, 140, 72, 255)
COVER_EDGE = (20, 62, 30, 255)
PAGE = (238, 230, 200, 255)
PAGE_EDGE = (196, 186, 150, 255)
BOW = (142, 92, 46, 255)
BOW_LIGHT = (178, 124, 66, 255)
STRING = (222, 218, 200, 255)
ARROW = (120, 120, 128, 255)
FLETCH = (196, 60, 52, 255)


def bow_x(y):
    return 4 + round(2.2 * math.sin(math.pi * (y - 4) / 8))


def pixel(x, y):
    if 2 <= x <= 13 and 1 <= y <= 14:
        if x == 2 or y == 14 or y == 1:
            return COVER_EDGE
        if x == 3:
            return COVER_EDGE
        if 4 <= x <= 12 and 2 <= y <= 13:
            if x == 12 or y == 13:
                return PAGE_EDGE
            if 4 <= y <= 4 and x > 4:
                return COVER_LIGHT
            return COVER
    if 4 <= y <= 12 and x == bow_x(y):
        return BOW_LIGHT if y in (4, 12) else BOW
    if 4 <= y <= 12 and x == bow_x(y) + 1 and y not in (4, 12):
        return STRING
    if 4 <= x <= 12 and 5 <= y <= 12 and x + y == 16 and x >= 5:
        return ARROW
    if x == 12 and y == 4:
        return FLETCH
    if x == 11 and y == 4:
        return FLETCH
    return CLEAR


def chunk(tag, data):
    body = tag + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def png(path):
    rows = b""
    for y in range(SIZE):
        rows += b"\x00"
        for x in range(SIZE):
            rows += bytes(pixel(x, y))
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")
    with open(path, "wb") as out:
        out.write(data)


if __name__ == "__main__":
    png(sys.argv[1])
