#!/usr/bin/env python3
"""Draw the minor demon grunt and guardian entity textures (128 x 64, box UV) and the simple_trans_circle block (64 x 64).

Everything is drawn in code from palettes and shapes below; no original PNG is read. Run from the repository root:
  python mods/blood_magic/art/gen_grunts.py
Writes content/assets/blood_magic/textures/entity/minor_demon_grunt*.png and textures/block/simple_trans_circle.png.
"""
import math
import os
import random

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
MOD = os.path.normpath(os.path.join(HERE, ".."))
ENTITY_DIR = os.path.join(MOD, "content", "assets", "blood_magic", "textures", "entity")
BLOCK_DIR = os.path.join(MOD, "content", "assets", "blood_magic", "textures", "block")

W, H = 128, 64

# One hue per element, four tones dark to light (dithered between neighbours).
RAMPS = {
    "plain": [(36, 10, 12), (86, 22, 24), (130, 42, 38), (176, 72, 56)],
    "fire": [(60, 14, 4), (134, 40, 10), (200, 90, 20), (244, 150, 48)],
    "ice": [(22, 40, 70), (58, 98, 140), (110, 160, 200), (170, 216, 240)],
    "earth": [(38, 30, 24), (74, 60, 48), (112, 96, 76), (150, 130, 104)],
    "wind": [(14, 52, 46), (36, 98, 84), (66, 150, 128), (126, 200, 172)],
}
EYES = {"plain": (255, 210, 60), "fire": (255, 250, 160), "ice": (210, 245, 255),
        "earth": (255, 200, 110), "wind": (200, 255, 220)}
MARK = {"plain": None, "fire": (255, 236, 90), "ice": (240, 252, 255),
        "earth": (40, 34, 30), "wind": (230, 255, 240)}
IRON = [(30, 32, 38), (60, 64, 72), (96, 100, 108), (140, 146, 156)]
BONE = (226, 214, 182)
BONE_DARK = (150, 136, 108)
GOLD = (214, 172, 66)
DARK = (18, 8, 8)

# Box UV faces for a w x h x d box at (u, v): name -> (x, y, width, height).
def box_faces(u, v, w, h, d):
    return {
        "top": (u + d, v, w, d),
        "bottom": (u + d + w, v, w, d),
        "right": (u, v + d, d, h),
        "front": (u + d, v + d, w, h),
        "left": (u + d + w, v + d, d, h),
        "back": (u + 2 * d + w, v + d, w, h),
    }


# Parts: name -> (uv box, size w, h, d, shade ramp index per face).
BODY = {
    "head": ((0, 0), 8, 8, 8),
    "chest": ((16, 16), 10, 7, 7),
    "midriff": ((16, 33), 8, 5, 4),
    "arm": ((50, 16), 4, 12, 4),
    "leg": ((0, 16), 4, 12, 4),
    "belt": ((16, 43), 4, 3, 1),
}
GUARD = {
    "helmet": ((67, 0), 9, 9, 9),
    "claw": ((67, 23), 2, 6, 5),
    "shoulder": ((67, 35), 5, 4, 5),
    "bar": ((67, 20), 14, 1, 1),
}
FACE_TONE = {"top": 3, "front": 2, "right": 1, "left": 1, "back": 1, "bottom": 0}


def ramp_pick(rng, ramp, idx):
    """A dithered tone: about a third of the pixels take the next lighter tone in a checker pattern."""
    return ramp[min(idx + 1, len(ramp) - 1)] if rng.random() < 0.2 else ramp[idx]


def mark_at(elem, rng, lx, ly, face, part):
    """Element marks on body parts: embers, frost, stone cracks, swirls. Returns a colour or None."""
    if elem == "fire" and rng.random() < 0.03:
        return MARK["fire"]
    if elem == "ice" and rng.random() < 0.03:
        return MARK["ice"]
    if elem == "earth" and (lx * 7 + ly * 3) % 23 in (0, 1) and rng.random() < 0.7:
        return MARK["earth"]
    if elem == "wind" and face == "front" and (lx + 2 * ly) % 9 in (0, 1) and rng.random() < 0.5:
        return MARK["wind"]
    return None


def paint_rect(img, rect, ramp, tone, rng, deco):
    x0, y0, w, h = rect
    for ly in range(h):
        for lx in range(w):
            c = deco(lx, ly, w, h) if deco else None
            img.putpixel((x0 + lx, y0 + ly), c or ramp_pick(rng, ramp, tone))


def paint_box(img, uv, w, h, d, ramp, rng, face_deco, elem):
    """Paint every face of one box. face_deco(face, lx, ly, fw, fh) -> colour or None."""
    faces = box_faces(uv[0], uv[1], w, h, d)
    for face, rect in faces.items():
        def deco(lx, ly, fw, fh, face=face):
            c = face_deco(face, lx, ly, fw, fh) if face_deco else None
            if c is None and elem is not None and face in ("front", "right", "left", "top"):
                c = mark_at(elem, rng, lx, ly, face, None)
            return c
        paint_rect(img, rect, ramp, FACE_TONE[face], rng, deco)


def head_face(elem, skin_eye):
    def deco(face, lx, ly, fw, fh):
        if face != "front":
            if face == "top" and lx in (0, 1, fw - 2, fw - 1) and ly < 3:
                return BONE if ly == 0 else BONE_DARK  # horns on the top corners
            return None
        # Brow, eyes with pupils, nose, toothed mouth.
        if ly == 1 and 1 <= lx <= 6:
            return DARK
        if ly in (2, 3) and lx in (1, 2, 5, 6):
            return DARK if lx in (2, 5) and ly == 3 else skin_eye
        if ly == 5 and lx == 3:
            return DARK
        if ly == 6 and 1 <= lx <= 6:
            return BONE if lx % 2 == 0 else DARK
        if ly == 7 and lx in (0, 7):
            return BONE_DARK
        return None
    return deco


def chest_face(face, lx, ly, fw, fh):
    if face != "front":
        return None
    if lx == fw // 2 and 1 <= ly <= fh - 2:
        return DARK  # sternum seam
    if ly in (1, 4) and lx in (2, 3, 6, 7):
        return GOLD if (lx + ly) % 2 else None  # rivets on the plate edge
    return None


def belt_face(face, lx, ly, fw, fh):
    if face == "front" and lx == 1 and ly == 1:
        return GOLD  # buckle
    return None


def midriff_face(face, lx, ly, fw, fh):
    if face == "front" and ly == fh - 1:
        return DARK  # belt band
    return None


def draw_grunt(img, elem, rng, guardian):
    ramp = RAMPS[elem]
    eye = EYES[elem]
    paint_box(img, BODY["head"][0], 8, 8, 8, ramp, rng, head_face(elem, eye), elem)
    paint_box(img, BODY["chest"][0], 10, 7, 7, ramp, rng, chest_face, elem)
    paint_box(img, BODY["midriff"][0], 8, 5, 4, ramp, rng, midriff_face, elem)
    paint_box(img, BODY["arm"][0], 4, 12, 4, ramp, rng, None, elem)
    paint_box(img, BODY["leg"][0], 4, 12, 4, ramp, rng, None, elem)
    paint_box(img, BODY["belt"][0], 4, 3, 1, ramp, rng, belt_face, None)
    if not guardian:
        return
    # Helmet: iron, with a dark brow slit that carries the element's eye colour.
    def helmet_face(face, lx, ly, fw, fh):
        if face == "front" and ly == 3 and 2 <= lx <= 6:
            return eye if lx in (2, 6) else DARK
        if face == "top" and ly in (3, 4) and lx in (3, 4, 5):
            return DARK
        return None
    paint_iron(img, GUARD["helmet"][0], 9, 9, 9, rng, helmet_face)
    paint_iron(img, GUARD["claw"][0], 2, 6, 5, rng, None, bone=True)
    paint_iron(img, GUARD["shoulder"][0], 5, 4, 5, rng, rivet_face)
    paint_iron(img, GUARD["bar"][0], 14, 1, 1, rng, None)


def rivet_face(face, lx, ly, fw, fh):
    return GOLD if face == "top" and lx in (0, fw - 1) and ly in (0, fh - 1) else None


def paint_iron(img, uv, w, h, d, rng, face_deco, bone=False):
    for face, rect in box_faces(uv[0], uv[1], w, h, d).items():
        tone = FACE_TONE[face]
        ramp = [BONE_DARK, BONE] if bone else IRON
        if bone:
            ramp = [BONE_DARK, BONE_DARK, BONE, BONE]

        def deco(lx, ly, fw, fh, face=face):
            return face_deco(face, lx, ly, fw, fh) if face_deco else None
        if bone:
            paint_rect(img, rect, ramp, min(tone, 3) // 2 + 1, rng, deco)
        else:
            paint_rect(img, rect, ramp, min(tone, 3), rng, deco)


def grunt_image(elem, guardian):
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    rng = random.Random(f"{elem}-{guardian}")
    draw_grunt(img, elem, rng, guardian)
    return img


def trans_circle():
    """A square 64 x 64 alchemical circle on transparent: gold rings, a red hexagram, rune ticks and dots."""
    n = 64
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    c = (n - 1) / 2
    gold = (226, 182, 74, 255)
    red = (176, 36, 40, 255)
    dark = (72, 20, 24, 255)

    def ring(r, col, width=1):
        d.ellipse([c - r, c - r, c + r, c + r], outline=col, width=width)

    ring(31, gold, 2)
    ring(28, dark)
    ring(22, gold)
    ring(12, gold)
    # Ticks between the outer rings and dots on the outer ring at every 30 degrees.
    for k in range(12):
        a = math.radians(k * 30)
        d.line([(c + 23 * math.cos(a), c + 23 * math.sin(a)), (c + 27 * math.cos(a), c + 27 * math.sin(a))], fill=gold)
        d.point((c + 29.5 * math.cos(a), c + 29.5 * math.sin(a)), fill=gold)
    # Hexagram from two triangles of radius 20.
    for start in (-90, 90):
        pts = [(c + 20 * math.cos(math.radians(start + 120 * i)), c + 20 * math.sin(math.radians(start + 120 * i)))
               for i in range(3)]
        d.polygon(pts, outline=red)
    # Rune strokes between the hexagram and the inner ring.
    for k in range(8):
        a = math.radians(k * 45 + 22.5)
        d.line([(c + 13 * math.cos(a), c + 13 * math.sin(a)), (c + 17 * math.cos(a), c + 17 * math.sin(a))], fill=red)
        d.point((c + 15 * math.cos(a + 0.3), c + 15 * math.sin(a + 0.3)), fill=gold)
    # Centre: a small diamond with a point.
    d.polygon([(c, c - 4), (c + 4, c), (c, c + 4), (c - 4, c)], outline=gold, fill=dark)
    d.point((c, c), fill=red)
    return img


def contact_sheet(items, path, scale=3):
    """items: list of (label, image). Lays them on a grey sheet at scale for review."""
    cols = 5
    cell_w, cell_h = W * scale + 8, H * scale + 8
    rows = (len(items) + cols - 1) // cols
    sheet = Image.new("RGBA", (cols * cell_w, rows * cell_h + 80), (120, 120, 120, 255))
    for i, (_, im) in enumerate(items):
        big = im.resize((im.width * scale, im.height * scale), Image.NEAREST)
        x, y = (i % cols) * cell_w + 4, (i // cols) * cell_h + 4
        sheet.alpha_composite(big, (x, y))
    sheet.save(path)


def main():
    os.makedirs(ENTITY_DIR, exist_ok=True)
    os.makedirs(BLOCK_DIR, exist_ok=True)
    out = []
    for elem in RAMPS:
        name = "minor_demon_grunt" + ("" if elem == "plain" else "_" + elem)
        img = grunt_image(elem, guardian=False)
        img.save(os.path.join(ENTITY_DIR, name + ".png"))
        out.append((name, img))
    for elem in RAMPS:
        name = "minor_demon_grunt_guardian" + ("" if elem == "plain" else "_" + elem)
        img = grunt_image(elem, guardian=True)
        img.save(os.path.join(ENTITY_DIR, name + ".png"))
        out.append((name, img))
    circle = trans_circle()
    circle.save(os.path.join(BLOCK_DIR, "simple_trans_circle.png"))
    out.append(("simple_trans_circle", circle))
    sheet = os.path.join(MOD, "..", "..", "tmp", "qa", "blood-magic-grunt-art.png")
    os.makedirs(os.path.dirname(sheet), exist_ok=True)
    contact_sheet(out, os.path.normpath(sheet))
    print("wrote", len(out), "textures; sheet", os.path.normpath(sheet))


if __name__ == "__main__":
    main()
