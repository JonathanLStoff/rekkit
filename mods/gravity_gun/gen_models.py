#!/usr/bin/env python3
"""Writes the held gun's item models from the box data in art/models/.

Run from anywhere: `py -3 mods/gravity_gun/gen_models.py` (`--check` writes
nothing and fails when a file is out of date). Never edit the written files.
Spec: "Held gun model files" and "Held gun poses" in planning/mods/gravity_gun.md.
"""

import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PARTS = HERE / "art" / "models"
OUT = HERE / "content" / "assets" / "gravity_gun" / "models" / "item"

VIEWS = ("first", "third")

# Per gun model: its textures, and per view the pose (rotation in degrees,
# scale, translation of the model's own origin in blocks).
MODELS = {
    "simple": {
        "normal": "gravity_gun:item/model_normal",
        "supercharged": "gravity_gun:item/model_supercharged",
        "poses": {
            "first": ((159.23, 86.85, 25.79), (0.6, 0.6, 0.6), (0.0255, 0.9176, 0.1025)),
            "third": ((92.39, -82.58, -92.29), (-0.9375, 0.9375, 0.9375), (-0.1942, 1.3437, -0.0910)),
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
        offset = centre_offset(data["boxes"])
        for view in VIEWS:
            file = f"held_{name}_{view}"
            files[f"{file}.json"] = {
                "textures": {"gun": model["normal"], "particle": model["normal"]},
                "elements": [
                    element(box, offset, data["texture_size"])
                    for box in data["boxes"]
                    if box["view"] in ("both", view)
                ],
                "display": display(model["poses"], offset),
            }
            files[f"supercharged_{file}.json"] = {
                "parent": f"gravity_gun:item/{file}",
                "textures": {"gun": model["supercharged"], "particle": model["supercharged"]},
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
