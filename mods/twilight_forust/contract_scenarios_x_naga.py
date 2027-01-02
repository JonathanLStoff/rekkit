NAGA = "twilight_forust:nagastone"
BODY = "twilight_forust:nagastone_body"
PLANKS = "twilight_forust:towerwood_planks"
ANY_FACING = "\\[shape=[0-3]\\]"


def placed_alone():
    return [
        {
            "name": "nagastone: a single block placed alone takes a head facing from the player yaw",
            "level": 1,
            "covers": ["placed alone", "head placement and facing"],
            "steps": [
                {"setblock": [0, 1, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, ANY_FACING]},
            ],
        }
    ]


def beside_head():
    return [
        {
            "name": "nagastone: a block placed beside a head joins it",
            "level": 1,
            "covers": ["head join first"],
            "steps": [
                {"setblock": [0, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [1, 1, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [1, 1, 0, "\\[shape=3\\]"]},
                {"expect_block": [0, 1, 0, "\\[shape=2\\]"]},
            ],
        }
    ]


def stacked_heads():
    return [
        {
            "name": "nagastone: a head stacked on a head does not join (only a vertical link is no head link)",
            "level": 1,
            "steps": [
                {"setblock": [0, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [0, 2, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [0, 2, 0, ANY_FACING]},
                {"expect_block": [0, 1, 0, ANY_FACING]},
            ],
        }
    ]


def corner_heads():
    return [
        {
            "name": "nagastone: a head with blocks on two sides of different axes does not join",
            "level": 1,
            "steps": [
                {"setblock": [-1, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [0, 1, 1, NAGA]},
                {"wait": 2},
                {"setblock": [0, 1, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, ANY_FACING]},
            ],
        }
    ]


def break_joined_pair():
    return [
        {
            "name": "nagastone: breaking one of a joined pair leaves the other block's shape unchanged",
            "level": 1,
            "steps": [
                {"setblock": [0, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [1, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [1, 1, 0, "minecraft:air"]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=2\\]"]},
            ],
        }
    ]


def body_join_below():
    return [
        {
            "name": "nagastone: a lower body gains its east neighbour's link and its below link (shape 7)",
            "level": 3,
            "covers": ["body join from below"],
            "steps": [
                {"setblock": [0, 1, 0, NAGA + "[shape=4]"]},
                {"wait": 2},
                {"setblock": [1, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [0, 0, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=7\\]"]},
                {"setblock": [0, 0, 0, "minecraft:air"]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=7\\]"]},
            ],
        }
    ]


def body_join_above():
    return [
        {
            "name": "nagastone: an upper body gains its east neighbour's link and its above link (shape 11)",
            "level": 3,
            "covers": ["body join from above"],
            "steps": [
                {"setblock": [0, 1, 0, NAGA + "[shape=8]"]},
                {"wait": 2},
                {"setblock": [0, 2, 0, NAGA]},
                {"wait": 2},
                {"setblock": [1, 1, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=11\\]"]},
                {"setblock": [0, 2, 0, "minecraft:air"]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=11\\]"]},
            ],
        }
    ]


def connected_both_sides():
    return [
        {
            "name": "nagastone: a middle body with a head on each side stays connected (shape 12), and keeps it when one side breaks",
            "level": 1,
            "covers": ["connected both sides"],
            "steps": [
                {"setblock": [0, 1, 0, NAGA + "[shape=12]"]},
                {"wait": 2},
                {"setblock": [-1, 1, 0, NAGA]},
                {"wait": 2},
                {"setblock": [1, 1, 0, NAGA]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=12\\]"]},
                {"setblock": [1, 1, 0, "minecraft:air"]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=12\\]"]},
            ],
        }
    ]


def body_from_item():
    return [
        {
            "name": "nagastone body: the item placed on a block's top face makes a body piece and uses one item",
            "level": 3,
            "steps": [
                {"setblock": [0, 0, 0, "minecraft:stone"]},
                {"give": BODY, "count": 2},
                {"command": "gamemode survival"},
                {"use": BODY, "on": [0, 0, 0], "face": "up"},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[shape=14\\]"]},
                {"expect_item": [BODY, "==1"]},
            ],
        }
    ]


def body_break_drops():
    return [
        {
            "name": "nagastone body: breaking a placed body drops one nagastone body",
            "level": 3,
            "steps": [
                {"command": "gamemode survival @s"},
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "minecraft:stone"]},
                {"give": BODY, "count": 1},
                {"use": BODY, "on": [0, 0, 0], "face": "up"},
                {"wait": 2},
                {"give": "minecraft:iron_pickaxe", "count": 1},
                {"hold": "minecraft:iron_pickaxe"},
                {"break": [0, 1, 0]},
                {"tp": [0, 1, 0]},
                {"wait": 20},
                {"expect_item": [BODY, "==1"]},
            ],
        }
    ]


def towerwood_photo(block, tag):
    return [
        {"tp": [0, 2.5, -3]},
        {"look": [0, 22]},
        {"setblock": [0, 1, 0, PLANKS]},
        {"wait": 10},
        {"photo": f"{tag}_plain"},
        {"setblock": [0, 1, 0, f"twilight_forust:{block}"]},
        {"wait": 10},
        {"photo": f"{tag}_own"},
        {"expect_photo": {"name": f"{tag}_own", "diff_from": f"{tag}_plain", "min_changed": 300}},
    ]


def towerwood_scenario(block, name):
    return {"name": f"{name}: drawn in its own colours, picture differs from plain towerwood",
            "level": 1, "covers": ["drawn in its own colours (no tint)"],
            "steps": towerwood_photo(block, block), "area": [8, 8]}


SCENARIOS = {
    "nagastone": placed_alone() + beside_head() + stacked_heads() + corner_heads() + break_joined_pair()
    + body_join_below() + body_join_above() + connected_both_sides(),
    "nagastone_body": body_from_item() + body_break_drops(),
    "cracked_towerwood": [towerwood_scenario("cracked_towerwood", "cracked towerwood")],
    "mossy_towerwood": [towerwood_scenario("mossy_towerwood", "mossy towerwood")],
}
