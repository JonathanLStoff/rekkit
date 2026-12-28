#!/usr/bin/env python3
"""Writes the held gun's item models from the box data in art/models/.

Run from anywhere: `py -3 mods/gravrust_gun/gen_models.py` (`--check` writes
nothing and fails when a file is out of date). Never edit the written files.
Spec: "Held gun model files" and "Held gun poses" in planning/mods/gravrust_gun.md.
"""

import json
import math
import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
PARTS = HERE / "art" / "models"
ASSETS = HERE / "content" / "assets" / "gravrust_gun"
OUT = ASSETS / "models" / "item"

VIEWS = ("first", "third")

# How far the glow's boxes stand off the gun's, in pixels, so they do not flicker.
GLOW_GROWTH = 0.01

# Per gun model: its textures (`_glow`: drawn over it at full light), and per view the pose (rotation in degrees,
# scale, translation of the model's own origin in blocks).
MODELS = {
    "simple": {
        "normal": "gravrust_gun:item/model_normal",
        "supercharged": "gravrust_gun:item/model_supercharged",
        "poses": {
            "first": ((159.23, 86.85, 25.79), (0.6, 0.6, 0.6), (0.0255, 0.9176, 0.1025)),
            "third": ((92.39, -82.58, -92.29), (-0.9375, 0.9375, 0.9375), (-0.1942, 1.3437, -0.0910)),
        },
    },
    "fancy": {
        "normal": "gravrust_gun:item/gg_grav",
        "supercharged": "gravrust_gun:item/gg_supergrav",
        "normal_glow": "gravrust_gun:item/gg_grav_glow",
        "supercharged_glow": "gravrust_gun:item/gg_supergrav_glow",
        "poses": {
            "first": ((-48.34, 86.57, -127.22), (0.42, 0.42, 0.42), (-0.1648, 0.1646, 0.4380)),
            "third": ((84.62, -80.92, -99.98), (-0.6563, 0.6563, 0.6563), (-0.0088, 0.0286, -0.0461)),
        },
    },
}


def num(value):
    """Rounded, and whole numbers without a decimal point."""
    value = round(value, 4)
    return int(value) if value == int(value) else value


def rotate(degrees, vector):
    """Rx * Ry * Rz * vector, the order of a display rotation."""
    x, y, z = vector
    ax, ay, az = (math.radians(d) for d in degrees)
    x, y = x * math.cos(az) - y * math.sin(az), x * math.sin(az) + y * math.cos(az)
    x, z = x * math.cos(ay) + z * math.sin(ay), -x * math.sin(ay) + z * math.cos(ay)
    y, z = y * math.cos(ax) - z * math.sin(ax), y * math.sin(ax) + z * math.cos(ax)
    return x, y, z


def centre_offset(boxes):
    """The offset that puts the middle of all the boxes at 8, 8, 8."""
    offset = []
    for axis in range(3):
        low = min(b["pivot"][axis] + b["box"][axis] for b in boxes)
        high = max(b["pivot"][axis] + b["box"][axis] + b["box"][axis + 3] for b in boxes)
        offset.append(8 - (low + high) / 2)
    return offset


def faces(box, texture_size):
    """The old box unwrap as face UVs.

    Old models have y pointing down, so the side faces are upside down in
    today's terms (both UV axes swapped) and the up face is flipped in v.
    """
    u, v = box["tex"]
    w, h, d = box["box"][3:]
    rects = {  # u1, v1, u2, v2 in the direction today's face reads them
        "west": (u + d, v + d + h, u, v + d),
        "north": (u + d + w, v + d + h, u + d, v + d),
        "east": (u + d + w + d, v + d + h, u + d + w, v + d),
        "south": (u + d + w + d + w, v + d + h, u + d + w + d, v + d),
        "down": (u + d, v, u + d + w, v + d),
        "up": (u + d + w, v + d, u + d + w + w, v),
    }
    if box["mirror"]:
        rects = {side: (u2, v1, u1, v2) for side, (u1, v1, u2, v2) in rects.items()}
        rects["west"], rects["east"] = rects["east"], rects["west"]
    tw, th = texture_size
    return {
        side: {
            "uv": [num(u1 * 16 / tw), num(v1 * 16 / th), num(u2 * 16 / tw), num(v2 * 16 / th)],
            "texture": "#gun",
        }
        for side, (u1, v1, u2, v2) in rects.items()
    }


def element(box, offset, texture_size):
    pivot = [p + o for p, o in zip(box["pivot"], offset)]
    low = [p + b for p, b in zip(pivot, box["box"][:3])]
    high = [l + s for l, s in zip(low, box["box"][3:])]
    if min(low) < -16 or max(high) > 32:
        sys.exit(f"{box['part']}: {low} to {high} is outside -16 to 32")
    result = {"name": box["part"], "from": [num(n) for n in low], "to": [num(n) for n in high]}
    if any(box["rot"]):
        x, y, z = (num(math.degrees(r)) for r in box["rot"])
        result["rotation"] = {"x": x, "y": y, "z": z, "origin": [num(n) for n in pivot]}
    result["faces"] = faces(box, texture_size)
    return result


def opaque_pixels(texture, size):
    """The (x, y) of every pixel that is not clear, of an 8-bit RGBA PNG."""
    path = ASSETS / "textures" / f"{texture.split(':')[1]}.png"
    data = path.read_bytes()
    width, height, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", data[16:29])
    if [width, height] != size or (depth, colour, interlace) != (8, 6, 0):
        sys.exit(f"{path.name}: must be a {size[0]}x{size[1]} 8-bit RGBA PNG, not interlaced")
    packed, at = b"", 8
    while at < len(data):
        length = struct.unpack(">I", data[at : at + 4])[0]
        if data[at + 4 : at + 8] == b"IDAT":
            packed += data[at + 8 : at + 8 + length]
        at += length + 12
    raw, stride = zlib.decompress(packed), width * 4
    above, pixels = bytearray(stride), set()
    for y in range(height):
        start = y * (stride + 1)
        kind, row = raw[start], bytearray(raw[start + 1 : start + 1 + stride])
        for i in range(stride):
            left = row[i - 4] if i >= 4 else 0
            corner = above[i - 4] if i >= 4 else 0
            up = above[i]
            guess = left + up - corner
            paeth = min((left, up, corner), key=lambda n: abs(guess - n))
            row[i] = (row[i] + (0, left, up, (left + up) // 2, paeth)[kind]) & 255
        pixels.update((x, y) for x in range(width) if row[x * 4 + 3])
        above = row
    return pixels


def glow_element(gun, opaque, texture_size):
    """The element again in the glow texture; None when no face has a glow pixel."""
    lit = {}
    for side, face in gun["faces"].items():
        u1, v1, u2, v2 = (
            round(n * size / 16) for n, size in zip(face["uv"], texture_size * 2)
        )
        if any(
            (x, y) in opaque
            for x in range(min(u1, u2), max(u1, u2))
            for y in range(min(v1, v2), max(v1, v2))
        ):
            lit[side] = {"uv": face["uv"], "texture": "#glow"}
    if not lit:
        return None
    return {
        **gun,
        "name": f"{gun['name']}_glow",
        "from": [num(n - GLOW_GROWTH) for n in gun["from"]],
        "to": [num(n + GLOW_GROWTH) for n in gun["to"]],
        "shade": False,
        "light_emission": 15,
        "faces": lit,
    }


def textures(model, variant):
    result = {"gun": model[variant], "particle": model[variant]}
    if f"{variant}_glow" in model:
        result["glow"] = model[f"{variant}_glow"]
    return result


def display(poses, offset):
    """Both hands get the same entry: the engine mirrors the left one."""
    entries = {}
    for view in VIEWS:
        rotation, scale, origin = poses[view]
        moved = rotate(rotation, [s * (c / 16 - 0.5) for s, c in zip(scale, offset)])
        translation = [16 * (t - m) for t, m in zip(origin, moved)]
        if max(map(abs, translation)) > 80:
            sys.exit(f"{view} person translation {translation} is over 80")
        for hand in ("righthand", "lefthand"):
            entries[f"{view}person_{hand}"] = {
                "rotation": list(rotation),
                "translation": [num(n) for n in translation],
                "scale": list(scale),
            }
    return entries


def generate():
    """File name to model, for every gun model."""
    files = {}
    for name, model in MODELS.items():
        data = json.loads((PARTS / f"{name}.json").read_text(encoding="utf-8"))
        size = data["texture_size"]
        offset = centre_offset(data["boxes"])
        # The supercharged file shares the elements, so a face stays if either glows.
        opaque = set()
        for variant in ("normal_glow", "supercharged_glow"):
            if variant in model:
                opaque |= opaque_pixels(model[variant], size)
        for view in VIEWS:
            file = f"held_{name}_{view}"
            elements = [
                element(box, offset, size)
                for box in data["boxes"]
                if box["view"] in ("both", view)
            ]
            glow = [glow_element(gun, opaque, size) for gun in elements]
            files[f"{file}.json"] = {
                "textures": textures(model, "normal"),
                "elements": elements + [lit for lit in glow if lit],
                "display": display(model["poses"], offset),
            }
            files[f"supercharged_{file}.json"] = {
                "parent": f"gravrust_gun:item/{file}",
                "textures": textures(model, "supercharged"),
            }
    return files


def main():
    check = "--check" in sys.argv[1:]
    stale = []
    for name, model in generate().items():
        path = OUT / name
        text = (json.dumps(model, indent=2) + "\n").encode("utf-8")
        if path.exists() and path.read_bytes().replace(b"\r\n", b"\n") == text:
            continue
        stale.append(name)
        if not check:
            path.write_bytes(text)
    print(("out of date: " if check else "wrote: ") + (", ".join(stale) or "nothing"))
    return 1 if check and stale else 0


if __name__ == "__main__":
    sys.exit(main())
