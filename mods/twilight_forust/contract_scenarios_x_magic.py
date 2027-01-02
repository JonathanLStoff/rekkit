def magnet_vein_steps(block):
    return [
        {"command": "tick unfreeze"},
        {"command": "tick rate 20"},
        {"command": "kill @e[type=minecraft:item,distance=..24]"},
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
        {"give": "twilight_forust:ore_magnet", "count": 1},
        {"hold": "twilight_forust:ore_magnet"},
        {"wait": 5},
        {"command": "fill ~-1 ~1 ~5 ~1 ~1 ~5 minecraft:stone"},
        {"command": f"fill ~-1 ~1 ~12 ~1 ~1 ~19 {block}"},
        {"setblock": [2, 1, 17, block]},
        {"wait": 5},
        {"use_item": 1.0},
        {"wait": 20},
        {"expect_blocks": [-1, 1, 3, 1, 1, 10, block, "==24"]},
        {"expect_blocks": [-1, 1, 11, 1, 1, 17, "minecraft:stone", "==21"]},
        {"expect_block": [2, 1, 17, block]},
        {"ctl": ["command", "execute unless items entity @s weapon.mainhand twilight_forust:ore_magnet"], "expect": "Test passed"},
    ]


def wheat_clock_steps():
    return [
        {"command": "gamerule random_tick_speed 0"},
        {"command": "time set noon"},
        {"command": "fill ~-15 ~-1 ~-15 ~15 ~-1 ~15 minecraft:farmland"},
        {"command": "fill ~-15 ~ ~-15 ~15 ~ ~15 minecraft:wheat"},
        {"setblock": [0, 1, 0, "twilight_forust:timewood_clock"]},
        {"wait": 2},
        {"interact": [0, 1, 0]},
        {"wait": 2},
        {"expect_block": [0, 1, 0, "\\[active=true\\b"]},
        {"wait": 200},
        {"expect_blocks": [-8, 0, -8, 8, 0, 8, "minecraft:wheat\\[age=0\\]", "<289"]},
        {"command": "gamerule random_tick_speed 3"},
    ]


def sapling_steps():
    return [
        {"command": "gamerule random_tick_speed 4096"},
        {"command": "time set noon"},
        {"setblock": [0, 0, 0, "minecraft:grass_block"]},
        {"setblock": [0, 1, 0, "twilight_forust:twilight_oak_sapling"]},
        {"wait": 100},
        {"expect_blocks": [-8, 1, -8, 8, 20, 8, "twilight_forust:twilight_oak_log", ">=4"]},
        {"command": "gamerule random_tick_speed 3"},
    ]


def sorting_merge_steps():
    return [
        {"setblock": [-2, 1, 0, "minecraft:chest"]},
        {"setblock": [2, 1, 0, "minecraft:chest"]},
        {"setblock": [0, 1, 0, "twilight_forust:sortingwood_engine[active=true]"]},
        {"wait": 2},
        {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 64"], "at": [-2, 1, 0]},
        {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 10"], "at": [2, 1, 0]},
        {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:cobblestone 5"], "at": [2, 1, 0]},
        {"wait": 200},
        {"expect_container": [2, 1, 0, "minecraft:cobblestone", "==79"]},
        {"expect_container": [-2, 1, 0, "minecraft:cobblestone", "==0"]},
    ]


SCENARIOS = {
    "timewood_log": [
        {
            "name": "timewood_log: a lit tree of time makes 480 random ticks a second within 16 blocks",
            "level": 3,
            "covers": ["480 random ticks per second within 16 blocks"],
            "area": [32, 32],
            "steps": wheat_clock_steps(),
        }
    ],
    "twilight_oak_sapling": [
        {
            "name": "twilight_oak_sapling: in daylight a random tick grows a small twilight oak",
            "level": 3,
            "covers": ["random tick, light 9+, 1 in 7: grows small twilight oak"],
            "area": [24, 24],
            "steps": sapling_steps(),
        }
    ],
    "sortingwood_log": [
        {
            "name": "sortingwood_engine: a whole stack merges into the chest holding its category, filling partial stacks",
            "level": 3,
            "covers": ["whole-stack merge"],
            "steps": sorting_merge_steps(),
        }
    ],
    "ore_magnet": [
        {
            "name": "ore_magnet: one pull takes a 24-block vein of iron ore and leaves the rest",
            "level": 2,
            "covers": ["24-block vein"],
            "area": [40, 40],
            "steps": magnet_vein_steps("minecraft:iron_ore"),
        },
        {
            "name": "ore_magnet: iron ore 28 blocks out is pulled to ground 2 blocks out",
            "level": 2,
            "covers": ["9 rays of 32"],
            "area": [40, 40],
            "steps": [
                {"command": "tick unfreeze"},
                {"command": "tick rate 20"},
                {"command": "kill @e[type=minecraft:item,distance=..24]"},
                {"command": "gamemode survival @s"},
                {"command": "clear @s"},
                {"give": "twilight_forust:ore_magnet", "count": 1},
                {"hold": "twilight_forust:ore_magnet"},
                {"wait": 5},
                {"setblock": [0, 1, 2, "minecraft:stone"]},
                {"setblock": [0, 1, 28, "minecraft:iron_ore"]},
                {"use_item": 1.0},
                {"wait": 20},
                {"expect_blocks": [0, 1, 2, 0, 1, 2, "minecraft:iron_ore", "==1"]},
                {"expect_blocks": [0, 1, 28, 0, 1, 28, "minecraft:stone", "==1"]},
            ],
        },
        {
            "name": "ore_magnet: iron ore 34 blocks out is beyond the 32-block ray and stays",
            "level": 2,
            "covers": ["range 32"],
            "area": [40, 40],
            "steps": [
                {"command": "tick unfreeze"},
                {"command": "tick rate 20"},
                {"command": "kill @e[type=minecraft:item,distance=..24]"},
                {"command": "gamemode survival @s"},
                {"command": "clear @s"},
                {"give": "twilight_forust:ore_magnet", "count": 1},
                {"hold": "twilight_forust:ore_magnet"},
                {"wait": 5},
                {"setblock": [0, 1, 2, "minecraft:stone"]},
                {"setblock": [0, 1, 34, "minecraft:iron_ore"]},
                {"use_item": 1.0},
                {"wait": 20},
                {"expect_blocks": [0, 1, 2, 0, 1, 2, "minecraft:stone", "==1"]},
                {"expect_blocks": [0, 1, 34, 0, 1, 34, "minecraft:iron_ore", "==1"]},
            ],
        },
    ],
    "liveroot_block": [
        {
            "name": "liveroot_block: the ore magnet pulls a liveroot vein as ore",
            "level": 2,
            "covers": ["ore for the ore magnet"],
            "area": [40, 40],
            "steps": magnet_vein_steps("twilight_forust:liveroot_block"),
        }
    ],
}
