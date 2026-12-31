"""Drawing kit for Forestry's own pixel art: a canvas, shade ramps and box-unwrap helpers.

A family module (families/<name>.py) has `pics()` -> {texture path without .png: Canvas} and, if its
layers are tinted in the game, `previews()` -> {label: [(texture path, "#rrggbb"), ...]}.
render.py writes them out.
"""
import colorsys

CLEAR = (0, 0, 0, 0)


def rgb(c):
    """'#rrggbb' or a tuple -> an RGBA tuple."""
    if isinstance(c, str):
        c = c.lstrip("#")
        c = tuple(int(c[i:i + 2], 16) for i in range(0, len(c), 2))
    return tuple(c) + (255,) if len(c) == 3 else tuple(c)


def ramp(base, n=5, spread=0.62):
    """n shades of one material, dark to light, the middle one `base`: shadows turn bluish, lights warm."""
    h, s, v = colorsys.rgb_to_hsv(*(x / 255 for x in rgb(base)[:3]))
    out = []
    for i in range(n):
        t = (i / (n - 1) - 0.5) * 2 * spread
        val = v * (1 + t * 0.95) if t < 0 else v + (1 - v) * t * 0.75
        sat = min(1, s * (1 - t * 0.25)) if t < 0 else s * (1 - t * 0.55)
        hue = (h + (0.02 if t < 0 else -0.012) * abs(t) * (1 if h > 0.15 else -1)) % 1 if s else h
        out.append(tuple(round(c * 255) for c in colorsys.hsv_to_rgb(hue, sat, val)) + (255,))
    return out


def pick(seed, x, y, n):
    """A fixed pseudo-random number 0..n-1 for a place: for sparse, repeatable detail (a knot, a pebble)."""
    v = (x * 374761393 + y * 668265263 + sum(ord(c) * 31 ** (i % 6) for i, c in enumerate(str(seed))) * 2147483647) & 0xFFFFFFFF
    v = ((v ^ (v >> 13)) * 1274126177) & 0xFFFFFFFF
    return (v ^ (v >> 16)) % n


class Canvas:
    def __init__(self, w=16, h=16, fill=None):
        self.w, self.h = w, h
        self.p = [[rgb(fill) if fill else CLEAR for _ in range(w)] for _ in range(h)]

    def get(self, x, y):
        return self.p[y][x] if 0 <= x < self.w and 0 <= y < self.h else CLEAR

    def px(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.p[y][x] = rgb(c)

    def rect(self, x, y, w, h, c):
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.px(i, j, c)

    def frame(self, x, y, w, h, c):
        self.rect(x, y, w, 1, c), self.rect(x, y + h - 1, w, 1, c)
        self.rect(x, y, 1, h, c), self.rect(x + w - 1, y, 1, h, c)

    def bevel(self, x, y, w, h, r):
        """A raised plate in ramp r: lit top and left edge, shaded bottom and right, flat middle."""
        self.rect(x, y, w, h, r[2])
        self.rect(x, y, w, 1, r[3]), self.rect(x, y, 1, h, r[3])
        self.rect(x, y + h - 1, w, 1, r[1]), self.rect(x + w - 1, y, 1, h, r[1])

    def line(self, x0, y0, x1, y1, c):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(n + 1):
            self.px(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n), c)

    def disc(self, cx, cy, r, c):
        """Filled circle; use .5 centres for even diameters."""
        for y in range(self.h):
            for x in range(self.w):
                if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                    self.px(x, y, c)

    def grid(self, rows, pal, x=0, y=0):
        """Pixel art as text: one string a row, a character a pixel, '.' or ' ' leaves the pixel alone."""
        rows = rows.strip("\n").split("\n") if isinstance(rows, str) else rows
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch not in ". ":
                    self.px(x + i, y + j, pal[ch])
        return self

    def stamp(self, other, x=0, y=0):
        for j in range(other.h):
            for i in range(other.w):
                if other.p[j][i][3]:
                    self.px(x + i, y + j, other.p[j][i])
        return self

    def outline(self, c):
        """A 1 px outline in the clear pixels round the drawing."""
        edge = [(x, y) for y in range(self.h) for x in range(self.w) if not self.p[y][x][3]
                and any(self.get(x + dx, y + dy)[3] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))]
        for x, y in edge:
            self.px(x, y, c)
        return self

    def mirror(self):
        out = Canvas(self.w, self.h)
        out.p = [row[::-1] for row in self.p]
        return out

    def crop(self, x, y, w, h):
        out = Canvas(w, h)
        out.p = [[self.get(i, j) for i in range(x, x + w)] for j in range(y, y + h)]
        return out


def strip(frames):
    """Animation frames of one size -> the vertical strip."""
    out = Canvas(frames[0].w, frames[0].h * len(frames))
    out.p = [row for f in frames for row in f.p]
    return out


def box(u, v, dx, dy, dz):
    """The rectangles (x, y, w, h) of a dx * dy * dz box unwrapped at (u, v) as entity models do."""
    return {"left": (u, v + dz, dz, dy), "front": (u + dz, v + dz, dx, dy),
            "right": (u + dz + dx, v + dz, dz, dy), "back": (u + 2 * dz + dx, v + dz, dx, dy),
            "top": (u + dz, v, dx, dz), "bottom": (u + dz + dx, v, dx, dz)}
