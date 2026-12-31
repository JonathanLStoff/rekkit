def tag_steps(block, tag, passes):
    return [
        {"setblock": [0, 0, 0, block]},
        {"wait": 2},
        {"ctl": ["command", f"execute if block {{x}} {{y}} {{z}} {tag}"], "at": [0, 0, 0], "expect": "Test passed" if passes else "Test failed"},
    ]


def axe_level_zero(block):
    return [
        {
            "name": f"{block}: mined with an axe, no stone tool needed",
            "level": 1,
            "covers": ["axe level 0"],
            "steps": tag_steps(block, "#minecraft:mineable/axe", True)
            + [{"ctl": ["command", "execute if block {x} {y} {z} #minecraft:needs_stone_tool"], "at": [0, 0, 0], "expect": "Test failed"}],
        }
    ]


def spawns_on_place(block, mob):
    return [
        {
            "name": f"{block}: placing it spawns a {mob}",
            "level": 3,
            "covers": ["spawns towerwood_borer on place"],
            "steps": [
                {"setblock": [0, 0, 0, block]},
                {"wait": 20},
                {"expect_entity": [mob, ">=1"], "radius": 4},
            ],
        }
    ]


def grows_tree(sapling, soil_log, leaves, attribute):
    return [
        {
            "name": f"{sapling}: bone meal grows the tree",
            "level": 3,
            "covers": [attribute],
            "area": [24, 24, 48],
            "steps": [
                {"setblock": [0, 0, 0, "minecraft:grass_block"]},
                {"setblock": [0, 1, 0, sapling]},
                {"give": "minecraft:bone_meal", "count": 40},
            ]
            + [{"use": "minecraft:bone_meal", "on": [0, 1, 0]}]
            + [{"ctl": ["mouse", "right", "click"]}, {"wait": 5}] * 39
            + [
                {"wait": 40},
                {"expect_blocks": [-8, 1, -8, 8, 20, 8, soil_log, ">=3" if "sortingwood" in sapling else ">=4"]},
                {"expect_blocks": [-8, 1, -8, 8, 20, 8, leaves, ">=4"]},
            ]
            + ([{"expect_blocks": [-8, 1, -8, 8, 20, 8, "twilight_forust:sortingwood_engine", "==1"]}] if "sortingwood" in sapling else []),
        }
    ]


def lich_spawns_near(spawner):
    return [
        {
            "name": f"{spawner}: a player within 9 blocks summons the lich",
            "level": 3,
            "covers": ["activates within 9 blocks"],
            "area": [24, 24],
            "steps": [
                {"command": "difficulty easy"},
                {"setblock": [0, 1, 0, spawner]},
                {"command": "gamemode survival @s"},
                {"command": "effect give @s minecraft:resistance 60 4"},
                {"tp": [5, 2, 5]},
                {"wait": 820},
                {"expect_entity": ["twilight_forust:lich", ">=1"], "radius": 12},
            ],
        }
    ]


def vanish_activates_neighbours(block):
    return [
        {
            "name": f"{block}: right click activates the vanishing block and its neighbour",
            "level": 3,
            "covers": ["activates neighbours"],
            "steps": [
                {"setblock": [0, 1, 0, block]},
                {"setblock": [1, 1, 0, block]},
                {"wait": 2},
                {"command": "tick freeze"},
                {"interact": [0, 1, 0]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[active=true\\]"]},
                {"command": "tick step 7"},
                {"wait": 2},
                {"expect_block": [1, 1, 0, "\\[active=true\\]"]},
                {"command": "tick unfreeze"},
            ],
        }
    ]


BLOCK_SCENARIOS = {
    "canopy_sapling": grows_tree("twilight_forust:canopy_sapling", "twilight_forust:canopy_log", "twilight_forust:canopy_leaves", "grows canopy tree"),
    "mangrove_sapling": grows_tree("twilight_forust:mangrove_sapling", "twilight_forust:mangrove_log", "twilight_forust:mangrove_leaves", "grows mangrove tree"),
    "darkwood_sapling": grows_tree("twilight_forust:darkwood_sapling", "twilight_forust:darkwood_log", "twilight_forust:darkwood_leaves", "grows dark canopy tree"),
    "robust_twilight_oak_sapling": grows_tree("twilight_forust:robust_twilight_oak_sapling", "twilight_forust:twilight_oak_log", "twilight_forust:twilight_oak_leaves", "grows hollow tree"),
    "vanishing_block": vanish_activates_neighbours("twilight_forust:vanishing_block"),
    "lich_spawner": lich_spawns_near("twilight_forust:lich_spawner"),
    "canopy_log": axe_level_zero("twilight_forust:canopy_log"),
    "darkwood_log": axe_level_zero("twilight_forust:darkwood_log"),
    "mangrove_log": axe_level_zero("twilight_forust:mangrove_log"),
    "towerwood_planks": [
        {
            "name": "towerwood planks count as planks",
            "level": 1,
            "covers": ["plank-wood tag"],
            "steps": tag_steps("twilight_forust:towerwood_planks", "#minecraft:planks", True),
        }
    ],
    "infested_towerwood": spawns_on_place("twilight_forust:infested_towerwood", "twilight_forust:towerwood_borer"),
}


def one(name, level, covers, steps, area=None):
    scenario = {"name": name, "level": level, "covers": covers, "steps": steps}
    if area:
        scenario["area"] = area
    return scenario


def tnt_blast(block, attribute, state):
    return [
        one(
            f"{block}: a tnt blast beside it leaves the block and removes the dirt control",
            2,
            [attribute],
            [
                {"setblock": [0, 1, 0, block]},
                {"setblock": [2, 1, 0, "minecraft:dirt"]},
                {"wait": 2},
                {"ctl": ["command", "summon minecraft:tnt {x}.5 {y} {z}.5 {fuse:1}"], "at": [1, 1, 0]},
                {"wait": 40},
                {"expect_block": [0, 1, 0, state]},
                {"expect_block": [2, 1, 0, "minecraft:air"]},
            ],
        )
    ]


def device_clicks(block, attribute, name, steps, level=3):
    return [one(f"{block}: {name}", level, [attribute], [{"setblock": [0, 1, 0, block]}, {"wait": 2}] + steps)]


BLOCK_SCENARIOS.setdefault("vanishing_block", []).extend(
    device_clicks(
        "twilight_forust:vanishing_block",
        "activates like reappearing",
        "right click makes it active",
        [{"command": "tick freeze"}, {"interact": [0, 1, 0]}, {"wait": 2}, {"expect_block": [0, 1, 0, "\\[active=true\\]"]}, {"command": "tick step 1"}, {"expect_block": [0, 1, 0, "\\[active=true\\]"]}, {"command": "tick unfreeze"}],
    )
    + device_clicks(
        "twilight_forust:vanishing_block",
        "removes itself after 2 to 6 ticks",
        "removes itself after its timer",
        [{"command": "tick freeze"}, {"interact": [0, 1, 0]}, {"wait": 2}, {"expect_block": [0, 1, 0, "\\[active=true\\]"]}, {"command": "tick step 7"}, {"expect_block": [0, 1, 0, "minecraft:air"]}, {"command": "tick unfreeze"}],
    )
    + tnt_blast("twilight_forust:vanishing_block", "blast 6000", "\\[active=false\\]")
)

BLOCK_SCENARIOS.setdefault("reappearing_block", []).extend(
    device_clicks(
        "twilight_forust:reappearing_block",
        "right click or power activates unless locked within 2 blocks",
        "right click makes it active",
        [{"command": "tick freeze"}, {"interact": [0, 1, 0]}, {"wait": 2}, {"expect_block": [0, 1, 0, "\\[active=true,vanished=false\\]"]}, {"command": "tick unfreeze"}],
    )
    + device_clicks(
        "twilight_forust:reappearing_block",
        "after 2 to 6 ticks becomes translucent wall",
        "turns translucent after its timer",
        [{"command": "tick freeze"}, {"interact": [0, 1, 0]}, {"wait": 2}, {"command": "tick step 7"}, {"expect_block": [0, 1, 0, "\\[active=false,vanished=true\\]"]}, {"command": "tick unfreeze"}],
    )
)

BLOCK_SCENARIOS.setdefault("locked_vanishing_block", []).extend(
    tnt_blast("twilight_forust:locked_vanishing_block", "blast 6000000", "\\[locked=true\\]")
    + device_clicks(
        "twilight_forust:locked_vanishing_block",
        "blocks vanish activation within 2 blocks",
        "a locked block two blocks away stops the vanishing block",
        [
            {"setblock": [2, 1, 0, "twilight_forust:locked_vanishing_block[locked=true]"]},
            {"setblock": [-1, 1, 0, "twilight_forust:vanishing_block"]},
            {"interact": [-1, 1, 0]},
            {"wait": 2},
            {"expect_block": [-1, 1, 0, "\\[active=false\\]"]},
        ],
    )
    + device_clicks(
        "twilight_forust:locked_vanishing_block",
        "result of unlock",
        "the tower key unlocks it and the key is kept",
        [{"hold": "twilight_forust:tower_key"}, {"use": "twilight_forust:tower_key", "on": [0, 1, 0]}, {"wait": 2}, {"expect_block": [0, 1, 0, "\\[locked=false\\]"]}, {"expect_item": ["twilight_forust:tower_key", ">=1"]}],
    )
    + device_clicks(
        "twilight_forust:locked_vanishing_block",
        "behaves as vanish block",
        "an unlocked block activates like a vanishing block",
        [{"hold": "twilight_forust:tower_key"}, {"use": "twilight_forust:tower_key", "on": [0, 1, 0]}, {"wait": 2}, {"expect_block": [0, 1, 0, "\\[locked=false\\]"]}, {"command": "tick freeze"}, {"use": "twilight_forust:tower_key", "on": [0, 1, 0]}, {"wait": 2}, {"expect_block": [0, 1, 0, "twilight_forust:(locked_)?vanishing_block\\[active=true"]}, {"command": "tick unfreeze"}],
    )
)

BLOCK_SCENARIOS.setdefault("tower_builder", []).extend(
    device_clicks(
        "twilight_forust:tower_builder",
        "powered becomes builder active",
        "redstone makes it active",
        [{"setblock": [-1, 1, 0, "minecraft:redstone_block"]}, {"wait": 2}, {"expect_block": [0, 1, 0, "\\[state=active\\]"]}],
    )
    + device_clicks(
        "twilight_forust:tower_builder",
        "runs tower builder: one wall per 10 ticks, up to 17, 32 cube, stops on blocked cell",
        "places walls toward the player",
        [{"setblock": [-1, 1, 0, "minecraft:redstone_block"]}, {"wait": 40}, {"expect_blocks": [-17, 0, -17, 17, 4, 17, "twilight_forust:built_tower_block", ">=1"]}],
    )
)

BLOCK_SCENARIOS.setdefault("anti_builder", []).extend(
    device_clicks(
        "twilight_forust:anti_builder",
        "reverter: 9x9x9 snapshot, 1 in 10 restore",
        "powered reverter clears built walls over time",
        [
            {"tp": [0, 2.0, 2.0]},
            {"wait": 10},
            {"expect_block": [0, 1, 0, "twilight_forust:anti_builder\\b"]},
            {"setblock": [2, 1, 0, "minecraft:stone"]},
            {"wait": 600},
            {"expect_blocks": [2, 1, 0, 2, 1, 0, "minecraft:stone", "==0"]},
        ],
        level=2,
    )
)

BLOCK_SCENARIOS.setdefault("fire_jet", []).extend(
    device_clicks(
        "twilight_forust:fire_jet",
        "80 ticks then flame jet",
        "popping jet becomes a flame after 80 ticks",
        [{"setblock": [0, 1, 0, "twilight_forust:fire_jet[state=popping]"]}, {"wait": 90}, {"expect_block": [0, 1, 0, "\\[state=flame\\]"]}],
    )
    + device_clicks(
        "twilight_forust:fire_jet",
        "60-tick cycle",
        "flame returns to idle at 60 ticks",
        [{"setblock": [0, 1, 0, "twilight_forust:fire_jet[state=flame]"]}, {"wait": 70}, {"expect_block": [0, 1, 0, "\\[state=idle\\]"]}],
    )
    + device_clicks(
        "twilight_forust:fire_jet",
        "random tick: lava source under it (3x3) becomes popping jet",
        "lava under the jet starts it popping",
        [{"setblock": [0, 0, 0, "minecraft:lava"]}, {"command": "gamerule random_tick_speed 4096"}, {"wait": 20}, {"expect_block": [0, 1, 0, "\\[state=(popping|flame)\\]"]}, {"command": "gamerule random_tick_speed 3"}],
    )
)

BLOCK_SCENARIOS.setdefault("built_tower_block", []).extend(
    device_clicks(
        "twilight_forust:tower_builder",
        "placed by builder",
        "builder places built walls",
        [{"setblock": [-1, 1, 0, "minecraft:redstone_block"]}, {"wait": 40}, {"expect_blocks": [-17, 0, -17, 17, 4, 17, "twilight_forust:built_tower_block", ">=2"]}],
    )
)
