"""The drawing kit behind a mod's gen_art.py: draw 16 x 16 textures in code, written as `.pixels` for scripts/art.py.

A drawing function is registered with @art(name, ...) and gets a Canvas and the index of the name it draws. Drawings
are made from shapes and colours in the mod's own script; nothing here reads a PNG, so no original can leak in.
"""
import json
import math
import random
import re
import sys

CHARS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!$%&*+-/<=>?@^_~"
DRAWINGS = {}


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) if isinstance(c, str) else tuple(c)


def shade(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in hx(c))


class Canvas:
    def __init__(self, seed=0):
        self.px = {}
        self.rng = random.Random(seed)

    def dot(self, x, y, c):
        if 0 <= x < 16 and 0 <= y < 16:
            if c is None:
                self.px.pop((x, y), None)
            else:
                self.px[x, y] = hx(c)

    def rect(self, x0, y0, x1, y1, c):  # corners inclusive
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.dot(x, y, c)

    def frame(self, x0, y0, x1, y1, light, dark=None):
        self.rect(x0, y1, x1, y1, dark or light)
        self.rect(x1, y0, x1, y1, dark or light)
        self.rect(x0, y0, x1, y0, light)
        self.rect(x0, y0, x0, y1, light)

    def glyph(self, x, y, rows, colours):
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch in colours:
                    self.dot(x + i, y + j, colours[ch])

    def save(self, art, name):
        colours = sorted(set(self.px.values()))
        if len(colours) > len(CHARS):
            raise ValueError(f"{name}: {len(colours)} colours, at most {len(CHARS)}")
        key = dict(zip(colours, CHARS))
        lines = ["palette:"] + ["  %s #%02x%02x%02x" % (key[c], *c) for c in colours] + ["grid:"]
        lines += ["  " + "".join(key[self.px[x, y]] if (x, y) in self.px else "." for x in range(16)) for y in range(16)]
        out = art / f"{name}.pixels"
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text("\n".join(lines) + "\n", encoding="utf-8")


def art(*names):
    """Register a drawing function; it gets a Canvas and the index of the name being drawn."""
    def add(fn):
        for i, name in enumerate(names):
            DRAWINGS[name] = (fn, i)
        return fn
    return add


def cobble(c, tones=("#9a9a9a", "#868686", "#747474"), joint="#565656"):
    """Rounded stones: cells grown from jittered points, dark where two meet, lit from the top left."""
    pts = [(i * 5.3 + (j % 2) * 2.6 + c.rng.uniform(-1, 1), j * 4.2 + 1 + c.rng.uniform(-.8, .8), c.rng.choice(tones))
           for j in range(-1, 5) for i in range(-1, 5)]
    for y in range(16):
        for x in range(16):
            near = sorted((math.hypot((x - px) * .85, y - py), px, py, t) for px, py, t in pts)
            d, px, py, t = near[0]
            if near[1][0] - d < .75:
                c.dot(x, y, joint)
            else:
                c.dot(x, y, shade(t, 1.14 if (x - px) + (y - py) < -1.4 else .92 if (x - px) + (y - py) > 1.6 else 1))


def bricks(c, tones, joint, width=8, height=4, bevel=True):
    for y in range(16):
        row = y // height
        for x in range(16):
            u = (x + (width // 2 if row % 2 else 0)) % 16
            tone = tones[(u // width * 2 + row * 3) % len(tones)]
            if y % height == height - 1 or u % width == width - 1:
                c.dot(x, y, joint)
            elif bevel and (y % height == 0 or u % width == 0):
                c.dot(x, y, shade(tone, 1.13))
            else:
                c.dot(x, y, shade(tone, c.rng.choice((1, 1, .95))))


def write(art_dir):
    """Write every registered drawing (or those matching the regex in argv) under art_dir/textures."""
    want = re.compile(sys.argv[1]) if len(sys.argv) > 1 else None
    done = 0
    for name, (fn, i) in DRAWINGS.items():
        path = name if "/" in name else f"block/{name}"
        if want and not want.search(path):
            continue
        c = Canvas(path)
        fn(c, i)
        c.save(art_dir / "textures", path)
        done += 1
    print(f"{done} art sources written to {art_dir.as_posix()}/textures")


def record(mod_dir, sheets=()):
    """List the mod's drawings, gui.json screens and other drawn sheets as generated in asset-map.json, before `make art` reads it."""
    path = mod_dir / "asset-map.json"
    amap = json.loads(path.read_text(encoding="utf-8"))
    entries = {g["out"]: g for g in amap.get("generated", [])}
    base = f"content/assets/{mod_dir.name}"
    for src in (mod_dir / "art").rglob("*.pixels"):
        rel = src.relative_to(mod_dir / "art").with_suffix(".png").as_posix()
        entries.setdefault(f"{base}/{rel}", {"source": src.relative_to(mod_dir).as_posix(), "out": f"{base}/{rel}", "origin": "generated"})
    for spec in json.loads((mod_dir / "art/gui.json").read_text(encoding="utf-8"))["screens"]:
        entries[spec["out"]] = {"source": "art/gui.json", "out": spec["out"], "origin": "generated", "method": "gui-art"}
    for name in sheets:
        out = f"{base}/textures/{name}.png"
        entries[out] = {"source": "gen_art.py", "out": out, "origin": "generated"}
    amap["generated"] = sorted(entries.values(), key=lambda g: g["out"])
    path.write_text(json.dumps(amap, indent=2) + "\n", encoding="utf-8")
