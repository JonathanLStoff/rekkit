"""Altars, pedestals, crafting stations, sockets, portal, spectral blocks and life essence."""
import math

from lib import mix, shade, tex

D, M, L = "#2c2a30", "#423e48", "#5c5664"
R0, R1, R2, BR = "#5a1016", "#8c1a20", "#c42a2e", "#e8403c"
G0, G1, G2 = "#8a6420", "#d0a040", "#f4dc80"
PA, PD = "#d8c49a", "#a89064"
I0, I1, I2 = "#3c3e46", "#6a6e78", "#a8acb4"
W0, W1, W2 = "#3a2416", "#5e3c22", "#845a32"


def block(name, size=16):
    return tex("block/" + name, size)


# --- blood altar (32x32) ---
def bricks(c, y0, y1, h=6):
    c.rect(0, y0, 32, y1, D)
    for row, y in enumerate(range(y0, y1, h)):
        for x in range(-(row % 2) * 5, 32, 10):
            c.plate(max(x, 0), y, min(x + 9, 32), min(y + h - 1, y1), M)


@block("blood_altar_top", 32)
def altar_top(c):
    c.plate(0, 0, 32, 32, M, 2)
    c.plate(3, 3, 29, 29, G1)
    c.plate(5, 5, 27, 27, D, 2, sunk=True)
    c.rect(7, 7, 25, 25, R1)
    c.frame(7, 7, 25, 25, R0)
    c.disc(15.5, 15.5, 6.5, R2, 5.2)
    c.disc(15.5, 15.5, 2.5, R2)
    c.line(11, 11, 14, 10, BR)
    c.line(10, 12, 10, 14, BR)
    c.px(14, 14, "#ff8a78")
    for x in (1, 29):
        for y in (1, 29):
            c.plate(x - 1, y - 1, x + 3, y + 3, G1)


@block("blood_altar_side", 32)
def altar_side(c):
    bricks(c, 8, 26)
    c.plate(0, 0, 32, 4, L)
    c.plate(0, 4, 32, 8, G1)
    c.plate(0, 26, 32, 32, L, 2)
    c.plate(8, 10, 24, 24, D, 1, sunk=True)
    c.stamp(["...##...", "..#..#..", ".#....#.", "#..##..#", "#.####.#", "#..##..#", ".#....#.", "..####.."], 12, 13, {"#": R2})
    c.px(15, 16, BR)
    # blood spilling over the lip
    for x, n in ((5, 9), (13, 3), (26, 12)):
        c.rect(x, 3, x + 2, 3 + n, R1)
        c.rect(x, 3, x + 1, 3 + n, R2)
        c.rect(x, 2 + n, x + 2, 4 + n, R2)


@block("blood_altar_bottom", 32)
def altar_bottom(c):
    c.plate(0, 0, 32, 32, M, 2)
    c.plate(5, 5, 27, 27, D, 2, sunk=True)
    c.plate(9, 9, 23, 23, M)
    for x in (2, 27):
        for y in (2, 27):
            c.plate(x, y, x + 3, y + 3, L)


# --- pedestal (slim column) and plinth (broad slab) ---
@block("arcane_pedestal_top")
def ped_top(c):
    c.plate(1, 1, 15, 15, L)
    c.plate(3, 3, 13, 13, G1)
    c.plate(4, 4, 12, 12, D, 1, sunk=True)
    c.stamp(["..vv..", ".v..v.", "v.ww.v", "v.ww.v", ".v..v.", "..vv.."], 5, 5, {"v": "#6a3aa8", "w": "#b088e8"})


@block("arcane_pedestal_side")
def ped_side(c):
    c.rect(0, 0, 16, 16, "#18161c")
    c.plate(1, 0, 15, 3, L)
    c.rect(3, 3, 13, 4, G1)
    c.tube(5, 4, 11, 12, L)
    c.stamp(["v.", "vv", ".w", "vv", "v."], 7, 5, {"v": "#6a3aa8", "w": "#b088e8"})
    c.rect(4, 12, 12, 13, G1)
    c.plate(2, 13, 14, 16, M)


@block("arcane_pedestal_bottom")
def ped_bottom(c):
    c.plate(0, 0, 16, 16, D)
    c.plate(2, 2, 14, 14, M)
    c.disc(7.5, 7.5, 3.5, D, 2.2)


@block("arcane_plinth_top")
def plinth_top(c):
    c.plate(0, 0, 16, 16, L)
    c.frame(2, 2, 14, 14, G1)
    c.plate(3, 3, 13, 13, M, 1, sunk=True)
    c.disc(7.5, 7.5, 4.6, "#6a3aa8", 3.4)
    c.stamp([".w.", "w.w", ".w."], 6, 6, {"w": "#b088e8"})
    for x in (1, 14):
        for y in (1, 14):
            c.px(x, y, G2)


@block("arcane_plinth_side")
def plinth_side(c):
    c.plate(0, 0, 16, 5, L)
    c.rect(0, 5, 16, 6, G1)
    c.plate(1, 6, 15, 12, M)
    for x in (3, 7, 11):
        c.plate(x, 7, x + 3, 11, D, 1, sunk=True)
        c.rect(x + 1, 8, x + 2, 10, "#9060d0")
    c.plate(0, 12, 16, 16, L)


@block("arcane_plinth_bottom")
def plinth_bottom(c):
    c.plate(0, 0, 16, 16, M)
    for x in (1, 9):
        for y in (1, 9):
            c.plate(x, y, x + 6, y + 6, D)


# --- teleposer ---
T0, T1, T2, T3 = "#181028", "#30204a", "#6a3aa8", "#80e8d8"


@block("teleposer_top")
def tp_top(c):
    c.plate(0, 0, 16, 16, T1)
    c.disc(7.5, 7.5, 6, G1, 5)
    c.disc(7.5, 7.5, 5, T0)
    c.disc(7.5, 7.5, 3.5, T2, 2.5)
    c.plate(6, 6, 10, 10, T3)
    for x in (1, 13):
        for y in (1, 13):
            c.plate(x, y, x + 2, y + 2, T3)


@block("teleposer_side")
def tp_side(c):
    c.plate(0, 0, 16, 16, T1)
    c.plate(0, 0, 16, 3, G1)
    c.plate(0, 13, 16, 16, G1)
    c.plate(3, 4, 13, 12, T0, 1, sunk=True)
    c.stamp(["..tttt..", ".tvvvvt.", "tvv##vvt", ".tvvvvt.", "..tttt.."], 4, 6, {"t": T3, "v": T2, "#": T0})
    for y in (5, 8, 11):
        c.px(1, y, T3)
        c.px(14, y, T3)


@block("teleposer_bottom")
def tp_bottom(c):
    c.plate(0, 0, 16, 16, T1)
    c.plate(2, 2, 14, 14, D, 1, sunk=True)
    c.line(4, 4, 11, 11, T2)
    c.line(11, 4, 4, 11, T2)
    c.plate(6, 6, 10, 10, G0)


# --- spell table ---
@block("spell_table_top")
def st_top(c):
    c.plate(0, 0, 16, 16, W1)
    c.rect(2, 1, 14, 15, R1)
    c.frame(2, 1, 14, 15, G0)
    c.rect(2, 4, 14, 13, R0)  # book cover
    c.plate(3, 4, 8, 12, PA)
    c.plate(8, 4, 13, 12, PA)
    c.rect(7, 4, 9, 12, PD)
    for y in (6, 8, 10):
        c.rect(4, y, 7, y + 1, "#5a3a50")
    c.stamp([".r.", "r.r", ".r."], 9, 6, {"r": R2})
    for x, y in ((4, 2), (7, 2), (11, 2), (5, 13), (9, 13), (12, 13)):
        c.px(x, y, G2)


@block("spell_table_side")
def st_side(c):
    c.rect(0, 0, 16, 16, "#1c120c")
    c.plate(0, 0, 16, 4, W2)
    for x in (0, 13):
        c.plate(x, 4, x + 3, 16, W1)
    c.rect(4, 4, 12, 11, R1)
    c.rect(4, 4, 5, 11, R2)
    c.stamp(["r......r", ".r....r.", "..r..r..", "...rr..."], 4, 11, {"r": R1})
    c.stamp([".gg.", "g..g", ".gg."], 6, 6, {"g": G1})
    c.rect(3, 13, 13, 14, W0)


@block("spell_table_bottom")
def st_bottom(c):
    c.rect(0, 0, 16, 16, W0)
    for x in (0, 4, 8, 12):
        c.plate(x, 0, x + 4, 16, W1)
    for x in (1, 11):
        for y in (1, 11):
            c.plate(x, y, x + 4, y + 4, W2)


# --- forge, chemistry set ---
@block("soul_armour_forge_all")
def forge(c):
    c.plate(0, 0, 16, 16, I1)
    c.plate(2, 2, 14, 14, D, 1, sunk=True)
    # breastplate over a forge glow
    c.rect(3, 12, 13, 13, "#f08020")
    c.stamp(["aa....aa", "abaaaaba", "abbrrbbc", ".abrrbc.", ".abbbbc.", ".abbbbc.", "..aaaa.."], 4, 4,
            {"a": I2, "b": I1, "c": I0, "r": BR})
    for x in (1, 14):
        for y in (1, 14):
            c.px(x, y, G2)


def flask(c, x, y, liquid):
    c.stamp([".kk.", ".gg.", ".gg.", "gllg", "lwll", "llll", ".ll."], x, y,
            {"k": W2, "g": "#c8e8f0", "l": liquid, "w": "#ffffff"})


@block("alchemic_chemistry_set_top")
def chem_top(c):
    c.plate(0, 0, 16, 16, W1)
    for x, y, col in ((4, 4, R2), (11, 4, "#3070d8"), (5, 11, "#58903a")):
        c.disc(x, y, 2.6, "#c8e8f0")
        c.disc(x, y, 1.6, col)
        c.px(x - 1, y - 1, "#ffffff")
    c.plate(9, 9, 14, 14, I1)
    c.disc(11, 11, 1.2, "#f08020")


@block("alchemic_chemistry_set_side", 32)
def chem_side(c):
    c.rect(0, 0, 32, 32, D)
    for x in (0, 8, 16, 24):
        c.rect(x, 0, x + 1, 18, M)
    # flasks and a still on the bench
    for x, col in ((2, R2), (10, "#3070d8")):
        c.stamp([".kk.", ".gg.", ".gg.", "gllg", "lwll", "llll", ".ll."], x, 4,
                {"k": W2, "g": "#c8e8f0", "l": col, "w": "#ffffff"}, 2 if x == 2 else 1)
    flask(c, 16, 11, "#58903a")
    c.disc(25.5, 9, 4.5, "#c8e8f0")
    c.disc(25.5, 10, 3.2, "#6a3aa8")
    c.rect(24, 2, 27, 5, "#c8e8f0")
    c.line(21, 2, 25, 2, I2)
    c.line(21, 2, 18, 10, I2)
    c.plate(22, 14, 29, 18, I1)
    c.plate(0, 18, 32, 22, W2)
    c.plate(1, 22, 5, 32, W1)
    c.plate(27, 22, 31, 32, W1)
    c.plate(6, 23, 16, 29, W1)
    c.plate(17, 23, 26, 29, W1)
    c.rect(10, 25, 12, 27, G1)
    c.rect(20, 25, 22, 27, G1)


@block("alchemic_chemistry_set_bottom", 32)
def chem_bottom(c):
    c.rect(0, 0, 32, 32, W0)
    for y in (0, 8, 16, 24):
        c.plate(0, y, 32, y + 8, W1)
    for x in (2, 24):
        for y in (2, 24):
            c.plate(x, y, x + 6, y + 6, W2, 2)


# --- incense crucible (32x32; model shows side x10..22 y12..32, top/bottom x10..22 y10..22) ---
B0, B1, B2 = "#6a3c18", "#a8682c", "#e0a458"


@block("incense_crucible_top", 32)
def inc_top(c):
    c.plate(10, 10, 22, 22, B1)
    c.plate(12, 12, 20, 20, "#2a1810", 1, sunk=True)
    for x, y in ((13, 13), (16, 15), (14, 17), (17, 17)):
        c.rect(x, y, x + 2, y + 2, "#f08020")
        c.px(x, y, "#ffe080")


@block("incense_crucible_side", 32)
def inc_side(c):
    c.plate(10, 12, 22, 15, B2)  # rim
    c.rect(10, 15, 22, 27, B0)  # fills the cube's corners behind the drum
    c.tube(11, 15, 21, 27, B1, horizontal=False)
    c.rect(11, 18, 21, 19, B0)
    c.stamp(["..oo..", ".oyyo.", "..oo.."], 13, 20, {"o": "#f08020", "y": "#ffe080"})
    c.plate(10, 26, 22, 28, B2)
    for x in (10, 19):
        c.plate(x, 28, x + 3, 32, B1)


@block("incense_crucible_bottom", 32)
def inc_bottom(c):
    c.plate(10, 10, 22, 22, B0)
    c.disc(15.5, 15.5, 3.5, B1, 2)
    for x in (10, 19):
        for y in (10, 19):
            c.plate(x, y, x + 3, y + 3, B2)


# --- sockets, light, portal, spectral ---
def cage(c):
    c.frame(0, 0, 16, 16, I0)
    c.frame(1, 1, 15, 15, I1)
    c.rect(1, 1, 14, 2, I2)
    c.rect(1, 1, 2, 14, I2)
    for x in (0, 12):
        for y in (0, 12):
            c.plate(x, y, x + 4, y + 4, I1)
    for a, b in ((3, 5), (12, 10)):
        c.line(a, 3, b, 5, I1)
        c.line(a, 12, b, 10, I1)


@block("empty_socket_all")
def empty_socket(c):
    cage(c)


@block("filled_socket_all")
def filled_socket(c):
    c.rect(0, 0, 16, 16, "#1c1014")
    cage(c)
    c.stamp(["...a..", "..abb.", "..abc.", ".abbc.", ".awbcc", "aabbcc", ".abbc.", ".abcc.", "..bc..", "..c..."], 5, 3,
            {"a": BR, "b": R2, "c": R0, "w": "#ffc0b0"})


@block("blood_light_all")
def blood_light(c):
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            col = "#fff0e0" if d < 2 else "#ff9078" if d < 3.5 else BR if d < 5.5 else R2 if d < 7.5 else R1
            c.px(x, y, col)


@block("demon_portal_all")
def portal(c):
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, y - 7.5
            d = math.hypot(dx, dy)
            s = math.sin(2 * math.atan2(dy, dx) + d * 0.9)
            col = "#f08020" if s > 0.75 else R2 if s > 0.25 else R0 if s > -0.4 else "#20060c"
            if d < 2:
                col = "#0c0206"
            c.px(x, y, col)


def panes(c, x0, y0, x1, y1, col, a):
    for y in range(y0, y1):
        for x in range(x0, x1):
            c.px(x, y, col, a)


@block("spectral_block_all")
def spectral_block(c):
    panes(c, 0, 0, 16, 16, "#90d8e0", 120)
    for x, y in ((1, 1), (8, 1), (1, 8), (8, 8)):
        panes(c, x, y, x + 7, y + 7, "#c8f4f8", 135)
        panes(c, x, y, x + 6, y + 1, "#f0ffff", 170)
        panes(c, x, y + 1, x + 1, y + 6, "#f0ffff", 170)


@block("spectral_container_all")
def spectral_container(c):
    c.frame(0, 0, 16, 16, "#80c8c0")
    c.frame(1, 1, 15, 15, "#e0fcff")
    for x in (0, 12):
        for y in (0, 12):
            c.plate(x, y, x + 4, y + 4, "#a0d8f0")
    c.stamp(["..a..", ".aba.", "ab.ba", ".aba.", "..a.."], 5, 5, {"a": "#80c8c0", "b": "#e0fcff"})


@tex("block/life_essence_all", 16, 320)
def life_essence(c):
    for f in range(20):
        p = 2 * math.pi * f / 20
        for y in range(16):
            for x in range(16):
                u, v = 2 * math.pi * x / 16, 2 * math.pi * y / 16
                # drifting swells crossing each other: slow pools with thin bright crests
                h = math.sin(u + p) * math.sin(v - p) + 0.55 * math.sin(u - 2 * v + p) + 0.3 * math.sin(2 * u + v - 2 * p)
                col = mix(R0, R1, 0.45) if h < -0.8 else mix(R0, R1, 0.75) if h < -0.2 else R1 if h < 0.65 else mix(R1, R2, 0.4) if h < 1.05 else mix(R1, R2, 0.85)
                c.px(x, f * 16 + y, col)


@tex("block/reagent")
def reagent(c):
    # near white: the hooks tint it with the reagent's colour; tiles on every side
    for y in range(16):
        for x in range(16):
            u, v = 2 * math.pi * x / 16, 2 * math.pi * y / 16
            h = math.sin(v + 0.9 * math.sin(u)) + 0.4 * math.sin(u + 2 * v)
            c.px(x, y, "#dcdfe4" if h < -0.8 else "#e6e8ec" if h < 0 else "#f0f1f4" if h < 0.8 else "#fafafc", 200)
