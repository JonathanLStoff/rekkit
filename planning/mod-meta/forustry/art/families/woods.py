"""29 woods: planks, bark and end grain. Each wood has its colours and one bark and one plank habit."""
from kit import Canvas, pick, ramp

# wood: plank colour, bark colour, bark habit, plank habit
WOODS = {
    "acacia": ("#c8783c", "#7d7468", "ridged", "plain"), "balsa": ("#dccfae", "#a99a83", "smooth", "plain"),
    "baobab": ("#a99b62", "#94836d", "folded", "wavy"), "cherry": ("#c27a5c", "#8a4a43", "banded", "plain"),
    "chestnut": ("#b99a5c", "#6f5d49", "ridged", "wavy"), "citrus": ("#d6b13f", "#7b6a43", "smooth", "plain"),
    "cocobolo": ("#8e3a22", "#6d4b3a", "scaly", "striped"), "ebony": ("#443c38", "#5a4c44", "scaly", "plain"),
    "giganteum": ("#8d4a37", "#86492f", "folded", "wavy"), "greenheart": ("#5f7d55", "#6a6350", "ridged", "plain"),
    "ipe": ("#5d3a26", "#7a6a50", "ridged", "striped"), "kapok": ("#a98d6a", "#8d8b72", "thorny", "plain"),
    "larch": ("#d29a72", "#85614c", "scaly", "knotty"), "lime": ("#d8bd87", "#7f715c", "ridged", "plain"),
    "mahoe": ("#7a8fa0", "#8c7f66", "smooth", "wavy"), "mahogany": ("#91473a", "#5f4538", "scaly", "wavy"),
    "maple": ("#d2a45f", "#8f867a", "folded", "plain"), "padauk": ("#c25a2e", "#7f6a51", "scaly", "striped"),
    "palm": ("#c88a4b", "#94764f", "ringed", "striped"), "papaya": ("#dcc268", "#a79c74", "ringed", "plain"),
    "pine": ("#c9a15b", "#6b4a35", "scaly", "knotty"), "plum": ("#a8607a", "#604a4e", "banded", "plain"),
    "poplar": ("#d8d69a", "#a4a38e", "banded", "plain"), "sequoia": ("#a55a44", "#8b4a35", "folded", "plain"),
    "teak": ("#a8895a", "#7e7666", "smooth", "striped"), "walnut": ("#6e553f", "#5d5347", "ridged", "wavy"),
    "wenge": ("#5a4c3f", "#7b7059", "smooth", "striped"), "willow": ("#aeb070", "#666049", "ridged", "wavy"),
    "zebrawood": ("#b98a50", "#736350", "smooth", "zebra"),
}


def planks(name, colour, habit):
    r, c = ramp(colour), Canvas()
    dark, grain = r[1], ramp(colour, 9)[3]
    joints = [3 + pick(name, 0, 1, 3), 10 + pick(name, 1, 1, 3), 5 + pick(name, 2, 1, 3), 12 + pick(name, 3, 1, 2)]
    for b in range(4):  # four boards, 4 px high, each with a lit top edge and a dark gap below
        y = b * 4
        c.rect(0, y, 16, 3, ramp(colour, 9)[4 + (b % 2 if habit != "zebra" else 0)])
        c.rect(0, y, 16, 1, r[3])
        c.rect(0, y + 3, 16, 1, dark)
        for x in range(16):
            if habit == "plain" and x % 8 in range(pick(name, b, 2, 3), 3 + pick(name, b, 2, 3) + b % 2):
                c.px(x, y + 1 + (x // 8 + b) % 2, grain)
            elif habit == "wavy" and x % 6 < 4:
                c.px((x + b * 5) % 16, y + 1 + (x // 2 + b) % 2, grain)
            elif habit == "striped":
                c.px(x, y + 1 + b % 2, grain if x % 5 else r[2])
            elif habit == "zebra":
                c.px(x, y + 1, "#4a3020") if (x + b * 3) % 8 < 6 else None
            elif habit == "knotty" and x % 9 < 4:
                c.px((x + b * 3) % 16, y + 2, grain)
        if habit == "knotty":
            k = (joints[b] + 5) % 14
            c.px(k, y + 1, r[0]), c.px(k + 1, y + 1, dark), c.px(k, y + 2, dark), c.px(k + 1, y + 2, r[3])
        c.rect(joints[b], y, 1, 3, dark)
        c.px((joints[b] + 1) % 16, y + 1, r[3])
    return c


def bark(name, colour, habit):
    r, c = ramp(colour, 7), Canvas()
    c.rect(0, 0, 16, 16, r[3])
    s = pick(name, 9, 9, 16)
    if habit == "ridged":  # long upright ridges, broken by short cross cracks
        for i, x in enumerate(range(0, 16, 4)):
            for y in range(16):
                bend = 1 if (y + i * 5 + s) % 16 < 7 else 0
                c.px((x + bend) % 16, y, r[1]), c.px((x + bend + 1) % 16, y, r[5]), c.px((x + bend + 3) % 16, y, r[2])
            y = (i * 7 + s) % 16
            c.px((x + 2) % 16, y, r[1]), c.px((x + 3) % 16, y, r[1]), c.px((x + 2) % 16, (y + 1) % 16, r[5])
            c.px((x + 2) % 16, (y + 9) % 16, r[1])
    elif habit == "scaly":  # overlapping plates
        for row in range(4):
            for col in range(4):
                x, y = col * 4 + row % 2 * 2, row * 4
                for i in range(4):
                    c.px((x + i) % 16, y, r[4]), c.px((x + i) % 16, y + 3, r[1] if i % 3 else r[2])
                c.px(x, y + 1, r[5]), c.px(x, y + 2, r[4]), c.px((x + 3) % 16, y + 1, r[1]), c.px((x + 3) % 16, y + 2, r[1])
                c.px(x + 1, y + 2, r[2 + pick(name, col, row, 3)])
    elif habit == "folded":  # deep wide folds
        for y in range(16):
            for x in range(16):
                t = (x + (1 if (y + s) % 16 > 8 else 0)) % 8
                c.px(x, y, (r[0], r[2], r[4], r[5], r[4], r[3], r[2], r[1])[t])
        for i in range(4):
            c.rect((i * 8 + 3 + i // 2) % 16, (i * 5 + s) % 14, 1, 3, r[6])
            c.rect((i * 8 + 5) % 16, (i * 5 + 8 + s) % 14, 1, 2, r[1])
    elif habit == "banded":  # smooth, with cross-lying pores
        for x in range(16):
            c.rect(x, 0, 1, 16, r[2] if x in (0, 15) else r[4] if x in (4, 5, 11) else r[3])
        for i in range(8):
            x, y, w = pick(name, i, 0, 12), i * 2 + (s & 1), 3 + pick(name, i, 1, 3)
            c.rect(x, y % 16, w, 1, r[1]), c.px((x + w) % 16, y % 16, r[5])
    elif habit == "smooth":  # faint upright streaks and a few eyes
        for x in range(16):
            tone = (3, 3, 4, 3, 2, 3, 3, 4)[(x + s) % 8]
            c.rect(x, 0, 1, 16, r[tone])
        for i in range(5):
            x, y = (i * 7 + s) % 15, (i * 3 + pick(name, i, 4, 2)) % 14
            c.rect(x, y, 1, 3, r[1]), c.px(x + 1, y + 1, r[5])
    elif habit == "ringed":  # leaf-scar rings of a palm stem
        for y in range(0, 16, 4):
            for x in range(16):
                sag = 1 if 4 <= (x + y) % 16 <= 11 else 0
                c.px(x, (y + sag) % 16, r[1]), c.px(x, (y + sag + 1) % 16, r[5]), c.px(x, (y + sag + 2) % 16, r[4])
            c.px((y + s) % 16, y + 3, r[2]), c.px((y + s + 7) % 16, y + 3, r[2])
    elif habit == "thorny":  # smooth green-grey with cone thorns
        for x in range(0, 16, 4):
            c.rect(x, 0, 1, 16, r[2])
        for i in range(6):
            x, y = (i % 2 * 8 + i * 2 + 1) % 14, i * 5 % 15
            c.px(x, y, r[6]), c.px(x + 1, y, r[4]), c.px(x, y + 1, r[4]), c.px(x + 1, y + 1, r[0])
    return c


def heart(name, wood, bark_colour):
    """End grain: a bark rim and yearly rings round an off-centre pith."""
    r, b, c = ramp(wood, 7), ramp(bark_colour, 7), Canvas()
    ox, oy = pick(name, 1, 7, 2), pick(name, 2, 7, 2)
    for y in range(16):
        for x in range(16):
            edge = min(x, y, 15 - x, 15 - y)
            if edge == 0:
                c.px(x, y, b[2] if (x + y + ox) % 4 else b[4])
                continue
            d = max(abs(x - 7 - ox), abs(y - 7 - oy)) * 0.55 + (abs(x - 7 - ox) + abs(y - 7 - oy)) * 0.35
            c.px(x, y, r[5] if edge == 1 else r[2] if int(d + 0.3) % 2 else r[4])
    c.rect(7 + ox, 7 + oy, 1, 1, r[0])
    for i in range(3):  # a drying crack from the pith
        c.px(8 + ox + i, 8 + oy + i, r[1])
    for x, y in ((0, 0), (15, 0), (0, 15), (15, 15)):
        c.px(x, y, b[1])
    return c


def pics():
    out = {}
    for name, (wood, skin, bark_habit, plank_habit) in WOODS.items():
        out[f"block/planks_{name}"] = planks(name, wood, plank_habit)
        out[f"block/bark_{name}"] = bark(name, skin, bark_habit)
        out[f"block/heart_{name}"] = heart(name, wood, skin)
    return out
