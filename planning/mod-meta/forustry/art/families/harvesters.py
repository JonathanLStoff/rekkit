"""Nine harvester machines (one steel housing, a colour and an emblem per kind) and the farm block overlays."""
from kit import Canvas, ramp

S = ramp("#8d939c", 6)
B = ramp("#c29a45", 5)  # brass
C = ramp("#c47440", 5)  # copper
D = ramp("#2a2d34", 5)

# kind: colour, accent, 2-row band motif (a = accent, . = colour), 8x8 emblem, emblem palette
KINDS = {
    "cacti": ("#3f8f3a", "#dcebb0", ("a...", "..a."), """
...gl...
s..glg..
gg.glg.s
gg.glgs.
.ggglggg
...glggg
...glg..
..ygggy.""", {"g": "#4fae45", "l": "#9be06a", "s": "#e8f0c0", "y": "#c8b070"}),
    "herbaceous": ("#6fa832", "#e3c25a", ("aa..", "..aa"), """
...ww...
..wWwW..
..WwWw..
..wWwW..
g..Ww..g
gg.s..gg
.ggsggg.
...sg...""", {"w": "#f2d36a", "W": "#c99a30", "s": "#b8a040", "g": "#6fbf3c"}),
    "mushroom": ("#c0302c", "#f4ead8", (".aa.", "...."), """
..rrrr..
.rwwrrr.
rrwwrwwr
rrrrrwwr
dddddddd
..cccs..
..cccs..
.ccccss.""", {"r": "#e03a32", "w": "#fff4ea", "d": "#8c1c1c", "c": "#eadcbc", "s": "#b8a684"}),
    "netherwart": ("#82142c", "#e0546a", ("a.a.", ".a.a"), """
.rr..rr.
rprrrprr
rrr.rrrr
.d.rr.d.
..rprr..
...rr...
...dd...
..dddd..""", {"r": "#c22440", "p": "#ff7a80", "d": "#8a4a3a"}),
    "peat": ("#4e3420", "#a57a4a", ("....", "a.aa"), """
.....hh.
....hh..
...hh...
.mm.....
mmmm....
.mmbbbbb
bbbdbbdb
bdbbbdbb""", {"h": "#c89a58", "m": "#d8dee6", "b": "#7a5230", "d": "#3a2414"}),
    "reeds": ("#a8dc5c", "#4f8a2c", ("..a.", "..a."), """
.g...g..
.gg..g.g
.g..gg.g
.n...n.n
.g.g.g.g
.gg..gg.
.n...n.n
.g...g.g""", {"g": "#b4e862", "n": "#5c9430"}),
    "rubber": ("#55565c", "#ee8a2a", ("aa..", "aa.."), """
bbhb....
bhbb....
bbhbmm..
bhbb.m..
bbhb.o..
bhbbooo.
bbhbooo.
bbhb.o..""", {"b": "#8a5c38", "h": "#b88454", "m": "#e4e8ee", "o": "#ffb040"}),
    "sapling": ("#3c9a52", "#9a6a3a", ("a...", "aaa."), """
...ll...
..lggl..
.lggggd.
..gggd..
.g.tt.d.
...tt...
..eeee..
.eeeeee.""", {"l": "#a6e67a", "g": "#4cb04a", "d": "#2c7034", "t": "#9a6a3a", "e": "#6a4a30"}),
    "seeds": ("#e2bc34", "#fff0a0", (".a..", "...a"), """
.....yy.
....yYYy
.....yy.
.yy.....
yYYy....
.yy..yy.
....yYYy
.....yy.""", {"y": "#f4d44c", "Y": "#a8781c"}),
}


def housing():
    c = Canvas(fill=S[3])
    c.bevel(0, 0, 16, 16, S[1:])
    c.rect(1, 1, 14, 1, S[4])
    for x, y, dx, dy in ((0, 0, 1, 1), (15, 0, -1, 1), (0, 15, 1, -1), (15, 15, -1, -1)):
        for i in range(3):
            c.px(x + dx * i, y, B[3 if dy > 0 else 1]), c.px(x, y + dy * i, B[3 if dx > 0 else 1])
        c.px(x + dx, y + dy, B[4])
    for x, y in ((7, 0), (0, 7), (15, 7), (7, 15)):
        c.px(x, y, S[5]), c.px(x + 1, y, S[0])
    return c


def band(c, x, y, w, k, motif):
    k, a = ramp(k[0]), ramp(k[1])
    for j in range(2):
        for i in range(w):
            c.px(x + i, y + j, a[2] if motif[j][i % 4] == "a" else k[3 - j])


def up(k):
    c, r = housing(), ramp(k[0])
    c.rect(2, 2, 12, 12, r[2])
    c.rect(2, 2, 12, 1, r[4]), c.rect(2, 2, 1, 12, r[3]), c.rect(2, 13, 12, 1, r[1]), c.rect(13, 2, 1, 12, r[1])
    c.rect(4, 4, 8, 8, D[1])
    c.rect(4, 4, 8, 1, D[0]), c.rect(4, 4, 1, 8, D[0])
    c.rect(5, 11, 7, 1, D[3]), c.rect(11, 5, 1, 7, D[3])
    for i in range(8):
        c.px(4 + i, 4 + i, S[4]), c.px(11 - i, 4 + i, S[2])
    c.rect(7, 7, 2, 2, B[3]), c.px(8, 8, B[1])
    a = ramp(k[1])
    for x, y in ((3, 3), (12, 3), (3, 12), (12, 12)):
        c.px(x, y, a[2])
    return c


def down(k):
    c = housing()
    c.bevel(3, 3, 10, 10, S)
    for x, y in ((4, 4), (11, 4), (4, 11), (11, 11)):
        c.px(x, y, S[5]), c.px(x, y + 1 if y < 8 else y - 1, S[0])
    for x, y in ((1, 1), (12, 1), (1, 12), (12, 12)):  # feet
        c.rect(x, y, 3, 3, D[2]), c.rect(x, y, 2, 1, D[4]), c.rect(x + 1, y + 2, 2, 1, D[0])
        c.px(x + 1, y + 1, D[3])
    c.rect(5, 6, 6, 4, D[0])
    band(c, 6, 7, 4, k, k[2])
    return c


def north(k):
    c = housing()
    c.rect(3, 1, 10, 10, D[1])
    c.rect(3, 1, 10, 1, S[0]), c.rect(3, 1, 1, 10, S[0]), c.rect(4, 10, 9, 1, S[5]), c.rect(12, 2, 1, 9, S[4])
    c.rect(4, 2, 8, 8, D[0])
    c.grid(k[3], {n: v for n, v in k[4].items()}, 4, 2)
    r = ramp(k[0])
    c.rect(1, 4, 1, 3, r[3]), c.rect(14, 4, 1, 3, r[2])  # lamps
    c.px(1, 4, r[4]), c.px(14, 4, r[4])
    c.rect(2, 11, 12, 1, r[3]), c.rect(2, 12, 12, 1, r[1])
    c.grid(["kWWmmmkkWWmmmk", ".kWmmk..kWmmk.", "..kmk....kmk.."], {"k": D[1], "W": "#f4f7fa", "m": S[3]}, 1, 13)
    return c


def south(k):
    c, r = housing(), ramp(k[0])
    for y in (2, 4, 6):
        c.rect(3, y, 10, 1, S[5]), c.rect(3, y + 1, 10, 1, D[0])
    band(c, 2, 8, 12, k, k[2])
    c.rect(5, 10, 6, 5, B[2]), c.rect(5, 10, 6, 1, B[4]), c.rect(5, 14, 6, 1, B[0])
    c.rect(6, 11, 4, 3, D[0]), c.px(7, 12, B[4]), c.px(8, 12, B[4])
    c.rect(2, 11, 2, 2, r[3]), c.px(2, 11, r[4]), c.px(3, 12, r[1])
    c.rect(12, 11, 2, 2, ramp(k[1])[2]), c.px(12, 11, ramp(k[1])[4])
    return c


def east(k):
    c = housing()
    c.line(5, 2, 12, 6, D[1]), c.line(5, 10, 12, 10, D[1])  # belt
    c.grid(["...hh...", ".h.hh.h.", "..hmmm..", "hhm..mhh", "hhm..mmm", "..mmmm..", ".m.mm.m.", "...mm..."],
           {"h": B[3], "m": B[1]}, 1, 2)
    c.rect(4, 5, 2, 2, ramp(k[0])[2]), c.px(4, 5, ramp(k[0])[4])
    c.grid([".mm.", "mhdm", "mddm", ".mm."], {"m": D[2], "h": S[5], "d": S[1]}, 10, 6)
    c.rect(10, 1, 4, 4, B[1]), c.rect(11, 2, 2, 2, "#eef0e6"), c.px(12, 2, "#c02020"), c.px(10, 1, B[4])
    band(c, 2, 12, 12, k, k[2])
    c.rect(2, 11, 12, 1, S[1]), c.rect(2, 14, 12, 1, S[0])
    return c


def frame(c):
    c.rect(0, 0, 16, 1, C[3]), c.rect(0, 0, 1, 16, C[3]), c.rect(0, 15, 16, 1, C[1]), c.rect(15, 0, 1, 16, C[1])
    for x, y in ((0, 0), (12, 0), (0, 12), (12, 12)):
        ox, oy = (0 if x == 0 else 2), (0 if y == 0 else 2)
        c.rect(x, y + oy, 4, 2, C[2]), c.rect(x + ox, y, 2, 4, C[2])
        c.rect(x, y + oy, 4, 1, C[3]), c.rect(x + ox, y, 1, 4, C[3])
        c.px(x + ox + (0 if x == 0 else 1), y + oy + (0 if y == 0 else 1), C[4])
        c.px(x + ox + (1 if x == 0 else 0), y + oy + (1 if y == 0 else 0), C[0])
    return c


def hband(c, y):
    c.rect(0, y, 16, 1, C[4]), c.rect(0, y + 1, 16, 2, C[2]), c.rect(0, y + 3, 16, 1, C[0])
    for x in (2, 7, 12):
        c.px(x, y + 1, C[4]), c.px(x + 1, y + 2, C[0])


def gear(c, cx, cy):
    for dx, dy in ((0, -3), (0, 3), (-3, 0), (3, 0), (-2, -2), (2, -2), (-2, 2), (2, 2)):
        c.px(cx + dx, cy + dy, C[3] if dx + dy <= 0 else C[1])
    c.disc(cx, cy, 2.3, C[2])
    c.px(cx - 1, cy - 2, C[4]), c.px(cx - 2, cy - 1, C[4]), c.px(cx, cy - 2, C[3])
    c.px(cx, cy, D[0]), c.px(cx + 1, cy, C[0]), c.px(cx, cy + 1, C[0])


def overlays():
    o = {n: Canvas() for n in ("plain", "top", "band", "gears", "hatch", "valve", "control", "reverse")}
    frame(o["plain"])
    t = frame(o["top"])
    t.bevel(3, 3, 10, 10, C)
    t.rect(4, 4, 8, 8, D[0])
    for x in (5, 7, 9, 11):
        t.rect(x - 1 if x > 5 else 5, 4, 1, 8, S[3])
    t.rect(4, 7, 8, 1, S[2])
    hband(o["band"], 6)
    g = o["gears"]
    g.disc(7.5, 7.5, 7, C[0]), g.disc(7.5, 7.5, 6.2, D[1])
    gear(g, 5, 6), gear(g, 10, 10)
    h = o["hatch"]
    h.bevel(2, 2, 12, 12, C)
    h.rect(4, 4, 8, 8, D[1]), h.rect(4, 4, 8, 1, D[0]), h.rect(4, 4, 1, 8, D[0]), h.rect(5, 11, 7, 1, D[3])
    h.rect(5, 6, 6, 1, S[4]), h.rect(5, 7, 6, 1, S[1]), h.px(5, 5, S[3]), h.px(10, 5, S[3])
    for x, y in ((3, 3), (12, 3), (3, 12), (12, 12)):
        h.px(x, y, C[4])
    v = o["valve"]
    v.disc(7.5, 7.5, 6, C[1]), v.disc(7.3, 7.3, 5.3, C[3]), v.disc(7.5, 7.5, 4.2, C[2]), v.disc(7.5, 7.5, 3.2, C[0])
    w = ramp("#2f7fd8")
    v.disc(7.5, 7.5, 2.4, w[2]), v.rect(6, 6, 2, 1, w[4]), v.px(6, 7, w[3]), v.rect(7, 9, 3, 1, w[1])
    for x, y in ((7, 2), (2, 7), (13, 8), (8, 13)):
        v.px(x, y, C[4]), v.px(x + (x == 7 or x == 8), y + (x == 2 or x == 13), C[0])
    p = o["control"]
    p.bevel(2, 2, 12, 12, C)
    p.rect(3, 3, 10, 10, D[2])
    p.rect(4, 4, 8, 4, "#123828"), p.grid([".....g..", "g...g.g.", ".g.g...g", "..g....."], {"g": "#6cf0a0"}, 4, 4)
    p.rect(4, 9, 3, 3, "#8c1810"), p.rect(4, 9, 2, 2, "#ff3a24"), p.px(4, 9, "#ffb0a0")
    for x, col in ((8, "#e8c030"), (11, "#c8ccd4")):
        p.rect(x, 10, 2, 1, col), p.rect(x, 11, 2, 1, D[0])
    r = o["reverse"]
    hband(r, 1), hband(r, 11)
    r.grid(["...hh.....", "..hhh.....", ".hhhhhhhhh", "..mmmmmmmm", "...mm.....", "....m....."], {"h": C[3], "m": C[1]}, 3, 5)
    return o


def pics():
    out = {}
    for name, k in KINDS.items():
        side = east(k)
        for face, c in (("down", down(k)), ("up", up(k)), ("north", north(k)), ("south", south(k)),
                        ("east", side), ("west", side.mirror())):
            out[f"block/harvester_{name}_{face}"] = c
    for name, c in overlays().items():
        out[f"block/farm_{name}_overlay"] = c
    return out


def previews():
    return {f"on_{n}": [("block/harvester_seeds_down", "#c07060"), (f"block/farm_{n}_overlay", "#ffffff")] for n in overlays()}
