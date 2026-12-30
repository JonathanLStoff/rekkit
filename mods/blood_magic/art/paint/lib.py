"""Drawing kit for Blood Magic's own art: every picture is drawn from these shapes and hand-typed stamps, never from another image."""
from __future__ import annotations

from PIL import Image

TEXTURES: dict[str, tuple[int, int, object]] = {}  # "block/blood_rune_all" -> (w, h, draw function)


def tex(name: str, w: int = 16, h: int | None = None):
    """Decorator: register draw(c) as the painter of textures/<name>.png."""
    def add(fn):
        TEXTURES[name] = (w, h or w, fn)
        return fn
    return add


def rgb(c):
    if isinstance(c, str):
        c = c.lstrip("#")
        return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))
    return tuple(c[:3])


def shade(c, f: float):
    """f < 1 darker (shifted cool), f > 1 lighter (shifted to white)."""
    r, g, b = rgb(c)
    if f <= 1:
        return tuple(round(v * f) for v in (r, g)) + (round(b * (f + (1 - f) * 0.15)),)
    t = min(1.0, f - 1)
    return tuple(round(v + (255 - v) * t) for v in (r, g, b))


def mix(a, b, t: float):
    a, b = rgb(a), rgb(b)
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


FONT = {k: v.split("/") for k, v in {
    "0": "###/#.#/#.#/#.#/###", "1": ".#./##./.#./.#./###", "2": "##./..#/.#./#../###", "3": "##./..#/.#./..#/##.",
    "4": "#.#/#.#/###/..#/..#", "A": ".#./#.#/###/#.#/#.#", "B": "##./#.#/##./#.#/##.", "C": ".##/#../#../#../.##",
    "D": "##./#.#/#.#/#.#/##.", "E": "###/#../##./#../###", "I": "###/.#./.#./.#./###", "M": "#.#/###/###/#.#/#.#",
    "N": "##./#.#/#.#/#.#/#.#", "P": "##./#.#/##./#../#..", "R": "##./#.#/##./#.#/#.#", "S": ".##/#../.#./..#/##.",
    "T": "###/.#./.#./.#./.#.", "X": "#.#/#.#/.#./#.#/#.#", "-": ".../.../###/.../..."}.items()}


class Canvas:
    """Integer pixels, y down. Rects are x0,y0 inclusive to x1,y1 EXCLUSIVE (like the UV dumps); reversed corners are fine."""

    def __init__(self, w: int, h: int):
        self.w, self.h = w, h
        self.p: dict[tuple[int, int], tuple[int, int, int, int]] = {}

    def px(self, x, y, c, a=255):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            if c is None:
                self.p.pop((x, y), None)
            else:
                self.p[x, y] = (*rgb(c), a)

    @staticmethod
    def box(u, v, w, h, d):
        """Box UV of a w x h x d model box at texture offset (u, v): face -> (x0, y0, x1, y1)."""
        return {"top": (u + d, v, u + d + w, v + d), "bottom": (u + d + w, v, u + d + 2 * w, v + d),
                "right": (u, v + d, u + d, v + d + h), "front": (u + d, v + d, u + d + w, v + d + h),
                "left": (u + d + w, v + d, u + 2 * d + w, v + d + h), "back": (u + 2 * d + w, v + d, u + 2 * (d + w), v + d + h)}

    @staticmethod
    def norm(x0, y0, x1, y1):
        x0, x1, y0, y1 = min(x0, x1), max(x0, x1), min(y0, y1), max(y0, y1)
        return round(x0), round(y0), max(round(x1), round(x0) + 1), max(round(y1), round(y0) + 1)

    def rect(self, x0, y0, x1, y1, c):
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        for y in range(y0, y1):
            for x in range(x0, x1):
                self.px(x, y, c)

    def frame(self, x0, y0, x1, y1, c, t=1):
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        self.rect(x0, y0, x1, y0 + t, c); self.rect(x0, y1 - t, x1, y1, c)
        self.rect(x0, y0, x0 + t, y1, c); self.rect(x1 - t, y0, x1, y1, c)

    def plate(self, x0, y0, x1, y1, c, t=1, sunk=False):
        """A metal plate: flat fill, lit top/left edge, dark bottom/right edge (swapped when sunk)."""
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        hi, lo = shade(c, 1.3), shade(c, 0.6)
        if sunk:
            hi, lo = lo, hi
        self.rect(x0, y0, x1, y1, c)
        if x1 - x0 < 3 or y1 - y0 < 3:
            return
        self.rect(x0, y1 - t, x1, y1, lo); self.rect(x1 - t, y0, x1, y1, lo)
        self.rect(x0, y0, x1 - t, y0 + t, hi); self.rect(x0, y0, x0 + t, y1 - t, hi)

    def tube(self, x0, y0, x1, y1, c, horizontal=False):
        """A cylinder seen from the side: light band left of centre, dark edges."""
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        n = (y1 - y0) if horizontal else (x1 - x0)
        for i in range(n):
            t = (i + 0.5) / n
            f = 0.55 if t < 0.12 else 0.85 if t < 0.25 else 1.3 if t < 0.42 else 1.0 if t < 0.68 else 0.78 if t < 0.88 else 0.5
            if horizontal:
                self.rect(x0, y0 + i, x1, y0 + i + 1, shade(c, f))
            else:
                self.rect(x0 + i, y0, x0 + i + 1, y1, shade(c, f))

    def disc(self, cx, cy, r, c, r_in=0.0):
        """Filled circle, or a ring when r_in > 0. Centre may be .5 for even sizes."""
        for y in range(int(cy - r - 1), int(cy + r + 2)):
            for x in range(int(cx - r - 1), int(cx + r + 2)):
                d = (x - cx) ** 2 + (y - cy) ** 2
                if r_in * r_in <= d <= r * r:
                    self.px(x, y, c)

    def line(self, x0, y0, x1, y1, c, t=1):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(int(n) + 1):
            x, y = round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)
            self.rect(x, y, x + t, y + t, c)

    def hazard(self, x0, y0, x1, y1, a="#e0b020", b="#26262a", step=4):
        """Diagonal warning stripes."""
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        for y in range(y0, y1):
            for x in range(x0, x1):
                self.px(x, y, a if ((x + y) // step) % 2 else b)

    def rivets(self, x0, y0, x1, y1, c, inset=2):
        """One rivet in each corner."""
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        for x in (x0 + inset, x1 - inset - 1):
            for y in (y0 + inset, y1 - inset - 1):
                self.px(x, y, shade(c, 1.5)); self.px(x + 1, y + 1, shade(c, 0.45))

    def vent(self, x0, y0, x1, y1, c, gap=3):
        """Horizontal louvres."""
        x0, y0, x1, y1 = self.norm(x0, y0, x1, y1)
        self.rect(x0, y0, x1, y1, shade(c, 0.4))
        for y in range(y0, y1, gap):
            self.rect(x0, y, x1, y + 1, shade(c, 1.15))

    def stamp(self, rows, x, y, colours, scale=1):
        """rows: "ab./..c" or a list; `.` and space are skipped; colours maps each character."""
        rows = rows.split("/") if isinstance(rows, str) else rows
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch in ". ":
                    continue
                self.rect(x + i * scale, y + j * scale, x + (i + 1) * scale, y + (j + 1) * scale, colours[ch])

    def text(self, s, x, y, c, scale=1):
        for i, ch in enumerate(s):
            if ch in FONT:
                self.stamp(FONT[ch], x + i * 4 * scale, y, {"#": c}, scale)

    def outline(self, c="#1c1c22"):
        """A dark outline around everything drawn so far (for item icons)."""
        for x, y in list(self.p):
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if (x + dx, y + dy) not in self.p:
                    self.px(x + dx, y + dy, c)

    def image(self):
        im = Image.new("RGBA", (self.w, self.h))
        for (x, y), c in self.p.items():
            im.putpixel((x, y), c)
        return im
