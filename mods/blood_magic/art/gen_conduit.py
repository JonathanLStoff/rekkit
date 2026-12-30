#!/usr/bin/env python3
"""Draw the spell conduit's texture (64 x 32, box UV): a violet pipe held by an iron cage.

Everything is drawn in code from the palettes and boxes below; no original PNG is read. Run from the repository root:
  python mods/blood_magic/art/gen_conduit.py
Writes content/assets/blood_magic/textures/block/spell_conduit_side.png.
"""
import os
import random

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(
    os.path.join(HERE, "..", "content", "assets", "blood_magic", "textures", "block", "spell_conduit_side.png")
)

# Four tones each, dark to light.
VIOLET = [(44, 16, 84), (68, 30, 122), (92, 48, 156), (134, 88, 198)]
IRON = [(92, 98, 100), (122, 128, 128), (148, 154, 152), (180, 186, 184)]
DARK = [(26, 30, 32), (38, 44, 46), (52, 60, 62), (72, 82, 84)]
GLOW = [(110, 12, 20), (190, 30, 34)]


def box_faces(u, v, w, h, d):
    """Box UV faces for a w x h x d box at (u, v): name -> (x, y, width, height)."""
    return {
        "top": (u + d, v, w, d),
        "bottom": (u + d + w, v, w, d),
        "right": (u, v + d, d, h),
        "front": (u + d, v + d, w, h),
        "left": (u + d + w, v + d, d, h),
        "back": (u + 2 * d + w, v + d, w, h),
    }


def face(put, rng, rect, ramp):
    """A shaded plate: light top and left edge, dark bottom and right edge, two mottled tones inside."""
    x, y, w, h = rect
    for j in range(h):
        for i in range(w):
            if j == h - 1 or i == w - 1:
                tone = 0
            elif j == 0 or i == 0:
                tone = 3
            else:
                tone = rng.choice((1, 2, 2))
            put(x + i, y + j, ramp[tone])


def pipe(put, rng, faces, open_end, along_x):
    """The violet pipe: a bright vein along each side and a glowing mouth on its open end."""
    for name, rect in faces.items():
        x, y, w, h = rect
        face(put, rng, rect, VIOLET)
        if name == open_end:
            for i, j in ((1, 1), (2, 1), (1, 2), (2, 2)):
                put(x + i, y + j, GLOW[(i + j) % 2])
        elif w != h:
            for k in range(1, max(w, h) - 1):
                if k % 4 != 3:
                    put(*((x + k, y + 1) if w > h else (x + 1, y + k)), VIOLET[3])
        if along_x is False and name == "top":
            put(x + 1, y + h - 2, GLOW[1])


def bar(put, rng, faces):
    """An iron bar: a light and a dark row, with a rivet every fourth pixel."""
    for x, y, w, h in faces.values():
        for j in range(h):
            for i in range(w):
                light = (j if w >= h else i) == 0
                tone = rng.choice((2, 2, 3)) if light else rng.choice((0, 1, 1))
                if max(w, h) > 2 and (i if w >= h else j) % 4 == 2 and light:
                    tone = 0
                put(x + i, y + j, IRON[tone])


def main():
    rng = random.Random(1710)
    image = Image.new("RGBA", (64, 32), (0, 0, 0, 0))

    def put(x, y, colour):
        image.putpixel((x, y), (*colour, 255))

    pipe(put, rng, box_faces(0, 0, 4, 4, 10), "front", False)
    pipe(put, rng, box_faces(18, 0, 6, 4, 4), "left", True)
    bar(put, rng, box_faces(0, 17, 2, 2, 13))
    bar(put, rng, box_faces(29, 10, 13, 2, 2))
    for rect in box_faces(40, 0, 3, 3, 3).values():
        face(put, rng, rect, DARK)
        put(rect[0] + 1, rect[1] + 1, VIOLET[3])
    image.save(OUT)


if __name__ == "__main__":
    main()
