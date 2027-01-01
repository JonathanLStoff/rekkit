"""Asset version 3 for blocks, screens and effects: draws them from names and materials. CPU only.

Usage: python scripts/qa/texture_blocks.py <mod>

Opaque faces are drawn from nothing. A face with holes, a model sheet or a screen keeps the outline
its model or screen code needs, and everything inside that outline is drawn new.
"""
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from texture_kit import COLOURS, item, ramp, rng

ROOT = Path(__file__).resolve().parents[2]


def rgb(c):
    return np.array([int(c[i:i + 2], 16) for i in (0, 2, 4)])


def tone(colour, v):
    return ramp(colour)[np.clip(np.round(v), 0, 4).astype(int)]


def material(style, colour, key, h=16, w=16):
    """An opaque h x w surface."""
    r, (y, x) = rng(style, key), np.mgrid[:h, :w]
    n = r.random((h, w))
    v = 2 + (n > .8) * 1. - (n < .2)
    if style == "metal":
        v = 2 + ((x + 2 * y) % 11 < 2) * 1. - (r.random((h, 1)) < .2)
    elif style == "plank":
        row = y // 4
        v = 2 + (r.random((h, 1)) > .6) * 1. - (n < .12)
        v = np.where((y % 4 == 3) | ((x + row * 7) % 16 == 5), 0, v)
    elif style == "log":
        v = 2 + (((x + (r.random((1, w)) * 3).astype(int)) % 4) == 0) * 1. - ((x + y // 5) % 5 == 0) * 1.5
    elif style == "brick":
        v = np.where((y % 4 == 3) | ((x + (y // 4 % 2) * 4) % 8 == 7), 0, 2 + (y % 4 == 0) + (n > .85))
    elif style == "cobble":
        p = r.integers(0, 16, (14, 2))
        d = np.sort(np.stack([np.hypot((y - a + 8) % 16 - 8, (x - b + 8) % 16 - 8) for a, b in p]), 0)
        v = np.where(d[1] - d[0] < 1, 0, 3 - d[0] / 2.5 + (n > .85))
    elif style == "wool":
        v = 2 + ((x + y) % 4 == 0) * 1. - ((x - y) % 4 == 2)
    elif style == "panel":
        v = np.full((h, w), 2.) + ((x + y) % 7 == 0) * .6
        v[0], v[:, 0], v[-1], v[:, -1] = 3, 3, 1, 1
    return tone(colour, v)


def box(a, x0, y0, x1, y1, colour, edge=None):
    a[y0:y1 + 1, x0:x1 + 1] = rgb(edge or colour)
    if edge:
        a[y0 + 1:y1, x0 + 1:x1] = rgb(colour)


def lens(a, colour, rim="3c4048"):
    """A diamond-shaped sensor eye."""
    y, x = np.mgrid[:16, :16]
    d = abs(x - 7.5) + abs(y - 7.5)
    a[d <= 5] = rgb(rim)
    t = ramp(colour)
    a[d <= 3] = t[2]
    a[(d <= 3) & (x + y < 14)] = t[4]
    a[(d <= 3) & (x + y > 16)] = t[1]


def inside(image, style, colour, key, outline=True):
    """New paint inside an outline the model needs."""
    alpha = np.asarray(image.convert("RGBA"))[..., 3]
    a = material(style, colour, key, *alpha.shape)
    if outline:
        on = np.pad(alpha > 0, 1)
        rim = ~(on[:-2, 1:-1] & on[2:, 1:-1] & on[1:-1, :-2] & on[1:-1, 2:]) & (alpha > 0)
        a[rim] = ramp(colour)[0]
    return np.dstack([a, alpha])


DETECTORS = {13: ("item", "plank", "a87c4c"), 29: ("any", "noise", "8c8e94"), 45: ("empty", "brick", "9a9ca0"), 61: ("mob", "cobble", "6c8458"), 77: ("powered", "cobble", "84868c"),
             93: ("player", "panel", "a4a6ac"), 109: ("explosive", "plank", "c8a064"), 125: ("animal", "log", "9a7440"), 141: ("tank", "brick", "a85440"), 157: ("advanced", "panel", "c0b4d8"),
             173: ("energy", "metal", "c4ccd4"), 189: ("age", "log", "c0a468"), 205: ("train", "brick", "5c2c38"), 221: ("sheep", "wool", "dcdce0"), 237: ("villager", "wool", "a4603c")}


def rustyrails(draw, old):
    for first, (name, style, colour) in DETECTORS.items():
        for at, eye in ((first, None), (first + 1, "50545c"), (first + 2, "f03020")):
            a = material(style, colour, name)
            if eye:
                lens(a, eye)
            draw(f"block/railcraft_{at}", a)
    for first, arrow in ((202, 1), (218, -1)):
        draw(f"block/machines_{first}", material("metal", "b8c4cc", "energy loader"))
        side = material("metal", "b8c4cc", "energy loader side")
        box(side, 2, 5, 13, 10, "2c3440", "59636e")
        for x in (4, 7, 10):
            for k in range(3):
                side[(6 + k) if arrow > 0 else (9 - k), x + (k == 1)] = rgb("f4cc38")
        draw(f"block/machines_{first + 1}", side)
        front = material("metal", "b8c4cc", "energy loader front")
        box(front, 4, 1, 11, 14, "2c3440", "59636e")
        for k in range(5):
            box(front, 6, 3 + 2 * k, 9, 3 + 2 * k, "f4cc38" if (k >= 2) == (arrow > 0) else "5c5430")
        draw(f"block/machines_{first + 2}", front)
    for first, arrow in ((122, 1), (138, -1)):
        side = material("metal", "8c94a8", "item loader")
        for k in range(4):
            box(side, 4 + k, (4 + k) if arrow > 0 else (11 - k), 11 - k, (4 + k) if arrow > 0 else (11 - k), "e8a030")
        draw(f"block/machines_{first + 1}", side)
    a = material("cobble", "4c3c6c", "sentinel")
    lens(a, "d8b030", "241c38")
    draw("block/machines_200", a)
    a = inside(old("block/machines_184"), "cobble", "4c3c6c", "sentinel side")
    a[2:5, 6:10, :3] = rgb("38c8b0")
    draw("block/machines_184", a)
    for at, colour in ((101, "d8a030"), (117, "3cb45c"), (119, "4878d0"), (120, "c84848")):
        a = inside(old(f"block/railcraft_{at}"), "noise", "6c7480", at)
        a[5:11, 5:11, :3] = rgb("343a44")
        a[6:10, 6:10, :3] = ramp(colour)[2]
        a[6, 6:9, :3] = ramp(colour)[4]
        draw(f"block/railcraft_{at}", a)
    draw("block/cart_loco_steam_2", inside(old("block/cart_loco_steam_2"), "metal", "5c6a78", "loco"))


SCREENS = dict(black="3c4454", blue="3880d8", brown="a06c40", green="48b048", red="d84058", white="d4dce8", yellow="e0b030")


def applied_energistics(draw, old):
    y, x = np.mgrid[:16, :16]

    def case(key):
        return material("metal", "767e90", key)

    side = case("side")
    side[12:14], side[3:5, 2:14] = rgb("505868"), rgb("969eb0")
    side[3:5, 4:13:3] = rgb("505868")
    draw("block/block_side", side)
    bottom = case("bottom")
    box(bottom, 1, 1, 3, 3, "444c5c"), box(bottom, 12, 1, 14, 3, "444c5c"), box(bottom, 1, 12, 3, 14, "444c5c"), box(bottom, 12, 12, 14, 14, "444c5c")
    draw("block/block_bottom", bottom)
    top = case("top")
    top[(x - y) % 5 == 0] = rgb("8c94a8")
    box(top, 6, 6, 9, 9, "7c50c0", "444c5c")
    draw("block/block_top", top)
    chest = case("chest")
    chest[6:8] = rgb("444c5c")
    chest[9:14, 2:14:2] = rgb("8c94a8")
    draw("block/chest_side", chest)
    front = chest.copy()
    box(front, 5, 4, 10, 10, "b8d8f0", "343a48")
    draw("block/chest_front", front)
    for name, colour in SCREENS.items():
        t = ramp(colour)
        for kind in ("terminal", "crafting_terminal", "crafting_monitor", "storage_monitor", "storage_monitor_upgraded"):
            a = case(name)
            glass = (x >= 1) & (x <= 14) & (y >= 1) & (y <= 11)
            a[glass] = t[0]
            a[glass & ((x + y) % 9 < 2)] = t[1]
            a[13:15, 2:5], a[13:15, 11:14] = t[3], rgb("343a48")
            if kind == "terminal":
                for row, end in ((3, 12), (5, 8), (7, 10), (9, 6)):
                    a[row, 3:end] = t[4]
            elif kind == "crafting_terminal":
                for gy in (2, 5, 8):
                    for gx in (2, 5, 8):
                        a[gy:gy + 2, gx:gx + 2] = t[3]
                a[5:7, 11:14] = t[4]
            elif kind == "crafting_monitor":
                for k, top_at in enumerate((8, 5, 6, 3)):
                    a[top_at:11, 2 + 3 * k:4 + 3 * k] = t[3]
            else:
                a[4:9, 5:11], a[4, 5:11], a[4:9, 5] = t[2], t[4], t[3]
                if "upgraded" in kind:
                    a[13:15, 6:10] = rgb("e8b83c")
            draw(f"block/{name}_{kind}", a)
    for name in ("black", "blue", "brown", "green", "red", "yellow"):
        draw(f"block/dark_cable_{name}", inside(old(f"block/dark_cable_{name}"), "wool", SCREENS[name], "cable"))
    a = inside(old("block/torch_unlit"), "log", "6c6478", "emitter", False)
    a[:10, :, :3] = np.where((x + y)[:10, :, None] % 2, rgb("583048"), rgb("784060"))
    draw("block/torch_unlit", a)


TIERS = dict(basic="a0a4ac", hardened="a8b4b0", reinforced="dcd078", resonant="1c8c8c", creative="c050b8")


def thermal_rustpansion(draw, old):
    y, x = np.mgrid[:16, :16]
    ring = np.maximum(abs(x - 7.5), abs(y - 7.5))
    for tier, colour in TIERS.items():
        for where in ("bottom_blue", "bottom_orange", "top_blue"):
            a = inside(old(f"block/tank_{tier}_{where}"), "metal", colour, tier)
            port = "3c7cd8" if "blue" in where else "e88828"
            turn = abs(x - 7.5) + abs(y - 7.5)
            a[turn <= 5, :3] = ramp(port)[1]
            a[(turn <= 5) & (x + y < 15), :3] = ramp(port)[3]
            a[turn <= 2, :3] = ramp(colour)[4 if where.startswith("top") else 0]
            draw(f"block/tank_{tier}_{where}", a)
    draw("block/machine_top", material("panel", "8894a0", "machine top"))
    a = inside(old("block/machine_frame_top"), "metal", "8894a0", "frame", False)
    a[(ring > 6) & ((x + y) % 4 == 0), :3] = rgb("5c6874")
    draw("block/machine_frame_top", a)
    draw("block/plate_bottom", material("cobble", "787c84", "plate"))
    for name, ice, glow in (("precipitator_face", "5c7890", "88a4b8"), ("precipitator_face_active", "68c0ec", "e8f8ff")):
        a = material("panel", "8894a0", "precipitator")
        box(a, 2, 3, 13, 9, ice, "39434e")
        for fx, fy in ((4, 5), (7, 7), (10, 5), (12, 8)):
            a[fy, fx] = rgb(glow)
        box(a, 3, 11, 12, 13, "39434e")
        a[12, 4:12:2] = rgb(glow)
        draw(f"block/{name}", a)
    for name in ("tesseract", "frame_tesseract_empty"):
        a = inside(old(f"block/{name}"), "cobble", "2c8c84" if name == "tesseract" else "6c7c84", name, False)
        corner = (ring > 4) & (abs(abs(x - 7.5) - abs(y - 7.5)) < 2)
        a[corner, :3] = ramp("50d8c0" if name == "tesseract" else "a8b4bc")[3]
        draw(f"block/{name}", a)
    a = inside(old("block/lamp_effect"), "wool", "f4ecc0", "lamp", False)
    draw("block/lamp_effect", a)
    for k in (0, 1):
        a = inside(old(f"block/cell_meter_{k}"), "plank", "40343c", "meter", False)
        for row in range(3, 13, 3):
            a[row, 6:10, :3] = rgb("7c3038")
        if k:
            a[11:13, 5:11, :3] = rgb("ff7040")
        draw(f"block/cell_meter_{k}", a)
    draw("block/dynamo_coil_redstone", inside(old("block/dynamo_coil_redstone"), "log", "c83028", "coil"))
    for path in sorted((ROOT / "mods/thermal_rustpansion/content/assets/thermal_rustpansion/textures/gui").glob("*.png")):
        if path.stem != "slider_light":
            draw(f"gui/{path.stem}", soft_panel(old(f"gui/{path.stem}")))


def soft_panel(image, light="a6acba", well="d2d6e0", edge="5a6070", shine="c0c4d0"):
    """Swaps the stock grey panel for a slate one with light slots; every slot stays where the screen code puts it."""
    a = np.asarray(image.convert("RGBA")).copy()
    c = a[..., :3].astype(int)
    grey = (np.ptp(c, 2) < 9) & (a[..., 3] > 0)
    v = c.mean(2)
    for low, high, colour in ((1, 120, edge), (120, 170, well), (170, 225, light), (225, 256, shine)):
        a[grey & (v >= low) & (v < high), :3] = rgb(colour)
    return a


def dark_frame(image, colour):
    a = np.asarray(image.convert("RGBA")).copy()
    v = np.interp(a[..., :3].mean(2), (0, 60, 139, 198, 255), (4, 0, 3, 1, 2))
    a[..., :3] = tone(colour, v)
    return a


def computercraft(draw, old):
    draw("gui/corners", dark_frame(old("gui/corners"), "4c5260"))
    draw("gui/corners_advanced", dark_frame(old("gui/corners_advanced"), "7c5c18"))


def ccrustsensors(draw, old):
    for name in ("remote_sensor", "sensor_controller"):
        image = old(f"gui/{name}")
        black = (np.asarray(image)[..., :3].max(2) < 9) & (np.asarray(image)[..., 3] > 0)
        a = dark_frame(image, "4c5868")
        a[black, :3] = rgb("10161c")
        draw(f"gui/{name}", a)


WIRES = "white orange magenta light_blue yellow lime pink gray light_gray cyan purple blue brown green red black".split()


def rustpower_2(draw, old):
    y, x = np.mgrid[:16, :16]
    for k, name in enumerate(WIRES):
        colour = COLOURS[name]
        top = tone(colour, 2 + (y % 4 == 0) * 1. - (y % 4 == 3) + (x % 8 == 1) * .6)
        draw(f"block/redpower1_{16 + k:03d}", top)
        for first, core in ((32, "7c2018"), (48, "ff4020")):
            end = tone(colour, 1 + ((x + y) % 3 == 0) * 1.)
            end[(abs(x - 7.5) < 1) | (y == 14)] = rgb(core)
            draw(f"block/redpower1_{first + k:03d}", end)
    a = material("wool", "50545c", "jacket")
    a[(abs(x - 7.5) + abs(y - 7.5)) < 4] = rgb("4080e0")
    draw("block/redpower1_010", a)
    lamp = tone("e8ecf4", 3 - ((x % 5 == 2) | (y % 5 == 2)) * 1. + ((x % 5 == 4) & (y % 5 == 4)))
    draw("block/lighting1_032", lamp)

    beige = "c4b898"
    case = lambda key: material("panel", beige, key)
    a = material("brick", "2c9cac", "io")
    box(a, 5, 5, 10, 10, "f0c040", "1c3c48")
    draw("block/control1_002", a)
    a = material("noise", "2c6c48", "board")
    a[14:] = tone("2c6c48", np.where(x[14:] % 3 == 0, 4, 1))
    draw("block/control1_017", a)
    a = material("noise", "2c6c48", "board top")
    a[(x % 4 == 1) & (y % 8 < 6)] = rgb("d8b048")
    box(a, 6, 9, 10, 12, "20242c")
    draw("block/control1_018", a)
    a = case("monitor")
    box(a, 1, 1, 14, 10, "143c28", "5c5440")
    for row, end in ((3, 9), (5, 12), (7, 6)):
        a[row, 3:end] = rgb("50e080")
    a[13, 10:13] = rgb("50e080")
    draw("block/control1_019", a)
    a = case("side")
    a[3:13:2, 9:14] = rgb("7c7050")
    draw("block/control1_020", a)
    a = case("drive side")
    a[10:14, 2:14:3] = rgb("7c7050")
    draw("block/control1_022", a)
    a = material("metal", "6c6858", "computer base")
    for fx, fy in ((1, 2), (12, 2), (1, 12), (12, 12)):
        box(a, fx, fy, fx + 2, fy + 1, "2c2a24")
    draw("block/control1_023", a)
    a = case("cpu")
    box(a, 2, 2, 8, 4, "3c3828")
    a[7:13:2, 2:14] = rgb("8c8060")
    a[3, 11], a[3, 13] = rgb("50e080"), rgb("f05030")
    draw("block/control1_024", a)
    for at, key in ((32, "ram side"), (33, "ram front"), (34, "ram top")):
        a = material("noise", "2c6c48", key)
        if at == 34:
            for cy in (2, 9):
                box(a, 2, cy, 6, cy + 4, "20242c", "4c525c"), box(a, 9, cy, 13, cy + 4, "20242c", "4c525c")
        else:
            a[12:14, ::2] = rgb("d8b048")
            box(a, 3, 4, 12, 8, "20242c")
        draw(f"block/control1_{at:03d}", a)

    for at, colour, style in ((16, "5c84b4", "metal"), (17, "4ca0c0", "metal"), (18, "58d0f0", "metal"), (19, "44505c", "wool"), (20, "40c0f0", "wool"), (21, "44505c", "metal"),
                              (22, "5c84b4", "brick"), (23, "5c84b4", "panel"), (24, "4c5c74", "cobble"), (25, "8ca8c8", "metal"), (26, "e0a030", "log")):
        draw(f"block/compat1_{at:03d}", inside(old(f"block/compat1_{at:03d}"), style, colour, at))
    draw("block/compat1_000", material("metal", "5c84b4", "engine"))
    for at in (34, 35, 36, 37):
        draw(f"block/array1_{at:03d}", inside(old(f"block/array1_{at:03d}"), "log", "948c7c", at, False))
    for name, colour, style in (("lighting1_054", "a0a8b4", "wool"), ("lighting1_055", "a0a8b4", "wool"), ("machine1_018", "40a8b0", "brick"), ("machine1_020", "40a8b0", "brick"),
                                ("machine1_041", "7c8ca8", "cobble"), ("machine1_042", "7c8ca8", "log"), *((f"machine2_{k:03d}", "84603c", "log") for k in range(18, 25))):
        draw(f"block/{name}", inside(old(f"block/{name}"), style, colour, name, False))

    image = np.asarray(old("block/vawt").convert("RGBA"))
    c, a = image[..., :3].astype(int), image.copy()
    h, w = c.shape[:2]
    wood = (c[..., 0] - c[..., 2] > 40)
    iron = ~wood & (c.mean(2) < 150)
    a[..., :3] = tone("c8d4c0", 2 + (np.mgrid[:h, :w][0] % 6 == 0) * 1. - (np.mgrid[:h, :w][1] % 6 == 0))
    a[wood, :3] = material("plank", "a87444", "vane", h, w)[wood]
    a[iron, :3] = material("metal", "5c6878", "shaft", h, w)[iron]
    draw("block/vawt", a)


def glow(size, frame, arms, colour, spread=.33, twist=0., core=.12):
    """A soft light with `arms` arms, fading from near white to `colour`."""
    y, x = (np.mgrid[:size, :size] - (size - 1) / 2) / (size / 2)
    d, t = np.hypot(x, y), np.arctan2(y, x)
    arm = .5 + .5 * np.cos(arms * (t + twist * d) + frame) if arms else 1
    power = np.clip(np.exp(-(d / core)**2) + np.exp(-(d / spread)**2) * arm**2, 0, 1) * np.clip((1 - d) * 4, 0, 1)
    mix = np.clip(power, 0, 1)[..., None]
    return np.dstack([(rgb(colour) * (1 - mix) + 250 * mix).astype(np.uint8), (power * 255).astype(np.uint8)])


def thaumrust_4(draw, old):
    for name, colour, gem in (("essentia_mirror_frame", "9c74c8", "60e0c8"), ("magic_mirror_frame", "d89c34", "9050e0")):
        y, x = np.mgrid[:16, :16]
        image = old(f"block/{name}").convert("RGBA")
        rim = np.maximum(abs(x - 7.5), abs(y - 7.5)) > 5
        a = np.dstack([material("noise", "3c3458", name), np.asarray(image)[..., 3]])
        a[rim, :3] = tone(colour, 2 + ((x + y) % 4 == 0) * 2. - ((x - y) % 4 == 0))[rim]
        for gy, gx in ((1, 7), (7, 1), (13, 7), (7, 13)):
            a[gy:gy + 2, gx:gx + 2, :3] = rgb(gem)
        draw(f"block/{name}", a)
    y, x = np.mgrid[:16, :16]
    d = np.hypot((x - 9) * .8, (y - 6) * 1.1)
    a = tone("dcd8c8", 2 + (d.astype(int) % 3 == 0) * 1. - (d.astype(int) % 3 == 1))
    a[d < 2] = rgb("6c5c88")
    draw("block/silverwood_knot", a)


def thaumrust_3(draw, old):
    draw("block/bolt_core", glow(32, 0, 4, "9880f0", .5, 0, .16))
    draw("block/bolt_glow", glow(32, 0, 0, "9080e0", .6))
    draw("particle/wisp", glow(32, 0, 5, "b8a8f0", .55, 1.5, .25))
    draw("block/pure", glow(256, 0, 8, "f0c860", .5, 2, .15))
    for k in range(16):
        draw(f"particle/bore_sparkle_{k}", glow(32, k * np.pi / 8, 3, "80d8c0", .45, 5, .14))
    for k in range(4):
        draw(f"particle/sparkle_{k}", glow(32, np.pi * k / 2, 2, "d0b8f8", .45 - .07 * k, 0, .1))
    draw("particle/burst_1", glow(128, 0, 6, "70d8a0", .5, 3, .1))
    for name, style, colour in (("crucible_bottom", "noise", "5c6078"), ("crucible_inner", "brick", "5c6078"), ("crystal_capacitor_all", "metal", "a87c4c"), ("tallow_candle", "log", "e0cc98"),
                                ("chesthungry", "plank", "7c5838"), ("restable", "plank", "54384c"), ("table", "plank", "64443c"), ("worktable", "plank", "54384c")):
        image = old(f"block/{name}").convert("RGBA")
        a, was = inside(image, style, colour, name, False), np.asarray(image)[..., :3].astype(int)
        special = (np.ptp(was, 2) > 45) | (was.mean(2) < 12) | (was.mean(2) > 130) if name in ("chesthungry", "restable", "worktable") else np.zeros(was.shape[:2], bool)
        if name == "chesthungry":
            a[special & (was.mean(2) < 12), :3] = rgb("200c18")
            a[special & (was.mean(2) >= 130), :3] = rgb("f0e4c0")
        elif special.any():
            shade = np.clip(was.mean(2)[special] / 30, 0, 4)
            a[special, :3] = tone("5840a0" if name == "restable" else "3878a0", shade)
        draw(f"block/{name}", a)
    for name in ("gui_arcanebore", "gui_arcaneworkbench", "guigolemclay", "guigolemiron", "guigolemstone", "guigolemwood", "guiresearchtable"):
        draw(f"gui/{name}", soft_panel(old(f"gui/{name}"), "b0a48c", "d8ceb4", "5c4c3c", "c8bca0"))
    a = np.asarray(old("gui/gui_research").convert("RGBA")).copy()
    wood = (a[..., 3] == 255) & (a[..., 0] > a[..., 2].astype(int) + 4) & (np.mgrid[:256, :256][0] < 230)
    a[wood, :3] = material("brick", "a87c94", "research frame", 256, 256)[wood]
    draw("gui/gui_research", a)
    for name in ("pickaxe", "shovel"):
        draw(f"item/thaumium_{name}", item(f"thaumium_{name}"))


def main(mod):
    folder, count = ROOT / "mods" / mod / "content" / "assets" / mod / "textures", 0

    def draw(name, a):
        nonlocal count
        path = folder / f"{name}.png"
        if path.is_file():
            Image.fromarray(np.asarray(a).astype(np.uint8)).save(path)
            count += 1
        elif not re.search("terminal|monitor", name):
            sys.exit(f"{path} is missing")

    globals()[mod](draw, lambda name: Image.open(folder / f"{name}.png").convert("RGBA"))
    print(f"{mod}: drew {count}")


if __name__ == "__main__":
    main(sys.argv[1])
