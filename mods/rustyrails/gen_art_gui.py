"""Writes art/gui.json and art/icons.json, which scripts/gui_art.py draws the screens from (called by gen_art.py).

Slots, gauges and bars are the numbers in hooks/src/glue/screens.rs, cart_menus.rs, detectors.rs and loaders.rs.
"""
import json
from pathlib import Path

MOD = Path(__file__).resolve().parent
PALETTE = {"r": "#8e1410", "k": "#4a1a18", "g": "#8b8b8b", "G": "#6f6f6f", "w": "#ffffff", "l": "#dcdcdc", "d": "#555555",
           "1": "#ffe25a", "2": "#fba11c", "3": "#e2500e", "4": "#a02208", "e": "#38c43c", "E": "#249228",
           "a": "#d42a1e", "b": "#c4442e", "c": "#a4506a", "f": "#7a62a0", "h": "#4f78c4", "x": "#1c1d1f",
           "m": "#c62d1c", "M": "#ee5a34", "p": "#9a9a9a", "P": "#777777"}


def marks(w):
    """The scale over a tank gauge: a tick every third pixel, longer at the quarters, the longest half way."""
    rows = []
    for y in range(47):
        n = w if y == 23 else w // 2 if y in (11, 35) else 0 if y % 3 != 2 else max(3, w // 4 if y % 6 == 5 else w // 7)
        rows.append(("k" if y in (11, 35) else "r") * n + "." * (w - n))
    return rows


def flames(tones):
    """Three tongues, 14 x 14; the foot is the hottest."""
    height = (3, 7, 11, 8, 4, 8, 13, 14, 10, 5, 8, 12, 7, 3)
    return ["".join("." if 14 - y > h else tones[min(3, (14 - y) * 4 // (h + 1))] for h in height) for y in range(14)]


def heat(tones, w=6, h=43):
    return [tones[y * len(tones) // h] * w for y in range(h)]


def waves(ink, shade_, w=23, h=47):
    """Steam rising: three wavering lines."""
    rows = []
    for y in range(h):
        sway = (0, 1, 2, 2, 1, 0, 0, 0)[y % 8]
        row = ["."] * w
        for x0 in (2, 9, 16):
            row[x0 + sway], row[x0 + sway + 1], row[x0 + sway + 2] = ink, ink, shade_
        rows.append("".join(row))
    return rows


def rubble(ink, shade_, w=26, h=53):
    """Stones getting smaller from left to right, as the crusher breaks them."""
    grid = [["."] * w for _ in range(h)]
    for x, size, step in ((1, 5, 8), (8, 4, 7), (14, 3, 5), (19, 2, 4), (23, 1, 3)):
        for n, y in enumerate(range(1 + size % 3, h - size, step)):
            for j in range(size):
                for i in range(size):
                    if size > 2 and (i, j) in ((0, 0), (size - 1, size - 1)):
                        continue
                    px = min(w - 1, x + i + n % 2)
                    grid[y + j][px] = shade_ if j == size - 1 or i == size - 1 else ink
    return ["".join(r) for r in grid]


def charge(tones, w=24, h=17):
    """The energy bar's filling: diagonal bands in a dark frame."""
    return ["".join("x" if y in (0, h - 1) else tones[(x + y) // 3 % 2] for x in range(w)) for y in range(h)]


BUCKET = ["................", "................", "....GGGGGGGG....", "...G........G...", "...GG......GG...", "...G.GGGGGG.G...",
          "...G........G...", "....G......G....", "....G......G....", "....G......G....", "....G......G....", ".....G....G.....",
          ".....GGGGGG.....", "................", "................", "................"]
TRACK = ["...GG......GG...", ".GGGGGGGGGGGGGG.", ".GGGGGGGGGGGGGG.", "...GG......GG...", "...GG......GG...", ".GGGGGGGGGGGGGG.",
         ".GGGGGGGGGGGGGG.", "...GG......GG..."] * 2
CART = ["................", "................", "................", "..G..........G..", "..GG........GG..", "..GGGGGGGGGGGG..",
        "..GGGGGGGGGGGG..", "...GGGGGGGGGG...", "...GGGGGGGGGG...", "...GGGGGGGGGG...", "....GG....GG....", "...G..G..G..G...",
        "....GG....GG....", "................", "................", "................"]
HEAD = ["................", ".....GGGGGG.....", "...GG..GG..GG...", "..G.G..GG..G.G..", "..G..G.GG.G..G..", ".G....GGGG....G.",
        ".G.....GG.....G.", ".GGGGGGGGGGGGGG.", ".GGGGGGGGGGGGGG.", ".G.....GG.....G.", ".G....GGGG....G.", "..G..G.GG.G..G..",
        "..G.G..GG..G.G..", "...GG..GG..GG...", ".....GGGGGG.....", "................"]
GRIDS = {
    "marks16": marks(16), "marks48": marks(48), "flames": flames("4321"), "flames_out": flames("gggg"),
    "heat": heat("aabcfh"), "energy": heat("a3221eEh"), "power": heat("eeE", 6, 48),
    "waves": waves("w", "d"), "waves_out": waves("g", "G"), "rubble": rubble("w", "d"), "rubble_out": rubble("g", "G"),
    "charge": charge("mM"), "charge_out": charge("xd"), "bucket": BUCKET, "track": TRACK, "cart": CART, "bore": HEAD,
}

DOWN = ["...ggg....", "...ggg....", "...ggg....", "...ggg....", "...ggg....", ".ggggggg..", "..ggggg...", "...ggg....", "....g....."]
GRIDS["down"] = [r[:9] for r in DOWN]


def on(name, x, y):
    rows = GRIDS[name]
    return {"rect": [x, y, len(rows[0]), len(rows)], "grid": name}


def gauge(x, y, w=16):
    return {**on(f"marks{w}", x, y), "wells": [[x - 1, y - 1, w + 2, 49]]}


def bar(x, y, h=43):
    return {"rect": [x, y, 6, h], "kind": "plain", "colour": "#8b8b8b", "wells": [[x - 1, y - 1, 8, h + 2]]}


def arrow(x, y, w=22, h=15):
    return {"rect": [x, y, w, h], "kind": "arrow", "colour": "#8b8b8b"}


def pair(x, top=21, low=56):
    """The liquid slots: a full bucket goes in above, the empty one comes out below."""
    return [on("bucket", x, top), on("down", x + 4, top + 21), on("bucket", x, low)]


def rows(x, y, across, down):
    return [[x + 18 * c, y + 18 * r] for r in range(down) for c in range(across)]


def screen(name, size, inventory, slots=(), sprites=(), **more):
    return {"out": f"content/assets/rustyrails/textures/gui/gui_{name}.png", "panel": list(size),
            **({"inventory": [8, inventory]} if inventory else {}), "slots": [list(s) for s in slots], **more, "sprites": list(sprites)}


BIG = [90, 24, 48, 47]
BOILER = [gauge(17, 23), bar(40, 25), gauge(116, 23), on("flames_out", 62, 22), *pair(143),
          on("marks16", 176, 0), on("flames", 176, 47), on("heat", 176, 61)]
FUEL = [(62, 39), (89, 20), (89, 38), (89, 56), (143, 21), (143, 56)]
LIQUID = [gauge(17, 23), on("marks16", 176, 0)]

SCREENS = [
    # The upper panel is whole by itself: the track settings show 88 rows of it, the detectors all 166.
    screen("basic", (176, 166), 84, panels=[[0, 0, 176, 83]]),
    screen("long", (256, 166), 84),
    screen("single_slot", (176, 140), 58, [(60, 24)]),
    screen("double_slot", (176, 170), 88, [(35, 26), (35, 52)]),
    screen("coke_oven", (176, 166), 84, [(16, 43), (62, 43), (149, 22), (149, 57)],
           [gauge(90, 24, 48), on("flames_out", 16, 26), arrow(34, 43, 20, 16), *pair(149, 22, 57),
            on("marks48", 176, 0), on("flames", 176, 47), {"rect": [176, 61, 21, 16], "kind": "arrow"}]),
    screen("rolling", (176, 166), 84, rows(30, 17, 3, 3) + [[124, 35], [93, 27]],
           [bar(157, 19, 48), arrow(89, 45, 24, 12), {"rect": [176, 0, 24, 12], "kind": "arrow"}, on("power", 176, 12)]),
    screen("steam_oven", (176, 166), 84, rows(8, 17, 3, 3) + rows(116, 17, 3, 3),
           [gauge(94, 20), on("waves_out", 65, 21), on("marks16", 176, 0), on("waves", 176, 50)]),
    screen("crusher", (176, 166), 84, rows(8, 21, 3, 3) + rows(98, 21, 3, 3),
           [bar(157, 23, 48), on("rubble_out", 66, 20), on("rubble", 178, 0), on("power", 176, 53)]),
    screen("tank_water", (176, 166), 84, [(116, 21), (116, 56)], [gauge(35, 23, 48), *pair(116), on("marks48", 176, 0)]),
    screen("boiler_solid", (176, 166), 84, FUEL, BOILER),
    screen("boiler_liquid", (176, 166), 84, FUEL[4:],
           [gauge(89, 23), *(on("flames_out", 62, 38) if s.get("grid") == "flames_out" else s for s in BOILER)]),
    screen("locomotive_steam", (176, 205), 123, FUEL, BOILER),
    screen("engine_steam", (176, 166), 84, (), [gauge(71, 23), bar(94, 25), on("marks16", 176, 0), on("energy", 176, 47)]),
    screen("engine_hobby", (176, 166), 84, [(62, 39), (143, 21), (143, 56)],
           [gauge(17, 23), bar(40, 25), bar(94, 25), gauge(107, 23), on("flames_out", 62, 22), *pair(143),
            on("marks16", 176, 0), on("flames", 176, 47), on("heat", 176, 61), on("energy", 182, 61)]),
    screen("item_loader", (176, 166), 84, rows(8, 26, 3, 3) + rows(116, 26, 3, 3) + [[71, 26], [89, 26]],
           [on("cart", 71, 26), on("cart", 89, 26)]),
    screen("liquid_loader", (176, 166), 84, [(134, 21), (134, 56), (45, 21), (63, 21)],
           [*LIQUID, on("cart", 45, 21), on("cart", 63, 21), *pair(134)]),
    screen("liquid_unloader", (176, 166), 84, [(134, 21), (134, 56), (53, 39)],
           [*LIQUID, on("bucket", 53, 39), *pair(134)]),
    screen("energy_loader", (176, 166), 84, [(8, 17), (8, 53), (152, 8), (152, 26), (152, 44), (152, 62)],
           [{**on("charge_out", 31, 34), "wells": [[30, 33, 26, 19]]}, on("charge", 176, 14)]),
    screen("dispenser_cart", (176, 140), 58, rows(62, 24, 3, 1), [on("cart", 62 + 18 * n, 24) for n in range(3)]),
    screen("dispenser_train", (176, 193), 111, rows(8, 31, 9, 1) + rows(8, 67, 9, 2)),
    screen("detector_item", (176, 166), 84, rows(8, 61, 9, 1)),
    screen("detector_advanced", (176, 140), 58, rows(8, 24, 9, 1), [on("cart", 8 + 18 * n, 24) for n in range(9)]),
    screen("detector_tank", (176, 140), 58, [(26, 24)], [on("bucket", 26, 24)]),
    screen("detector_villager", (176, 166), 84, wells=[[61, 22, 54, 58]]),
    screen("bore", (176, 222), 140, [[17, 36]] + rows(62, 36, 6, 1) + rows(8, 72, 9, 1) + rows(8, 108, 9, 1),
           [on("bore", 17, 36), on("flames_out", 44, 37), *(on("track", 8 + 18 * n, 108) for n in range(9)), on("flames", 176, 0)]),
    screen("cart_track_relayer", (176, 166), 84, [(26, 43), (71, 43), (130, 43)],
           [on("track", 26, 43), arrow(46, 43), on("track", 71, 43), on("track", 130, 43)]),
    screen("cart_undercutter", (176, 205), 123,
           [(17, 45), (35, 45), (80, 45), (131, 45), (17, 87), (35, 87), (80, 87), (131, 87)], [arrow(55, 45), arrow(55, 87)]),
]


def write():
    art = MOD / "art"
    art.mkdir(exist_ok=True)
    (art / "gui.json").write_text(json.dumps({"screens": SCREENS}, indent=1) + "\n", encoding="utf-8")
    (art / "icons.json").write_text(json.dumps({"palette": PALETTE, "grids": GRIDS, "icons": []}, indent=1) + "\n", encoding="utf-8")
    return len(SCREENS)
