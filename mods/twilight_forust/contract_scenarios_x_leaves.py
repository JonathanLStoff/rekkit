import os

from PIL import Image

from contract_scenarios_x_particles import clean_end, clean_stage

M = "twilight_forust:"
REGION = [0.44, 0.55, 0.56, 0.77]
ROW_REGION = [0.15, 0.55, 0.56, 0.77]
SHADE = (0.55, 1.0)
BLACK = (8, 10, 15)
TEX = os.path.join(os.path.dirname(os.path.abspath(__file__)), "content", "assets", "twilight_forust", "textures", "block")
PLAINS_GRASS = (0x91, 0xBD, 0x59)
BACKDROP = ([[x, y, 2, "minecraft:black_concrete"] for x in range(-1, 4) for y in range(-1, 3)]
            + [[x, y, 1, "minecraft:black_concrete"] for x in (-1, 1, 3) for y in range(-1, 3)])
_PIXELS = {}


def pixels(block):
    if block not in _PIXELS:
        data = Image.open(os.path.join(TEX, block + ".png")).convert("RGBA").tobytes()
        _PIXELS[block] = [data[i:i + 4] for i in range(0, len(data), 4)]
    return _PIXELS[block]


def chan_mean(px, c, tint, shade):
    total = sum((p[c] * tint / 255) if p[3] >= 128 else BLACK[c] for p in px)
    return total / len(px) * shade


def chan_band(px, c, lo, hi):
    vals = [chan_mean(px, c, t, s) for t in (lo, hi) for s in SHADE]
    low, high = min(vals), max(vals)
    centre = (low + high) / 2
    return [max(0, min(low, centre - 6)), min(255, max(high, centre + 6))]


def mix(fixed):
    base = [c & 0xFE for c in PLAINS_GRASS]
    return [((b + ((fixed >> s) & 0xFF)) // 2) for b, s in zip(base, (16, 8, 0))]


def rgb(value):
    return [(value >> s) & 0xFF for s in (16, 8, 0)]


def span(a, b):
    return [(min(x, y), max(x, y)) for x, y in zip(a, b)]


def band_for(block, lo, hi):
    px = pixels(block)
    bands = [chan_band(px, c, lo[c], hi[c]) for c in range(3)]
    untinted = [[chan_mean(px, c, 255, s) for s in SHADE] for c in range(3)]
    if all(untinted[c][0] <= bands[c][1] and untinted[c][1] >= bands[c][0] for c in range(3)):
        raise ValueError(f"{block}: untinted mean {untinted} lies inside all three bands {bands}")
    return [[int(b[0]), int(-(-b[1] // 1))] for b in bands]


def tint_scenario(block, name, level, covers, ranges):
    return {
        "name": f"{name}: leaf tint in daylight",
        "level": level,
        "covers": covers,
        "steps": clean_stage([{"build": BACKDROP}, {"setblock": [0, 0, 1, M + block]}, {"wait": 40}]) + [
            {"photo": f"leaf_{block}"},
            {"expect_photo": {"name": f"leaf_{block}", "region": REGION, "min_colors": 3,
                              "mean": {"r": ranges[0], "g": ranges[1], "b": ranges[2]}}},
        ] + clean_end(),
    }


def fixed_scenario(block, name, level, covers, colour):
    ranges = band_for(block, colour, colour)
    return tint_scenario(block, name, level, covers, ranges)


def wave_scenario(block, name, level, covers, a, b):
    pairs = span(a, b)
    ranges = band_for(block, [p[0] for p in pairs], [p[1] for p in pairs])
    return tint_scenario(block, name, level, covers, ranges)


def rainbow_scenario():
    return {
        "name": "rainbow oak leaves: tint changes with block position",
        "level": 3,
        "covers": ["tint from block position (three waves)"],
        "steps": clean_stage([{"build": BACKDROP}] + [{"setblock": [x, 0, 1, M + "rainbow_oak_leaves"]} for x in range(3)] + [{"wait": 40}]) + [
            {"photo": "rainbow"},
            {"expect_photo": {"name": "rainbow", "region": ROW_REGION, "min_colors": 6}},
        ] + clean_end(),
    }


def same_colour_scenario(block, name, level, covers, colour):
    ranges = band_for(block, colour, colour)
    mean = {"r": ranges[0], "g": ranges[1], "b": ranges[2]}
    steps = clean_stage([{"build": BACKDROP}])
    for tag, x in (("first", 0), ("second", 2)):
        steps += [
            {"tp": [x, 0, -2]},
            {"setblock": [x, 0, 1, M + block]},
            {"wait": 40},
            {"photo": tag},
            {"expect_photo": {"name": tag, "region": REGION, "min_colors": 3, "mean": mean}},
            {"setblock": [x, 0, 1, "minecraft:air"]},
        ]
    steps += clean_end()
    return {"name": f"{name}: same colour at two block positions", "level": level,
            "covers": covers, "steps": steps}


SCENARIOS = {
    "twilight_oak_leaves": [
        fixed_scenario("twilight_oak_leaves", "twilight oak leaves", 2, ["grass-average tint"], PLAINS_GRASS),
    ],
    "canopy_leaves": [
        fixed_scenario("canopy_leaves", "canopy leaves", 2, ["mixed fixed tint"], mix(4627046)),
    ],
    "mangrove_leaves": [
        fixed_scenario("mangrove_leaves", "mangrove leaves", 2, ["mixed fixed tint"], mix(12641940)),
    ],
    "rainbow_oak_leaves": [rainbow_scenario()],
    "timewood_leaves": [
        wave_scenario("timewood_leaves", "timewood leaves", 1, ["green-orange wave tint"],
                      [106, 156, 23], [251, 108, 27]),
    ],
    "transwood_leaves": [
        wave_scenario("transwood_leaves", "transwood leaves", 1, ["blue wave tint"],
                      [108, 204, 234], [96, 107, 121]),
    ],
    "minewood_leaves": [
        wave_scenario("minewood_leaves", "minewood leaves", 1, ["yellow-orange wave tint"],
                      [252, 241, 68], [237, 172, 9]),
    ],
    "sortingwood_leaves": [
        fixed_scenario("sortingwood_leaves", "sortingwood leaves", 1, ["fixed map colour 3558403"], rgb(3558403)),
        same_colour_scenario("sortingwood_leaves", "sortingwood leaves", 1, ["no tint wave (decision)"], rgb(3558403)),
    ],
}
