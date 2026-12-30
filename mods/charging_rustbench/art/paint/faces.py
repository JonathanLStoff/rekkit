from pathlib import Path

PAL = {
    "k": "#1c2026", "d": "#3a424c", "m": "#5b6672", "l": "#8794a1", "h": "#b9c4cd", "r": "#14171b",
    "c": "#c97a3a", "s": "#8a4d22", "e": "#f0b070",
    "w": "#7a5230", "v": "#54361d", "t": "#9c6e42",
}
TIERS = {
    1: ("#e0a526", "#8f6414", "#ffd76a"),
    2: ("#2fb3b8", "#17696f", "#8ceeec"),
    3: ("#d8433a", "#84211d", "#ff9a86"),
}
OUT = Path(__file__).resolve().parent.parent / "textures" / "block"


class Face:
    def __init__(self):
        self.g = [["m"] * 16 for _ in range(16)]

    def rect(self, x, y, w, h, c):
        assert x >= 0 and y >= 0 and x + w <= 16 and y + h <= 16
        for j in range(y, y + h):
            self.g[j][x:x + w] = [c] * w

    def bevel(self, x, y, w, h, fill, lit, dark):
        self.rect(x, y, w, h, fill)
        self.rect(x, y, w, 1, lit)
        self.rect(x, y, 1, h, lit)
        self.rect(x, y + h - 1, w, 1, dark)
        self.rect(x + w - 1, y, 1, h, dark)


def body():
    f = Face()
    f.rect(0, 0, 16, 16, "k")
    f.bevel(1, 1, 14, 14, "m", "l", "d")
    return f


def side_body():
    f = body()
    f.rect(0, 0, 16, 1, "t")
    f.rect(0, 1, 16, 1, "w")
    f.rect(0, 2, 16, 1, "v")
    f.rect(1, 3, 14, 1, "l")
    return f


def pips(f, tier, cx, y, h=3):
    x = cx - tier
    for i in range(tier):
        f.rect(x + 2 * i, y, 1, h, "A")
        f.rect(x + 2 * i, y, 1, 1, "L")


def top(tier):
    f = Face()
    f.bevel(0, 0, 16, 16, "w", "t", "v")
    f.bevel(1, 1, 14, 14, "r", "k", "l")
    f.rect(2, 2, 12, 1, "A")
    for x in (2, 5, 9, 12):
        for y in (4, 7, 10):
            f.rect(x, y, 2, 2, "d")
            f.rect(x, y, 1, 1, "e")
            f.rect(x + 1, y, 1, 1, "c")
            f.rect(x, y + 1, 1, 1, "c")
            f.rect(x + 1, y + 1, 1, 1, "s")
    f.rect(2, 13, 12, 1, "d")
    return f


def bottom(tier):
    f = body()
    for x in (2, 12):
        f.bevel(x, 1, 2, 14, "w", "t", "v")
    for x in (5, 10):
        for y in (3, 12):
            f.rect(x, y, 1, 1, "h")
            f.rect(x, y + 1, 1, 1, "d")
    f.rect(6, 6, 4, 4, "D")
    f.rect(7, 7, 2, 2, "r")
    return f


def front(tier):
    f = side_body()
    f.bevel(4, 4, 8, 6, "r", "h", "l")
    for x in (6, 9):
        f.rect(x, 5, 1, 4, "c")
        f.rect(x, 5, 1, 1, "e")
        f.rect(x, 8, 1, 1, "s")
    for x in (2, 13):
        f.rect(x, 4, 1, 6, "A")
        f.rect(x, 4, 1, 1, "L")
    pips(f, tier, 8, 11)
    return f


def back(tier):
    f = side_body()
    f.bevel(5, 3, 6, 6, "A", "L", "D")
    for x, y in ((5, 3), (10, 3), (5, 8), (10, 8)):
        f.rect(x, y, 1, 1, "m")
    f.rect(7, 5, 2, 2, "r")
    for y in (10, 12):
        f.rect(2, y, 6, 1, "r")
        f.rect(2, y + 1, 6, 1, "l")
    pips(f, tier, 12, 11)
    return f


def side(tier, mirror):
    f = side_body()
    cable_x, pip_cx = (10, 6) if mirror else (4, 10)
    f.bevel(2, 4, 12, 10, "d", "k", "l")
    f.rect(cable_x, 5, 2, 8, "A")
    f.rect(cable_x, 5, 1, 8, "L")
    for y in (6, 9, 11):
        f.rect(cable_x, y, 2, 1, "D")
    pips(f, tier, pip_cx, 7)
    return f


FACES = {
    "top": top, "bottom": bottom, "front": front, "back": back,
    "left": lambda t: side(t, False), "right": lambda t: side(t, True),
}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for tier, accent in TIERS.items():
        pal = PAL | dict(zip("ADL", accent))
        for name, draw in FACES.items():
            rows = ["".join(r) for r in draw(tier).g]
            assert len(rows) == 16 and all(len(r) == 16 for r in rows), name
            used = set("".join(rows))
            assert used <= pal.keys(), used - pal.keys()
            head = [f"  {k} {v}" for k, v in pal.items() if k in used]
            text = "\n".join(["palette:", *head, "grid:", *("  " + r for r in rows)]) + "\n"
            (OUT / f"charging_bench_mk{tier}_{name}.pixels").write_text(text, newline="\n")


if __name__ == "__main__":
    main()
