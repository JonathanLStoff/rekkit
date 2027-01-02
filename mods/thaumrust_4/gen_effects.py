import json
import struct
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
NS = HERE.name
CONTENT = HERE / "content/data" / NS / "horizon/mob_effect"
ART = HERE / "art/effects"
LANG = HERE / "lang/effects.part.json"

EFFECTS = {
    "warp_ward": ("beneficial", 0xE0E0F7, (0x6A5ACD, 0xFFFFFF, "ring")),
    "death_gaze": ("harmful", 0x3A0F4F, (0x2B0B3A, 0xB04BFF, "eye")),
    "unhunger": ("harmful", 0x5B4A1E, (0x3D3112, 0xC8A94A, "bar")),
    "sun_scorned": ("harmful", 0xE8B33A, (0xA8741A, 0xFFF3B0, "cross")),
    "thaumarhia": ("harmful", 0x6B2E7A, (0x4A1D55, 0xD9A6E8, "dot")),
    "visual_exhaustion": ("harmful", 0x8C8C9E, (0x5E5E6E, 0xDADAE6, "bar")),
}

NAMES = {
    "warp_ward": "Warp Ward",
    "death_gaze": "Death Gaze",
    "unhunger": "Unnatural Hunger",
    "sun_scorned": "Sun Scorned",
    "thaumarhia": "Thaumarhia",
    "visual_exhaustion": "Visual Exhaustion",
}

WARP_TEXT = {
    1: "Your eyes ache as if the light were too loud, and the world loses its edges.",
    2: "Food stops filling you, and your stomach growls for something stranger.",
    3: "Half-heard names fill your head and a few fragments of primal power lodge in you.",
    4: "Death seems to watch you from the corners, and the dead turn their faces toward you.",
    5: "The sun has become an enemy, and its light stings wherever it touches you.",
    6: "The world blurs to a bruise of dark colour and you lose your footing.",
    7: "Something skitters out of the dark nearby, and it is not alone.",
    8: "A mist gathers around you, and eldritch guardians stir inside it.",
    9: "Your limbs go heavy as though you carried something invisible.",
    10: "Time thickens around you and every movement takes longer than it should.",
    11: "A voice whispers beside your ear, but the words slip away when you turn.",
    12: "You hear your own name spoken in a language you never learned.",
    13: "A chorus of faint voices rises and falls, then goes quiet.",
    14: "The warp in you loosens a little, though it is not gone.",
    15: "Your body feels wrong in a way that no sickness explains.",
}


def chunk(kind, body):
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)


def png(path, size, pixels):
    rows = b"".join(b"\x00" + bytes(pixels[y * size * 4:(y + 1) * size * 4]) for y in range(size))
    data = b"\x89PNG\r\n\x1a\n"
    data += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(rows, 9))
    data += chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def hex_rgb(value):
    return bytes([(value >> 16) & 0xFF, (value >> 8) & 0xFF, value & 0xFF])


def glyph(kind, x, y, c):
    if kind == "ring":
        return (x - 8) ** 2 + (y - 8) ** 2 <= 9
    if kind == "eye":
        return abs(y - 8) <= 1 + abs(x - 8) // 2 and abs(x - 8) <= 5 or (x - 8) ** 2 + (y - 8) ** 2 <= 2
    if kind == "bar":
        return 6 <= y <= 11 and 4 <= x <= 13
    if kind == "cross":
        return abs(x - y) <= 1 or abs(x + y - 17) <= 1
    return (x - 8) ** 2 + (y - 8) ** 2 <= 4


def icon(name, base, fg, kind):
    size = 18
    px = bytearray()
    edge = hex_rgb(0x1A1A1A)
    for y in range(size):
        for x in range(size):
            d2 = (x - 8.5) ** 2 + (y - 8.5) ** 2
            if d2 > 8.5 ** 2:
                px += b"\x00\x00\x00\x00"
            elif d2 > 7.5 ** 2:
                px += edge + b"\xFF"
            elif glyph(kind, x, y, fg):
                px += hex_rgb(fg) + b"\xFF"
            else:
                px += hex_rgb(base) + b"\xFF"
    png(ART / f"{name}.png", size, px)


def effect_data(name):
    return {"category": EFFECTS[name][0], "color": EFFECTS[name][1]}


def merge_lang():
    lang = {f"effect.{NS}.{name}": label for name, label in NAMES.items()}
    lang |= {f"warp.text.{n}": text for n, text in WARP_TEXT.items()}
    LANG.write_text(json.dumps(dict(sorted(lang.items())), indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def main():
    CONTENT.mkdir(parents=True, exist_ok=True)
    for name in EFFECTS:
        (CONTENT / f"{name}.json").write_text(json.dumps(effect_data(name), indent=2) + "\n", encoding="utf-8", newline="\n")
        base, fg, kind = EFFECTS[name][2]
        icon(name, base, fg, kind)
    merge_lang()


if __name__ == "__main__":
    main()
