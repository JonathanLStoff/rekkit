from contract_scenarios_x_items2 import base

RAINBOW_LEAVES = "twilight_forust:rainbow_oak_leaves"
RAINBOW_SAPLING = "twilight_forust:rainbow_oak_sapling"
LIVEROOT = "twilight_forust:liveroot"
SPEC = "planning/mods/twilight_forust.md"


def leaf_sapling(block, sapling, rolls, low, high, level, covers):
    return {
        "name": f"{block} drops its sapling at the original's rate",
        "level": level,
        "covers": covers,
        "text": f"{SPEC} section 3: a sapling roll on each leaf break, 1 in 40 (the rainbow sapling is meta 9 of the sapling).",
        "steps": base()
        + [{"command": f"loot give @s loot twilight_forust:blocks/{block}"} for _ in range(rolls)]
        + [
            {"expect_item": [sapling, f">={low}"]},
            {"expect_item": [sapling, f"<={high}"]},
        ],
    }


def liveroot_roll(block, item, level, covers):
    return {
        "name": f"{block} drops one liveroot",
        "level": level,
        "covers": covers,
        "text": f"{SPEC} section 3: the block's loot table gives one liveroot per break.",
        "steps": base()
        + [
            {"command": f"loot give @s loot twilight_forust:blocks/{block}"},
            {"wait": 5},
            {"expect_item": [item, ">=1"]},
            {"expect_item": [item, "<=1"]},
        ],
    }


SCENARIOS = {
    "rainbow_oak_leaves": [
        leaf_sapling(
            "rainbow_oak_leaves",
            RAINBOW_SAPLING,
            400,
            2,
            25,
            3,
            ["sapling drop 1 in 40 as sapling meta 9"],
        )
    ],
    "liveroot_block": [
        liveroot_roll("liveroot_block", LIVEROOT, 2, ["drops one liveroot"]),
    ],
}
