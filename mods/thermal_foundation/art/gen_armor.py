import json
import math
import zlib
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "content" / "assets" / "thermal_foundation"
TEX = ASSETS / "textures"
MODELS = ASSETS / "models" / "item"
ITEMS = ASSETS / "items"
SHEET = ROOT.parents[1] / "tmp" / "qa" / "tf_armor_sheet.png"

CLEAR = (0, 0, 0, 0)
NEIGH = ((1, 0), (-1, 0), (0, 1), (0, -1))
KINDS = ("helmet", "chestplate", "leggings", "boots")
METALS = ("bronze", "copper", "electrum", "invar", "lead", "nickel", "platinum", "silver", "tin")
FLUIDS = ("aerotheum", "coal", "cryotheum", "ender", "glowstone", "mana", "petrotheum", "pyrotheum", "redstone")
STILL_ONLY = ("steam",)
FRAMES = 4

PAL = {
    "copper": ((214, 124, 80), (248, 176, 128), (150, 74, 40)),
    "iron": ((196, 196, 200), (236, 236, 240), (130, 130, 136)),
    "bronze": ((176, 104, 50), (220, 146, 88), (110, 60, 26)),
    "electrum": ((236, 220, 116), (255, 248, 190), (170, 150, 60)),
    "invar": ((136, 156, 138), (182, 200, 180), (82, 98, 84)),
    "lead": ((76, 68, 110), (120, 112, 160), (42, 36, 70)),
    "nickel": ((216, 198, 156), (246, 236, 206), (150, 132, 96)),
    "platinum": ((150, 226, 232), (214, 250, 252), (80, 150, 160)),
    "silver": ((226, 234, 244), (255, 255, 255), (150, 160, 176)),
    "tin": ((176, 192, 204), (222, 232, 240), (120, 134, 148)),
    "aerotheum": ((200, 236, 214), (250, 255, 246), (120, 170, 150)),
    "coal": ((58, 54, 54), (96, 90, 88), (30, 28, 28)),
    "cryotheum": ((60, 190, 230), (190, 245, 255), (20, 100, 150)),
    "ender": ((36, 120, 96), (96, 190, 150), (18, 70, 56)),
    "glowstone": ((250, 206, 110), (255, 240, 180), (180, 130, 50)),
    "mana": ((100, 70, 220), (190, 160, 255), (50, 30, 120)),
    "petrotheum": ((120, 96, 70), (170, 146, 116), (70, 50, 34)),
    "pyrotheum": ((250, 120, 30), (255, 210, 120), (180, 60, 10)),
    "redstone": ((200, 24, 24), (240, 80, 70), (120, 10, 10)),
    "steam": ((220, 220, 226), (250, 250, 255), (150, 150, 160)),
    "leather": ((126, 78, 44), (168, 112, 68), (78, 46, 24)),
    "paper": ((236, 226, 194), (255, 248, 226), (168, 156, 124)),
    "gold": ((240, 196, 64), (255, 240, 150), (176, 130, 30)),
}


def rgba(c, a=255):
    return (c[0], c[1], c[2], a)


def edge_of(dark):
    return tuple(int(v * 0.5) for v in dark)


def corner_shade(x, y, light, base, dark):
    v = x + 1.2 * y
    if v < 12:
        return light
    if v > 24:
        return dark
    return base


def icon(mask, ramp):
    base, light, dark = ramp
    img = Image.new("RGBA", (16, 16), CLEAR)
    px = img.load()
    edge = edge_of(dark)
    for x, y in mask:
        if any((x + dx, y + dy) not in mask for dx, dy in NEIGH):
            px[x, y] = rgba(edge)
        else:
            px[x, y] = rgba(corner_shade(x, y, light, base, dark))
    return img


def helmet_mask():
    s = set()
    for y in range(2, 10):
        for x in range(3, 13):
            if (y == 2 and not 5 <= x <= 10) or (y == 3 and not 4 <= x <= 11):
                continue
            s.add((x, y))
    for y in range(9, 13):
        s.update((x, y) for x in (3, 4, 11, 12))
    s.update((x, 12) for x in range(5, 11))
    return s


def chest_mask():
    s = set()
    for y in range(2, 15):
        for x in range(4, 12):
            if y == 2 and not 6 <= x <= 9:
                continue
            s.add((x, y))
    for y in range(2, 8):
        s.update((x, y) for x in (2, 3, 12, 13))
    for y in (13, 14):
        s.update((x, y) for x in range(3, 13))
    return s


def legs_mask():
    s = set()
    for y in range(2, 5):
        s.update((x, y) for x in range(3, 13))
    for y in range(5, 15):
        s.update((x, y) for x in list(range(4, 7)) + list(range(9, 12)))
    return s


def boots_mask():
    s = set()
    for y in range(5, 11):
        s.update((x, y) for x in list(range(3, 7)) + list(range(9, 13)))
    for y in range(11, 15):
        s.update((x, y) for x in range(2, 14))
    return s


MASKS = {"helmet": helmet_mask, "chestplate": chest_mask, "leggings": legs_mask, "boots": boots_mask}


def bucket(fluid):
    metal = PAL["iron"]
    fl = PAL[fluid]
    img = Image.new("RGBA", (16, 16), CLEAR)
    px = img.load()
    cx, cy, rx, ry = 7.5, 4.2, 6.2, 2.6
    ix, iy = rx - 1.3, ry - 1.0
    for y in range(16):
        for x in range(16):
            u = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
            if u <= 1.0:
                if ((x - cx) / ix) ** 2 + ((y - cy) / iy) ** 2 <= 1.0:
                    c = fl[1] if y < cy - 0.5 else (fl[2] if y > cy + 1.2 else fl[0])
                else:
                    c = metal[1] if y < cy else metal[0]
                px[x, y] = rgba(c)
    for y in range(7, 14):
        half = 5.9 - (y - 4) * 0.22
        for x in range(16):
            if abs(x - cx) > half:
                continue
            edge = abs(x - cx) > half - 1.0 or y == 13
            if edge:
                c = edge_of(metal[2])
            else:
                c = metal[1] if x < cx - 1.5 else (metal[0] if x < cx + 2.5 else metal[2])
            px[x, y] = rgba(c)
    for t in range(0, 181, 3):
        a = math.radians(t)
        x = round(cx - 4.9 * math.cos(a))
        y = round(cy - 3.6 * math.sin(a))
        if 0 <= x < 16 and 0 <= y < 16 and px[x, y][3] == 0:
            px[x, y] = rgba(metal[1] if x < cx else metal[2])
    return img


def book():
    lb, ll, ld = PAL["leather"]
    pb, pl, pd = PAL["paper"]
    gb, gl, gd = PAL["gold"]
    img = Image.new("RGBA", (16, 16), CLEAR)
    px = img.load()
    cover = set((x, y) for x in range(3, 13) for y in range(2, 14))
    for x, y in cover:
        px[x, y] = rgba(ll if x < 6 else lb)
    for x, y in cover:
        if any((x + dx, y + dy) not in cover for dx, dy in NEIGH):
            px[x, y] = rgba(edge_of(ld))
    for y in range(3, 13):
        px[4, y] = rgba(ld)
        for x in range(5, 11):
            px[x, y] = rgba(pl if x < 8 else pb)
        px[10, y] = rgba(pd) if y % 3 == 0 else px[10, y]
    for x in range(5, 11):
        px[x, 2] = rgba(ld)
        px[x, 13] = rgba(ld)
    for x, y in ((7, 7), (8, 7), (7, 8), (8, 8)):
        px[x, y] = rgba(gb if (x, y) != (7, 7) else gl)
    px[8, 8] = rgba(gd)
    return img


def fluid_frames(name, flow):
    base, light, dark = PAL[name]
    img = Image.new("RGBA", (16, 16 * FRAMES), CLEAR)
    px = img.load()
    for f in range(FRAMES):
        for y in range(16):
            for x in range(16):
                if flow:
                    v = math.sin((x + 2 * y) * 0.8 + f * math.pi / 2)
                    c = light if v > 0.7 else (dark if v < -0.7 else base)
                    if x % 5 == 0 and y % 3 == 1:
                        c = light if c == base else c
                else:
                    v = (math.sin(x * 0.9 + f * math.pi / 2) + math.cos(y * 1.1 - f * math.pi / 2)) / 2
                    c = light if v > 0.45 else (dark if v < -0.35 else base)
                px[x, f * 16 + y] = rgba(c)
    return img


def worn(metal, leggings):
    base, light, dark = PAL[metal]
    img = Image.new("RGBA", (64, 32), CLEAR)
    px = img.load()
    regions = [(0, 0, 32, 16)] if not leggings else [(0, 16, 32, 16)]
    if not leggings:
        regions.append((16, 16, 40, 16))
    for x0, y0, w, h in regions:
        for y in range(y0, y0 + h):
            for x in range(x0, x0 + w):
                lx, ly = x - x0, y - y0
                if lx in (0, w - 1) or ly in (0, h - 1):
                    c = dark
                else:
                    c = corner_shade(lx, ly, light, base, dark)
                px[x, y] = rgba(c)
    return img


def write_mcmeta(path, frametime):
    path.write_text(json.dumps({"animation": {"frametime": frametime}}, indent=2) + "\n")


def item_model(name):
    return {"parent": "minecraft:item/generated", "textures": {"layer0": f"thermal_foundation:item/{name}"}}


def item_def(name):
    return {"model": {"type": "minecraft:model", "model": f"thermal_foundation:item/{name}"}}


def save_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")


def main():
    for d in (TEX / "item", TEX / "block", TEX / "entity" / "equipment" / "humanoid", TEX / "entity" / "equipment" / "humanoid_leggings"):
        d.mkdir(parents=True, exist_ok=True)
    count = 0
    for metal in METALS:
        for kind in KINDS:
            name = f"{metal}_{kind}"
            icon(MASKS[kind](), PAL[metal]).save(TEX / "item" / f"{name}.png")
            count += 1
            if not (MODELS / f"{name}.json").exists():
                save_json(MODELS / f"{name}.json", item_model(name))
            if not (ITEMS / f"{name}.json").exists():
                save_json(ITEMS / f"{name}.json", item_def(name))
        worn(metal, False).save(TEX / "entity" / "equipment" / "humanoid" / f"{metal}.png")
        worn(metal, True).save(TEX / "entity" / "equipment" / "humanoid_leggings" / f"{metal}.png")
        count += 2
    for fluid in FLUIDS:
        bucket(fluid).save(TEX / "item" / f"{fluid}_bucket.png")
        count += 1
    book().save(TEX / "item" / "lexicon.png")
    if not (MODELS / "lexicon.json").exists():
        save_json(MODELS / "lexicon.json", item_model("lexicon"))
    if not (ITEMS / "lexicon.json").exists():
        save_json(ITEMS / "lexicon.json", item_def("lexicon"))
    count += 1
    for fluid in FLUIDS + STILL_ONLY:
        fluid_frames(fluid, False).save(TEX / "block" / f"{fluid}_still.png")
        write_mcmeta(TEX / "block" / f"{fluid}_still.png.mcmeta", 3)
        fluid_frames(fluid, True).save(TEX / "block" / f"{fluid}_flow.png")
        write_mcmeta(TEX / "block" / f"{fluid}_flow.png.mcmeta", 2)
        count += 2
    sheet_items = [TEX / "item" / f"{m}_{k}.png" for m in METALS for k in KINDS]
    sheet_items += [TEX / "item" / f"{f}_bucket.png" for f in FLUIDS] + [TEX / "item" / "lexicon.png"]
    cols = 8
    cell = 16 * 6 + 6
    rows = math.ceil(len(sheet_items) / cols)
    out = Image.new("RGBA", (cols * cell, rows * cell), (40, 40, 44, 255))
    for i, p in enumerate(sheet_items):
        im = Image.open(p).convert("RGBA").resize((96, 96), Image.NEAREST)
        out.alpha_composite(im, ((i % cols) * cell + 3, (i // cols) * cell + 3))
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    out.save(SHEET)
    print("pngs and files written:", count, "sheet:", SHEET)


if __name__ == "__main__":
    main()
