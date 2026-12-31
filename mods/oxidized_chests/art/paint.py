import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
REPO = ROOT.parent.parent
TEX = ROOT / "content" / "assets" / "oxidized_chests" / "textures"
BLOCK = TEX / "block"
ITEM = TEX / "item"
GUI = TEX / "gui"

CLEAR = (0, 0, 0, 0)
GREY = (198, 198, 198)

MATS = {
    "iron": dict(base=(118, 122, 130), light=(168, 172, 180), dark=(70, 73, 80), edge=(62, 64, 70), accent=(214, 216, 222), motif="brushed", tint=(192, 194, 200)),
    "gold": dict(base=(222, 178, 48), light=(252, 232, 128), dark=(140, 98, 18), edge=(112, 76, 12), accent=(255, 244, 170), motif="bevel", tint=(210, 190, 140)),
    "diamond": dict(base=(176, 198, 212), light=(226, 240, 248), dark=(96, 116, 132), edge=(70, 88, 104), accent=(40, 226, 236), motif="studs", tint=(180, 210, 220)),
    "copper": dict(base=(178, 98, 52), light=(222, 146, 92), dark=(110, 54, 26), edge=(70, 34, 16), accent=(74, 168, 138), motif="verdigris", tint=(210, 170, 140)),
    "silver": dict(base=(212, 222, 234), light=(246, 250, 255), dark=(138, 152, 172), edge=(96, 108, 126), accent=(150, 190, 230), motif="polish", tint=(214, 220, 232)),
    "obsidian": dict(base=(34, 26, 48), light=(74, 58, 112), dark=(16, 12, 26), edge=(8, 6, 14), accent=(120, 170, 255), motif="facets", tint=(150, 140, 170)),
    "crystal": dict(base=(170, 232, 242), light=(235, 252, 255), dark=(120, 190, 208), edge=(240, 253, 255), accent=(255, 255, 255), motif="glass", tint=(190, 230, 238), alpha=80),
}
WOOD = dict(base=(140, 96, 50), light=(176, 128, 74), dark=(90, 58, 28), edge=(60, 38, 18), accent=(200, 150, 90), motif="brushed", tint=(170, 130, 90))
MATS["wood"] = WOOD

REGIONS = [
    ("top", 14, 0, 14, 14, "top"),
    ("under", 28, 0, 14, 14, "under"),
    ("left", 0, 14, 14, 5, "side"),
    ("front", 14, 14, 14, 5, "side"),
    ("right", 28, 14, 14, 5, "side"),
    ("back", 42, 14, 14, 5, "side"),
    ("top", 14, 19, 14, 14, "top"),
    ("under", 28, 19, 14, 14, "under"),
    ("left", 0, 33, 14, 10, "side"),
    ("front", 14, 33, 14, 10, "side"),
    ("right", 28, 33, 14, 10, "side"),
    ("back", 42, 33, 14, 10, "side"),
]

CHESTS = {
    "iron_chest": "iron",
    "gold_chest": "gold",
    "diamond_chest": "diamond",
    "copper_chest": "copper",
    "silver_chest": "silver",
    "crystal_chest": "crystal",
    "obsidian_chest": "obsidian",
}

UPGRADES = {
    "iron_gold_upgrade": ("iron", "gold"),
    "gold_diamond_upgrade": ("gold", "diamond"),
    "copper_silver_upgrade": ("copper", "silver"),
    "silver_gold_upgrade": ("silver", "gold"),
    "copper_iron_upgrade": ("copper", "iron"),
    "diamond_crystal_upgrade": ("diamond", "crystal"),
    "wood_iron_upgrade": ("wood", "iron"),
    "wood_copper_upgrade": ("wood", "copper"),
    "diamond_obsidian_upgrade": ("diamond", "obsidian"),
}

GUI_SIZES = {
    "iron_chest": (184, 202, 9, 6, 12, 120),
    "gold_chest": (184, 256, 9, 9, 12, 174),
    "diamond_chest": (238, 256, 12, 9, 39, 174),
    "copper_chest": (184, 184, 9, 5, 12, 102),
    "silver_chest": (184, 238, 9, 8, 12, 156),
    "crystal_chest": (238, 256, 12, 9, 39, 174),
    "obsidian_chest": (238, 256, 12, 9, 39, 174),
}


def rnd(x, y, s):
    v = ((x * 73856093) ^ (y * 19349663) ^ (s * 83492791)) & 0xFFFFFFFF
    v = ((v ^ (v >> 13)) * 1274126177) & 0xFFFFFFFF
    return (v >> 16) & 255


def mix(a, b, t):
    return tuple(round(p + (q - p) * t) for p, q in zip(a[:3], b[:3]))


def jitter(c, x, y, s, amp=4):
    d = rnd(x, y, s) % (2 * amp + 1) - amp
    return tuple(max(0, min(255, k + d)) for k in c[:3])


def face_px(m, kind, u, v, w, h, s):
    alpha = m.get("alpha", 255)
    c = jitter(m["base"], u, v, s)
    if kind == "under":
        c = mix(c, (0, 0, 0), 0.18)
    edge_ring = u in (0, w - 1) or v in (0, h - 1)
    if edge_ring:
        return m["edge"] + (255,)
    if u == 1 or v == 1:
        return m["light"] + (255,)
    if u == w - 2 or v == h - 2:
        return m["dark"] + (255,)
    for cx, cy in ((3, 3), (w - 4, 3), (3, h - 4), (w - 4, h - 4)):
        if w >= 10 and h >= 8 and cx <= u <= cx + 1 and cy <= v <= cy + 1:
            if m["motif"] == "studs":
                return (255, 255, 255, 255) if (u, v) == (cx, cy) else m["accent"] + (255,)
            return m["dark"] + (255,)
    motif = m["motif"]
    if motif == "brushed" and v % 3 == 0:
        c = mix(c, m["light"], 0.25)
    elif motif == "verdigris" and rnd(u, v, s + 7) < 40:
        c = mix(c, m["accent"], 0.6)
    elif motif == "polish" and w // 3 <= u < 2 * w // 3:
        c = mix(c, m["light"], 0.3)
    elif motif == "facets":
        if (u + v) % 9 == 0:
            c = mix(c, m["dark"], 0.5)
        if (2 * u - v) % 11 == 0:
            c = mix(c, m["accent"], 0.35)
    elif motif == "glass":
        if (u + v) % 8 == 0:
            return m["light"] + (140,)
    return tuple(c) + (alpha,)


def paint_face(img, x0, y0, w, h, kind, m, s, opaque=False):
    px = img.load()
    for v in range(h):
        for u in range(w):
            p = face_px(m, kind, u, v, w, h, s)
            if opaque:
                p = p[:3] + (255,)
            px[x0 + u, y0 + v] = p


def paint_latch(img, m):
    px = img.load()
    for v in range(5):
        for u in range(6):
            px[u, v] = m["edge"] + (255,)
    for v in range(1, 5):
        for u in range(2, 4):
            px[u, v - 0] = m["accent"] + (255,) if v < 4 else m["light"] + (255,)


def chest_skin(name, m):
    img = Image.new("RGBA", (64, 64), CLEAR)
    for i, (_, x0, y0, w, h, kind) in enumerate(REGIONS):
        paint_face(img, x0, y0, w, h, kind, m, i + 1)
    paint_latch(img, m)
    return img


def particle(m):
    img = Image.new("RGBA", (16, 16), CLEAR)
    paint_face(img, 0, 0, 16, 16, "top", m, 9, opaque=True)
    return img


def upgrade(lower, upper):
    lo, up = MATS[lower], MATS[upper]
    img = Image.new("RGBA", (16, 16), CLEAR)
    px = img.load()
    outline = (40, 40, 48, 255)
    for v in range(3, 13):
        for u in range(3, 13):
            if u in (3, 12) or v in (3, 12):
                px[u, v] = outline
                continue
            src = lo if v >= 8 else up
            c = jitter(src["base"], u, v, 21 if v >= 8 else 22, 3)
            alpha = src.get("alpha", 255)
            if src is up and upper == "crystal":
                alpha = 200
            px[u, v] = c + (alpha,)
    for u, v in ((7, 4), (8, 4), (6, 5), (7, 5), (8, 5), (9, 5), (5, 6), (6, 6), (7, 6), (8, 6), (9, 6), (10, 6), (7, 7), (8, 7), (7, 8), (8, 8), (7, 9), (8, 9), (7, 10), (8, 10)):
        px[u, v] = (250, 250, 250, 255)
    return img


def gui_spec(name, w, h, cols, rows, px, py):
    slots = [[12 + 18 * c, 8 + 18 * r] for r in range(rows) for c in range(cols)]
    return {
        "out": f"content/assets/oxidized_chests/textures/gui/{name}.png",
        "panel": [w, h],
        "inventory": [px, py],
        "slots": slots,
    }


def tint_gui(name):
    path = GUI / f"{name}.png"
    img = Image.open(path).convert("RGBA")
    px = img.load()
    t = MATS[CHESTS[name]]["tint"]
    new = mix(GREY, t, 0.15)
    for y in range(img.height):
        for x in range(img.width):
            if px[x, y] == (198, 198, 198, 255):
                px[x, y] = new + (255,)
    img.save(path)


def main():
    for d in (BLOCK, ITEM, GUI):
        d.mkdir(parents=True, exist_ok=True)
    for name, mat in CHESTS.items():
        m = MATS[mat]
        chest_skin(name, m).save(BLOCK / f"{name}.png")
        particle(m).save(BLOCK / f"{name}_particle.png")
    for name, (lo, up) in UPGRADES.items():
        upgrade(lo, up).save(ITEM / f"{name}.png")
    screens = [gui_spec(n, *GUI_SIZES[n]) for n in CHESTS]
    (ROOT / "art" / "gui.json").write_text(json.dumps({"screens": screens}, indent=1) + "\n", encoding="utf-8")
    subprocess.run([sys.executable, str(REPO / "scripts" / "gui_art.py"), "--mod", "oxidized_chests"], check=True, cwd=str(REPO))
    for name in CHESTS:
        tint_gui(name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
