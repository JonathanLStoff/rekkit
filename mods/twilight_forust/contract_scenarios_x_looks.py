M = "twilight_forust:"
VANILLA = "minecraft:oak_log"
SIDE = [0, 22]
TOP = [0, 90]
SIDE_POS = [0, 2.5, -3]
TOP_POS = [0, 4, 0]
MIN = 300


def log_photo(block, tag, view, pos):
    return [
        {"tp": pos},
        {"look": view},
        {"setblock": [0, 1, 0, VANILLA]},
        {"wait": 10},
        {"photo": f"{tag}_a"},
        {"setblock": [0, 1, 0, block]},
        {"wait": 10},
        {"photo": f"{tag}_b"},
        {"expect_photo": {"name": f"{tag}_b", "diff_from": f"{tag}_a", "min_changed": MIN}},
    ]


def log_scenario(block, name, covers, views):
    steps = []
    for tag, view, pos in views:
        steps += log_photo(M + block, f"{block}_{tag}", view, pos)
    return {"name": f"{name}: picture differs from the vanilla log", "level": 1, "covers": covers,
            "steps": steps, "area": [8, 8]}


SIDE_AND_TOP = [("side", SIDE, SIDE_POS), ("top", TOP, TOP_POS)]

TROPHY = "twilight_forust:hydra_trophy"
FACING_CASES = [
    ([0, 2, -2], 0, "north"),
    ([2, 2, 0], 90, "east"),
    ([0, 2, 2], 180, "south"),
    ([-2, 2, 0], -90, "west"),
]


def trophy_facing():
    steps = [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"give": TROPHY, "count": 4}]
    for pos, yaw, facing in FACING_CASES:
        steps += [
            {"tp": pos},
            {"look": [yaw, 0]},
            {"use": TROPHY, "on": [0, 0, 0], "face": "up"},
            {"wait": 2},
            {"expect_block": [0, 1, 0, "twilight_forust:hydra_trophy\\[face=floor,facing=" + facing + "\\]"]},
            {"setblock": [0, 1, 0, "minecraft:air"]},
        ]
    return {
        "name": "hydra trophy: placed looking south, west, north and east gives four facings",
        "level": 2,
        "covers": ["four facings"],
        "steps": steps,
    }


SCENARIOS = {
    "hydra_trophy": [trophy_facing()],
    "canopy_log": [log_scenario("canopy_log", "canopy log", ["side sprite 2"], SIDE_AND_TOP)],
    "darkwood_log": [log_scenario("darkwood_log", "darkwood log", ["side sprite 12"], SIDE_AND_TOP)],
    "mangrove_log": [log_scenario("mangrove_log", "mangrove log", ["side sprite 3"], SIDE_AND_TOP)],
    "twilight_oak_log": [log_scenario("twilight_oak_log", "twilight oak log",
                                      ["top sprite 0, side sprite 1"], SIDE_AND_TOP)],
}
