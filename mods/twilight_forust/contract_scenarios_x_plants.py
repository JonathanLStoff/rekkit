def critter_scenarios(block, covers):
    return [
        {
            "name": f"{block}: stays in a closed dark box after a long wait at night",
            "level": 2,
            "covers": covers[:1],
            "area": [12, 12],
            "steps": [
                {"command": "gamerule random_tick_speed 4096"},
                {"command": "time set midnight"},
                {"setblock": [4, 2, 0, "minecraft:stone"]},
                {"setblock": [3, 1, 0, "minecraft:stone"]},
                {"setblock": [5, 1, 0, "minecraft:stone"]},
                {"setblock": [4, 1, -1, "minecraft:stone"]},
                {"setblock": [4, 1, 1, "minecraft:stone"]},
                {"setblock": [4, 1, 0, block]},
                {"wait": 200},
                {"expect_blocks": [4, 1, 0, 4, 1, 0, block, "==1"]},
                {"command": "gamerule random_tick_speed 3"},
            ],
        },
        {
            "name": f"{block}: goes when its support is removed",
            "level": 2,
            "covers": covers[1:],
            "area": [12, 12],
            "steps": [
                {"setblock": [6, 2, 0, "minecraft:stone"]},
                {"setblock": [6, 1, 0, block]},
                {"wait": 10},
                {"setblock": [6, 2, 0, "minecraft:air"]},
                {"wait": 20},
                {"expect_blocks": [6, 1, 0, 6, 1, 0, block, "==0"]},
            ],
        },
    ]


SCENARIOS = {
    "hedge": [
        {
            "name": "survival player stepping into a hedge takes 3 damage",
            "level": 2,
            "covers": ["touch 3 damage"],
            "steps": [
                {"command": "gamemode survival @s"},
                {"command": "difficulty easy"},
                {"command": "gamerule natural_health_regeneration false"},
                {"setblock": [1, 0, 0, "twilight_forust:hedge"]},
                {"wait": 10},
                {"state": "health", "save": "hp0"},
                {"tp": [1, 1, 0]},
                {"wait": 1},
                {"tp": [3, 0, 3]},
                {"state": "health", "save": "hp1"},
                {"command": "gamerule natural_health_regeneration true"},
                {"expect_value": "$hp0 - $hp1 >= 3 && ($hp0 - $hp1) % 3 == 0"},
            ],
        }
    ],
    "darkwood_leaves": [
        {
            "name": "darkwood leaves do not hurt a survival player looking at them over random ticks",
            "level": 3,
            "covers": ["no random tick", "a looking player takes 0 damage"],
            "steps": [
                {"command": "gamemode survival @s"},
                {"command": "difficulty easy"},
                {"command": "gamerule random_tick_speed 4096"},
                {"setblock": [0, 2, 2, "twilight_forust:darkwood_leaves"]},
                {"tp": [0, 1, 0]},
                {"look": [0, 0]},
                {"wait": 5},
                {"state": "health", "save": "hp0"},
                {"wait": 20},
                {"state": "health", "save": "hp1"},
                {"expect_value": "$hp0 - $hp1 == 0"},
                {"command": "gamerule random_tick_speed 3"},
            ],
        }
    ],
    "firefly": critter_scenarios("twilight_forust:firefly", ["stays in the dark", "goes when its support is removed"]),
    "moonworm": critter_scenarios("twilight_forust:moonworm", ["stays in the dark", "goes when its support is removed"]),
    "infested_towerwood": [
        {
            "name": "breaking infested towerwood in survival spawns a towerwood borer and no item",
            "level": 3,
            "covers": [],
            "steps": [
                {"command": "gamemode survival @s"},
                {"command": "difficulty easy"},
                {"command": "kill @e[type=minecraft:item,distance=..24]"},
                {"hold": "minecraft:netherite_pickaxe"},
                *[{"setblock": [x, y, z, "minecraft:glass"]} for x in range(-2, 3) for z in range(-2, 3) for y in range(1, 5) if max(abs(x), abs(z)) == 2 or y == 4],
                {"tp": [1, 1, 1]},
                {"setblock": [0, 1, 0, "twilight_forust:infested_towerwood"]},
                {"wait": 2},
                {"break": [0, 1, 0]},
                {"wait": 2},
                {"expect_entity": ["twilight_forust:towerwood_borer", ">=1"], "radius": 4},
                {"expect_entity": ["minecraft:item", "==0"], "radius": 4},
            ],
        }
    ],
    "torchberry_plant": [
        {
            "name": "torchberry stays in a closed dark box after a long wait at night",
            "level": 2,
            "covers": ["stays in the dark"],
            "area": [12, 12],
            "steps": [
                {"command": "gamerule random_tick_speed 4096"},
                {"command": "time set midnight"},
                {"setblock": [4, 2, 0, "minecraft:grass_block"]},
                {"setblock": [3, 1, 0, "minecraft:stone"]},
                {"setblock": [5, 1, 0, "minecraft:stone"]},
                {"setblock": [4, 1, -1, "minecraft:stone"]},
                {"setblock": [4, 1, 1, "minecraft:stone"]},
                {"setblock": [4, 1, 0, "twilight_forust:torchberry_plant"]},
                {"wait": 200},
                {"expect_blocks": [4, 1, 0, 4, 1, 0, "twilight_forust:torchberry_plant", "==1"]},
                {"command": "gamerule random_tick_speed 3"},
            ],
        },
        {
            "name": "torchberry goes when the block above is removed",
            "level": 2,
            "covers": ["breaks when the block above goes"],
            "area": [12, 12],
            "steps": [
                {"setblock": [6, 2, 0, "minecraft:grass_block"]},
                {"setblock": [6, 1, 0, "twilight_forust:torchberry_plant"]},
                {"wait": 10},
                {"setblock": [6, 2, 0, "minecraft:air"]},
                {"wait": 20},
                {"expect_blocks": [6, 1, 0, 6, 1, 0, "twilight_forust:torchberry_plant", "==0"]},
            ],
        }
    ],
}
