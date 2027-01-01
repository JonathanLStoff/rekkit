import json
import math
import random
import zlib
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "content" / "assets" / "thermal_foundation"
MODELS = ASSETS / "models"
TEX = ASSETS / "textures"
SHEET = ROOT.parents[1] / "target" / "fleet" / "scratch" / "tf_art_sheet.png"

CLEAR = (0, 0, 0, 0)
KINDS = ("ingot", "nugget", "dust", "gear", "rod", "crystal")
GLOW = {"mithril", "lumium", "pyrotheum", "cryotheum", "mana", "blizz", "blitz", "mithril"}

PAL = {
    "tin": ((176, 192, 204), (222, 232, 240), (120, 134, 148)),
    "silver": ((226, 234, 244), (255, 255, 255), (150, 160, 176)),
    "lead": ((76, 68, 110), (120, 112, 160), (42, 36, 70)),
    "nickel": ((216, 198, 156), (246, 236, 206), (150, 132, 96)),
    "platinum": ((150, 226, 232), (214, 250, 252), (80, 150, 160)),
    "mithril": ((30, 70, 190), (110, 170, 255), (14, 32, 96)),
    "electrum": ((236, 220, 116), (255, 248, 190), (170, 150, 60)),
    "invar": ((136, 156, 138), (182, 200, 180), (82, 98, 84)),
    "bronze": ((176, 104, 50), (220, 146, 88), (110, 60, 26)),
    "signalum": ((222, 88, 38), (255, 150, 96), (140, 46, 20)),
    "lumium": ((250, 214, 84), (255, 250, 200), (200, 150, 40)),
    "enderium": ((18, 100, 104), (60, 170, 170), (8, 50, 56)),
    "iron": ((196, 196, 200), (236, 236, 240), (130, 130, 136)),
    "gold": ((240, 196, 64), (255, 240, 150), (176, 130, 30)),
    "copper": ((214, 124, 80), (248, 176, 128), (150, 74, 40)),
    "coal": ((40, 40, 42), (84, 84, 88), (16, 16, 18)),
    "charcoal": ((72, 60, 54), (110, 98, 90), (38, 30, 28)),
    "obsidian": ((46, 24, 70), (96, 60, 130), (20, 8, 34)),
    "sulfur": ((232, 206, 48), (255, 240, 130), (170, 140, 20)),
    "niter": ((206, 206, 196), (240, 240, 232), (140, 140, 128)),
    "cinnabar": ((168, 30, 40), (230, 80, 84), (100, 14, 22)),
    "pyrotheum": ((250, 120, 30), (255, 210, 120), (180, 60, 10)),
    "cryotheum": ((60, 190, 230), (190, 245, 255), (20, 100, 150)),
    "aerotheum": ((200, 236, 214), (250, 255, 246), (120, 170, 150)),
    "petrotheum": ((120, 96, 70), (170, 146, 116), (70, 50, 34)),
    "mana": ((100, 70, 220), (190, 160, 255), (50, 30, 120)),
    "blizz": ((170, 220, 250), (240, 252, 255), (90, 150, 200)),
    "blitz": ((250, 236, 120), (255, 255, 220), (190, 160, 50)),
    "basalz": ((80, 110, 90), (130, 160, 140), (40, 60, 46)),
}

ORE_MODE = {
    "tin": "dots",
    "silver": "streak",
    "lead": "cluster",
    "nickel": "vein",
    "platinum": "grid",
    "mithril": "shard",
}

STONE = (126, 126, 130)
STONE_DARK = (92, 92, 96)


def blank():
    return Image.new("RGBA", (16, 16), CLEAR)


def rng_for(name):
    return random.Random(zlib.crc32(name.encode()))


def rgba(c):
    return (c[0], c[1], c[2], 255)


def dust(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    for y in range(4, 15):
        half = min(7.0, (y - 3) * 0.9)
        for x in range(16):
            if abs(x + 0.5 - 8) > half:
                continue
            r = rng.random()
            if y >= 13 or x <= 1 or x >= 14:
                c = dark
            elif r < 0.16:
                c = light
            elif r > 0.86:
                c = dark
            else:
                c = base
            px[x, y] = rgba(c)
    if metal in GLOW:
        for _ in range(4):
            x, y = rng.randint(4, 11), rng.randint(6, 11)
            px[x, y] = rgba(light)
    return img


def ingot(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    spans = {4: (3, 12), 5: (2, 13), 6: (1, 14), 7: (1, 14), 8: (1, 14), 9: (1, 14), 10: (2, 13), 11: (3, 12)}
    for y, (x0, x1) in spans.items():
        for x in range(x0, x1 + 1):
            if y <= 5:
                c = light
            elif y >= 10:
                c = dark
            else:
                c = base
            if x in (x0, x1) and y in (4, 11):
                c = dark
            px[x, y] = rgba(c)
    for x in range(2, 14):
        px[x, 6] = rgba(light) if rng.random() < 0.5 else px[x, 6]
    if metal in GLOW:
        px[7, 7] = rgba(light)
        px[8, 8] = rgba(light)
    return img


def nugget(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    cx, cy = 8.0, 8.5
    for y in range(16):
        for x in range(16):
            dx, dy = x + 0.5 - cx, y + 0.5 - cy
            d = math.hypot(dx, dy)
            if d > 4.2:
                continue
            if d > 3.4:
                c = dark
            elif dx + dy < -1.6:
                c = light
            elif dx + dy > 1.8:
                c = dark
            else:
                c = base
            px[x, y] = rgba(c)
    return img


def gear(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    cx = cy = 7.5
    step = 1.0 / 8
    for y in range(16):
        for x in range(16):
            dx, dy = x + 0.5 - cx - 0.5, y + 0.5 - cy - 0.5
            r = math.hypot(dx, dy)
            f = (math.atan2(dy, dx) / (2 * math.pi)) % 1.0
            tooth = min(f % step, step - f % step) < step * 0.22
            limit = 7.0 if tooth else 5.4
            if r > limit or r < 2.1:
                continue
            if r < 2.7:
                c = dark
            elif dx + dy < -2.2:
                c = light
            elif dx + dy > 2.6:
                c = dark
            else:
                c = base
            px[x, y] = rgba(c)
    return img


def rod(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    for y in range(16):
        for x in range(16):
            d = abs(x + y - 15) / math.sqrt(2)
            if d > 1.6 or x < 2 or x > 13:
                continue
            if d < 0.5:
                c = light
            elif d > 1.1:
                c = dark
            else:
                c = base
            px[x, y] = rgba(c)
    if metal in GLOW:
        px[7, 8] = rgba(light)
    return img


def crystal(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    for y in range(16):
        for x in range(16):
            dx, dy = abs(x + 0.5 - 8) / 6.0, abs(y + 0.5 - 8) / 7.0
            if dx + dy > 1.0:
                continue
            if x < 8 and y < 8:
                c = light
            elif x >= 8 and y >= 8:
                c = dark
            else:
                c = base
            px[x, y] = rgba(c)
    return img


def storage(metal, rng):
    base, light, dark = PAL[metal]
    img = blank()
    px = img.load()
    for y in range(16):
        for x in range(16):
            px[x, y] = rgba(dark)
    plates = [(1, 6), (9, 14)]
    for py0, py1 in plates:
        for px0, px1 in plates:
            for y in range(py0, py1 + 1):
                for x in range(px0, px1 + 1):
                    if y == py0 or x == px0:
                        c = light
                    elif y == py1 or x == px1:
                        c = dark
                    else:
                        c = base
                    px[x, y] = rgba(c)
            px[px0 + 2, py0 + 2] = rgba(light)
            px[px1 - 2, py1 - 2] = rgba(dark)
            for _ in range(2):
                x, y = rng.randint(px0 + 1, px1 - 1), rng.randint(py0 + 1, py1 - 1)
                if px[x, y] == rgba(base):
                    px[x, y] = rgba(light)
    if metal in GLOW:
        for x, y in ((3, 3), (12, 4), (5, 11), (11, 12)):
            px[x, y] = rgba(light)
    return img


def stone(rng):
    img = blank()
    px = img.load()
    for y in range(16):
        for x in range(16):
            v = rng.randint(114, 140)
            if rng.random() < 0.12:
                v -= 26
            px[x, y] = (v, v, v + 2, 255)
    return img


def ore(metal, rng):
    base, light, dark = PAL[metal]
    img = stone(rng)
    px = img.load()
    mode = ORE_MODE[metal]
    if mode == "dots":
        for _ in range(10):
            x, y = rng.randint(1, 14), rng.randint(1, 14)
            px[x, y] = rgba(base)
            px[x, y] = rgba(light) if rng.random() < 0.4 else rgba(base)
    elif mode == "streak":
        for _ in range(4):
            x, y = rng.randint(2, 12), rng.randint(2, 11)
            for k in range(4):
                if x + k < 16 and y - k >= 0:
                    px[x + k, y - k] = rgba(base if k else light)
    elif mode == "cluster":
        for _ in range(4):
            x, y = rng.randint(1, 13), rng.randint(1, 13)
            for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
                if x + dx < 16 and y + dy < 16:
                    px[x + dx, y + dy] = rgba(base if (dx, dy) != (0, 0) else light)
    elif mode == "vein":
        for _ in range(2):
            x, y = rng.randint(1, 5), rng.randint(1, 5)
            for _ in range(7):
                px[x, y] = rgba(base)
                x = min(14, x + rng.choice((0, 1, 1)))
                y = min(14, y + rng.choice((0, 1)))
            px[x, y] = rgba(light)
    elif mode == "grid":
        for y in (3, 8, 13):
            for x in (3, 8, 13):
                jx, jy = x + rng.choice((-1, 0, 0, 1)), y + rng.choice((-1, 0))
                px[min(15, max(0, jx)), min(15, max(0, jy))] = rgba(base)
                px[min(15, max(0, jx)), min(15, max(0, jy))] = rgba(light)
    elif mode == "shard":
        for x, y in ((4, 4), (10, 7), (5, 11)):
            for dx, dy in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                px[x + dx, y + dy] = rgba(base)
            px[x, y] = rgba(light)
            px[x + 1, y + 1] = rgba(dark)
    return img


def build(name, rng):
    if name.endswith("_ore"):
        return "block", ore(name[:-4], rng)
    if name.endswith("_block"):
        return "block", storage(name[:-6], rng)
    metal, kind = name.rsplit("_", 1)
    makers = {"ingot": ingot, "nugget": nugget, "dust": dust, "gear": gear, "rod": rod, "crystal": crystal}
    return "item", makers[kind](metal, rng)


def refs(folder):
    found = {}
    for f in sorted(folder.glob("*.json")):
        data = json.loads(f.read_text(encoding="utf-8"))
        for v in (data.get("textures") or {}).values():
            if v.startswith("thermal_foundation:"):
                found[v.split("/", 1)[1]] = f.stem
    return found


def main():
    blocks = sorted(refs(MODELS / "block"))
    item_refs = sorted(refs(MODELS / "item"))
    items = []
    skipped = []
    for name in item_refs:
        if name.endswith("_bucket"):
            continue
        if name.rsplit("_", 1)[-1] in KINDS:
            items.append(name)
        else:
            skipped.append(name)
    (TEX / "block").mkdir(parents=True, exist_ok=True)
    (TEX / "item").mkdir(parents=True, exist_ok=True)
    made = []
    for name in blocks + items:
        folder, img = build(name, rng_for(name))
        img.save(TEX / folder / f"{name}.png")
        made.append((f"{folder}/{name}", img))
    print(f"blocks {len(blocks)} items {len(items)} skipped {len(skipped)}: {skipped}")
    write_sheet(made)


def write_sheet(made):
    cols = 10
    cell = 64
    label = 14
    rows = math.ceil(len(made) / cols)
    sheet = Image.new("RGBA", (cols * (cell + 8), rows * (cell + label + 8)), (40, 40, 44, 255))
    draw = ImageDraw.Draw(sheet)
    for i, (name, img) in enumerate(made):
        x0 = (i % cols) * (cell + 8) + 4
        y0 = (i // cols) * (cell + label + 8) + 4
        big = img.resize((cell, cell), Image.NEAREST)
        sheet.alpha_composite(big, (x0, y0))
        draw.text((x0, y0 + cell + 1), name.split("/", 1)[1][:11], fill=(230, 230, 230, 255))
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(SHEET)


if __name__ == "__main__":
    main()
