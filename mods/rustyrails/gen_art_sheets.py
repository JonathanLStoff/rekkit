#!/usr/bin/env python3
"""Draw rustyrails' textures that are not 16 x 16 (cart, engine and armour sheets) and synthesise its whistles.

Like gen_art.py, all from shapes and colours written here: no original file is read. Boxes unwrap as ModelBox does.

    python gen_art_sheets.py
"""
import json
import math
import random
import subprocess
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parent
ASSETS = MOD / "content/assets/rustyrails"
CLEAR = (0, 0, 0, 0)


def rgb(c, f=1.0):
    return tuple(max(0, min(255, round(int(c[i:i + 2], 16) * f))) for i in (1, 3, 5)) + (255,)


class Sheet:
    def __init__(self, name, w, h):
        self.name, self.img, self.rng = name, Image.new("RGBA", (w, h), CLEAR), random.Random(name)

    def box(self, u, v, w, h, d, paint, only=None):
        """paint(face, x, y, W, H) gives each pixel's colour, or None to leave it clear."""
        faces = {"west": (u, v + d, d, h), "north": (u + d, v + d, w, h), "east": (u + d + w, v + d, d, h),
                 "south": (u + 2 * d + w, v + d, w, h), "up": (u + d, v, w, d), "down": (u + d + w, v, w, d)}
        for face, (fx, fy, fw, fh) in faces.items():
            if only and face not in only:
                continue
            for y in range(fh):
                for x in range(fw):
                    c = paint(face, x, y, fw, fh)
                    if c is not None:
                        self.img.putpixel((fx + x, fy + y), c)

    def save(self):
        self.img.save(ASSETS / "textures" / f"{self.name}.png")
        return f"textures/{self.name}.png"


def panelled(base, seam=8, rivets=True):
    """Riveted metal panels, lit along the top and left of each."""
    def paint(face, x, y, w, h):
        px, py = x % seam, y % seam
        edge = x in (0, w - 1) or y in (0, h - 1)
        f = .82 if edge else .9 if px == seam - 1 or py == seam - 1 else 1.05 if px == 0 or py == 0 else 1
        if rivets and px in (1, seam - 3) and py in (1, seam - 3) and not edge:
            f = .86
        return rgb(base, f * (.94 if face == "down" else 1.03 if face == "up" else 1))
    return paint


def louvres(ink, under, x0, y0, x1, y1):
    """Vent slots over another paint, on the long sides."""
    def paint(face, x, y, w, h):
        if face in ("north", "south") and x0 <= x <= x1 and y0 <= y <= y1:
            return rgb(ink, .7 if (y - y0) % 3 == 0 else 1.15 if (y - y0) % 3 == 1 else 1)
        return under(face, x, y, w, h)
    return paint


FIRE = ("#5a1006", "#b8300a", "#ee7a10", "#ffcc34")


def bore(name, tooth):
    """uvs and sizes: gen_carts.py BORE_PARTS, FURNACE and HEAD."""
    s = Sheet(f"block/{name}", 256, 256)
    white, blue = panelled("#dcdcda"), panelled("#0f569c", 16)

    def deck(face, x, y, w, h):
        return rgb("#4e4f51", 1.12 if (x + y) % 6 == 0 and face == "up" else .85 if (x + y) % 6 == 3 else 1)

    def rear(face, x, y, w, h):
        if face in ("north", "south") and 3 <= y <= h - 4 and (3 <= x <= 18 or 23 <= x <= 38):
            edge = x in (3, 18, 23, 38) or y in (3, h - 4)
            return rgb("#0a3a70" if edge else "#0f569c", 1 if edge or y % 3 else .8)
        if face == "up" and 4 <= x <= w - 5 and 5 <= y <= h - 6:
            return rgb("#0f569c", .74 if x % 4 == 0 else 1)
        return white(face, x, y, w, h)

    def frame(face, x, y, w, h):
        if face in ("west", "east"):  # the bearing the cutting head turns on
            r = math.hypot(x - w / 2 + .5, y - h / 2 + .5)
            if r < 20:
                return rgb("#c9cbcd" if r > 18.4 or r < 3 else "#0f569c", .86 if int(r) % 6 == 0 and r > 3 else 1)
        if face in ("north", "south") and (y < 6 or y >= h - 6) and 8 <= x < w - 8:
            return blue(face, x, y, w, h)
        return white(face, x, y, w, h)

    def furnace(face, x, y, w, h):
        if face in ("north", "south") and 6 <= y <= 12 and 4 <= x <= w - 5:
            return blue(face, x, y, w, h)
        return white(face, x, y, w, h)

    def stack(face, x, y, w, h):
        return rgb("#141414") if face == "up" and x in (1, 2) and y in (1, 2) else rgb("#58595b", 1.2 if y == 0 else 1.08 if x == 0 else .9 if x == w - 1 else 1)

    def grate(lit):
        def paint(face, x, y, w, h):
            if face in ("north", "south") and 3 <= x <= 12 and y in (3, 4, 7, 8, 11, 12):
                return rgb(FIRE[1 + (x * 3 + y) % 3]) if lit else rgb("#262728", .8 if y % 4 == 3 else 1)
            return white(face, x, y, w, h)
        return paint

    def head(face, x, y, w, h):
        if face not in ("west", "east"):
            return rgb("#0c4a88")
        dx, dy = x - 15.5, y - 15.5
        r, a = math.hypot(dx, dy), math.atan2(dy, dx)
        if r < 3:
            return rgb("#c9cbcd", .8 if r > 2 else 1)
        arm = min(abs((a - math.radians(45 * k + 22.5) + math.pi) % (2 * math.pi) - math.pi) for k in range(8)) * r
        if arm < 1.1 and int(r) % 4 in (0, 1) and r < 15.4:
            return rgb(tooth, 1.1 if int(r) % 4 == 0 else .82)
        return rgb("#0a3a70" if r > 15.4 or arm < 2 else "#0f569c", 1.05 if dx + dy < 0 else .95)

    s.box(0, 0, 80, 2, 16, deck)
    s.box(0, 18, 42, 24, 24, rear)
    s.box(96, 18, 32, 43, 48, frame)
    s.box(99, 112, 24, 32, 32, furnace)
    s.box(74, 66, 4, 16, 4, stack)
    s.box(0, 66, 16, 16, 2, grate(False))
    s.box(37, 66, 16, 16, 2, grate(True))
    s.box(59, 78, 2, 32, 32, head)
    return s.save()


def locomotive():
    """Three passes over the same boxes: the body, the frame, the fire behind the cab's windows (which pass one leaves open)."""
    body, frame, glow = (Sheet(f"block/cart_loco_steam_{k}", 128, 64) for k in (1, 2, 3))
    iron, steel = "#b2b4b6", "#c2c3c4"

    def window(x, y):
        return (3 <= x <= 6 or 9 <= x <= 12) and 3 <= y <= 5

    def wheels(face, x, y, w, h):
        return rgb("#3a3b3d" if x % 6 in (0, 5) else "#77797c")

    def boiler(face, x, y, w, h):
        if face in ("north", "south") or face in ("up", "down"):
            hoop = x in (2, 8, 13)
            return rgb("#8d8f92" if hoop else iron, 1.08 if y < 3 and not hoop else .9 if y > h - 3 else 1)
        r = math.hypot(x - w / 2 + .5, y - h / 2 + .5)  # smokebox door
        return rgb("#8d8f92" if 3.6 < r < 4.8 else "#6e7073" if r < 1 else iron)

    def cab(face, x, y, w, h):
        if face in ("west", "east"):
            if window(x, y):
                return None
            if (2 <= x <= 7 or 8 <= x <= 13) and 2 <= y <= 6:
                return rgb("#7c7e81")
        return rgb(iron, .82 if x in (0, w - 1) or y in (0, h - 1) else 1.04 if face == "up" else 1)

    body.box(1, 23, 23, 2, 16, wheels)
    body.box(67, 38, 16, 11, 14, boiler)
    body.box(81, 8, 7, 12, 16, cab)
    body.box(49, 43, 4, 6, 4, lambda f, x, y, w, h: rgb("#2b2c2e") if f == "up" and x in (1, 2) and y in (1, 2) else rgb("#8d8f92", 1.15 if y == 0 else 1))
    body.box(23, 43, 6, 2, 6, lambda f, x, y, w, h: rgb("#c9cbcd", .85 if x in (0, w - 1) or y in (0, h - 1) else 1.05))
    frame.box(1, 1, 25, 2, 18, lambda f, x, y, w, h: rgb(steel, .84 if x in (0, w - 1) or y in (0, h - 1) else .95 if x % 5 == 0 else 1))
    frame.box(1, 43, 3, 5, 12, lambda f, x, y, w, h: rgb("#828487" if f in ("west", "east") and x % 2 and y > 0 else steel))
    glow.box(81, 8, 7, 12, 16, lambda f, x, y, w, h: rgb(FIRE[y - 3 + (x % 3 == 1)]) if window(x, y) else None, ("west", "east"))
    return [s.save() for s in (body, frame, glow)]


# The base (gen_blocks.py), then the moving frame's three boxes and the piston (hooks/src/glue/engines.rs).
ENGINE_BOXES = [(1, 1, 16, 4, 16), (65, 1, 12, 4, 12), (1, 23, 6, 4, 16), (1, 45, 16, 4, 6), (32, 24, 10, 2, 10)]
TRUNKS = {"#2449e0": (1, 57), "#1a9c26": (35, 57), "#f2bc2c": (69, 57), "#ee6a12": (1, 79), "#dc1814": (35, 79)}


def engine(kind, metal):
    s = Sheet(f"block/engine_steam_{kind}", 128, 128)

    def plate(face, x, y, w, h):
        rim = x in (0, w - 1) or y in (0, h - 1)
        if face in ("up", "down"):  # bolts at the corners, a bored ring in the middle
            r = math.hypot(x - w / 2 + .5, y - h / 2 + .5)
            if 5 < r < 6.2:
                return rgb(metal, .74)
            if x in (2, w - 3) and y in (2, h - 3):
                return rgb(metal, .62)
        return rgb(metal, 1.12 if y == 0 or x == 0 else .8 if rim else 1)

    for b in ENGINE_BOXES:
        s.box(*b, plate)
    s.img.paste(rgb(metal, .9), (32, 24, 38, 28))  # the piston's four small lugs share this patch
    for colour, (u, v) in TRUNKS.items():  # the bellows, whose colour tells the engine's heat
        def trunk(face, x, y, w, h, colour=colour):
            if face in ("up", "down"):
                return rgb(colour, 1.1 if 2 <= x <= 5 and 2 <= y <= 5 else .5)
            return rgb("#1d1e20") if y in (0, h - 1) or x in (0, w - 1) else rgb(colour, (1.2, 1, .7)[(x + 1) % 3])
        s.box(u, v, 8, 12, 8, trunk)
    return s.save()


STEEL = "#8e9093"


def armour_paint(base):
    def paint(face, x, y, w, h):
        rim = x in (0, w - 1) or y in (0, h - 1)
        return rgb(base, .56 if rim else 1.28 if x + y < (w + h) // 3 else .82 if x + y > (w + h) * 2 // 3 else 1)
    return paint


def armour():
    out, steel = [], armour_paint(STEEL)

    s = Sheet("entity/equipment/humanoid/steel", 64, 32)

    def helmet(face, x, y, w, h):
        if face == "down" or (face == "north" and y > 3 and 1 <= x <= 6 and not (x in (3, 4) and y == 4)) or (face in ("west", "east") and y > 4) or (face == "south" and y > 5):
            return None
        return steel(face, x, y, w, 5 if face != "up" else h)

    def chest(face, x, y, w, h):
        if face in ("up", "down") or (face == "north" and y < 2 and 2 <= x <= 5) or (y == h - 1 and x in (0, w - 1)) or y > 9:
            return None
        return rgb(STEEL, .6) if face in ("north", "south") and (y == 6 or x == 3 and 2 < y < 6) else steel(face, x, y, w, 10)

    s.box(0, 0, 8, 8, 8, helmet)
    s.box(16, 16, 8, 12, 4, chest)
    s.box(40, 16, 4, 12, 4, lambda f, x, y, w, h: steel(f, x, y, w, 5 if f != "up" else h) if f == "up" or (f != "down" and y < 5) else None)
    s.box(0, 16, 4, 12, 4, lambda f, x, y, w, h: steel(f, x, y - 7, w, 5) if f not in ("up", "down") and y >= 7 else steel(f, x, y, w, h) if f == "down" else None)
    out.append(s.save())

    s = Sheet("entity/equipment/humanoid_leggings/steel", 64, 32)
    s.box(0, 16, 4, 12, 4, lambda f, x, y, w, h: steel(f, x, y, w, 9 if f != "up" else h) if f == "up" or (f != "down" and y < 9) else None)
    s.box(16, 16, 8, 12, 4, lambda f, x, y, w, h: steel(f, x, y - 7, w, 5) if f not in ("up", "down") and y >= 7 else None)
    out.append(s.save())

    denim = "#4e7cc0"
    s = Sheet("entity/equipment/humanoid_leggings/overalls", 64, 32)

    def cloth(face, x, y, w, h):
        return rgb(denim, .9 if (x + 2 * y) % 5 == 0 else 1.06 if (x * 3 + y) % 7 == 0 else 1)

    def bib(face, x, y, w, h):
        if face == "north":
            if y < 5:
                return rgb("#e2b02c") if x in (2, 5) and y == 4 else cloth(face, x, y, w, h) if x in (2, 5) else None
            if y < 9:
                return (rgb(denim, .72) if y in (6, 8) and 3 <= x <= 4 else cloth(face, x, y, w, h)) if 1 <= x <= 6 else None
        elif face == "south" and y < 9:  # straps cross on the back
            return cloth(face, x, y, w, h) if x in (min(7, y), max(0, 7 - y)) else None
        elif face in ("up", "down"):
            return cloth(face, x, y, w, h) if face == "up" and x in (2, 5) else None
        return rgb(denim, .74) if y == 9 else cloth(face, x, y, w, h) if y > 8 else None

    s.box(0, 16, 4, 12, 4, lambda f, x, y, w, h: None if f == "down" else rgb(denim, .74) if y == h - 1 and f != "up" else cloth(f, x, y, w, h))
    s.box(16, 16, 8, 12, 4, bib)
    out.append(s.save())

    s = Sheet("entity/equipment/humanoid/goggles", 128, 64)  # twice the usual resolution

    def lenses(face, x, y, w, h):
        if face in ("up", "down"):
            return None
        if face == "north":
            for cx in (3.5, 11.5):
                r = math.hypot(x - cx, y - 7.5)
                if r < 3.1:
                    return rgb("#d6d8da" if x + y < cx + 7 else "#8f9194") if r > 2.2 else rgb("#8fb4dc" if x < cx and y < 7.5 else "#3f6ea8")
        if face == "south" and 6 <= x <= 9 and 6 <= y <= 9:  # buckle
            return rgb("#c9b88a") if x in (6, 9) or y in (6, 9) else rgb("#5a3f1e")
        return rgb("#6b4a24" if y == 7 else "#4e3517") if y in (7, 8) else None

    s.box(0, 0, 16, 16, 16, lenses)
    out.append(s.save())
    return out


# ---- the whistle: a chime of steam pipes, additive tones with a breath of noise ------------------------------------
# (file, seconds, pipe notes in Hz, [(start, end) of each blast])
WHISTLES = [("whistle1", 5.2, (311, 370, 466, 554), [(.05, 1.5), (1.8, 4.4)]),
            ("whistle2", 3.6, (294, 349, 440), [(.05, 2.8)]),
            ("whistle3", 3.9, (330, 392, 494, 587), [(.05, .7), (.95, 3.1)])]


def whistle(name, seconds, notes, blasts):
    env = "+".join(f"between(t,{a},{b + .6})*min(1,(t-{a})/0.12)*min(1,({b + .6}-t)/0.6)" for a, b in blasts)
    bend = "+".join(f"between(t,{a},{b + .6})*(1-0.05*exp(-(t-{a})*9))" for a, b in blasts)  # each blast slides up to pitch
    tone = "+".join(f"{.20 / k:.3f}*sin(2*PI*{n * k}*t*({bend})+0.6*sin(2*PI*5.5*t+{i}))" for i, n in enumerate(notes) for k in (1, 2, 3))
    out = ASSETS / f"sounds/locomotive/steam/{name}.ogg"
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "lavfi", "-i", f"aevalsrc='({env})*({tone})':s=48000:d={seconds}",
                    "-f", "lavfi", "-i", f"anoisesrc=color=pink:r=48000:d={seconds}:seed=7:a=0.5", "-filter_complex",
                    f"[1]highpass=f=900,volume='0.35*({env})':eval=frame[n];[0][n]amix=inputs=2:normalize=0,"
                    "aecho=0.8:0.6:70|160:0.25|0.14,alimiter=limit=0.8[o]",
                    "-map", "[o]", "-ac", "1", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "4", str(out)], check=True)
    return f"sounds/locomotive/steam/{name}.ogg"


def record(outs):
    path = MOD / "asset-map.json"
    amap = json.loads(path.read_text(encoding="utf-8"))
    entries = {g["out"]: g for g in amap.get("generated", [])}
    for out in outs:
        key = f"content/assets/rustyrails/{out}"
        entries[key] = {"source": "gen_art_sheets.py", "out": key, "origin": "generated"}
    for spec in json.loads((MOD / "art/gui.json").read_text(encoding="utf-8"))["screens"]:
        entries[spec["out"]] = {"source": "art/gui.json", "out": spec["out"], "origin": "generated", "method": "gui-art"}
    amap["generated"] = sorted(entries.values(), key=lambda g: g["out"])
    path.write_text(json.dumps(amap, indent=2) + "\n", encoding="utf-8")


def main():
    outs = [bore("cart_bore", "#d8dadc"), bore("cart_bore_iron", "#d8dadc"), bore("cart_bore_steel", "#85878a"),
            bore("cart_bore_diamond", "#5cf0e0"), *locomotive(), *armour()]
    outs += [engine("hobby", "#d29a2e"), engine("low", "#a2a4a7"), engine("high", "#606266")]
    outs += [whistle(*w) for w in WHISTLES]
    record(outs)
    print(f"{len(outs)} sheets and sounds written")


if __name__ == "__main__":
    main()
