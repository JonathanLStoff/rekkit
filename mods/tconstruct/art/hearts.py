import struct
import sys
import zlib

SIZE = 16
CLEAR = (0, 0, 0, 0)
BODY = (226, 186, 40, 255)
SHADE = (168, 124, 18, 255)
LIGHT = (255, 236, 120, 255)
CAP = (246, 240, 200, 255)
CAP_SHADE = (190, 180, 130, 255)


def pixel(x, y):
    if 5 <= x <= 10 and 0 <= y <= 2:
        return CAP_SHADE if x == 10 or y == 2 else CAP
    if 4 <= x <= 11 and 3 <= y <= 15:
        if x <= 5 or y == 15:
            return SHADE
        if x == 6 and y <= 7:
            return LIGHT
        return BODY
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
