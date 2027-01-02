VANISHING = "twilight_forust:vanishing_block"
REAPPEARING = "twilight_forust:reappearing_block"
FIRE_JET = "twilight_forust:fire_jet"
SMOKING = "twilight_forust:smoking_block"
AIR = "minecraft:air"
ANTI_BUILT = "twilight_forust:anti_built_block"
BUILDER = "twilight_forust:tower_builder"
ANTI = "twilight_forust:anti_builder"
REPLACED = "twilight_forust:tower_translucent_replaced"
SPEC = "planning/mods/twilight_forust.md"


def base():
    return [
        {"command": "tick unfreeze"},
        {"command": "tick rate 20"},
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
        {"command": "kill @e[type=minecraft:item,distance=..24]"},
        {"command": "time set noon"},
    ]


def vanish_timer():
    return {
        "name": "vanishing block removes itself 2 to 6 ticks after activation",
        "level": 1,
        "covers": ["removes itself after 2 to 6 ticks"],
        "text": f"{SPEC} section 3.2 (vanish_block_active): after 2 to 6 ticks removes itself.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, VANISHING]},
            {"wait": 5},
            {"command": "tick freeze"},
            {"interact": [0, 1, 0]},
            {"wait": 2},
            {"expect_block": [0, 1, 0, VANISHING]},
            {"command": "tick step 7"},
            {"expect_block": [0, 1, 0, AIR]},
            {"command": "tick unfreeze"},
        ],
    }


def vanish_neighbours():
    return {
        "name": "vanishing block activates its neighbour vanishing block",
        "level": 1,
        "covers": ["activates neighbours"],
        "text": f"{SPEC} section 3.2 (vanish_block_active): removing itself sets neighbour vanish blocks active.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, VANISHING]},
            {"setblock": [1, 1, 0, VANISHING]},
            {"wait": 5},
            {"command": "tick freeze"},
            {"interact": [0, 1, 0]},
            {"wait": 2},
            {"command": "tick step 7"},
            {"expect_block": [0, 1, 0, AIR]},
            {"command": "tick step 7"},
            {"expect_block": [1, 1, 0, AIR]},
            {"command": "tick unfreeze"},
        ],
    }


def reappear_timer():
    return {
        "name": "reappearing block turns translucent 2 to 6 ticks after activation",
        "level": 1,
        "covers": ["after 2 to 6 ticks becomes translucent wall"],
        "text": f"{SPEC} section 3.2 (reappearing_block_active): after 2 to 6 ticks becomes the translucent wall.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, REAPPEARING]},
            {"wait": 5},
            {"command": "tick freeze"},
            {"interact": [0, 1, 0]},
            {"wait": 2},
            {"expect_block": [0, 1, 0, "\\[active=true,vanished=false\\]"]},
            {"command": "tick step 7"},
            {"expect_block": [0, 1, 0, "\\[active=false,vanished=true\\]"]},
            {"command": "tick unfreeze"},
        ],
    }


def jet_cycle():
    return {
        "name": "flame fire jet returns to idle after a 60-tick cycle",
        "level": 1,
        "covers": ["60-tick cycle"],
        "text": f"{SPEC} section 3.1 (fire_jet_flame): 60-tick cycle, returns to fire_jet_idle at 60 ticks.",
        "steps": base()
        + [
            {"ctl": ["command", "setblock {x} {y} {z} twilight_forust:fire_jet[state=flame]"], "at": [0, 1, 0]},
            {"wait": 50},
            {"expect_block": [0, 1, 0, "\\[state=flame\\]"]},
            {"wait": 20},
            {"expect_block": [0, 1, 0, "\\[state=idle\\]"]},
        ],
    }


def anti_pop():
    return {
        "name": "anti built block pops to air after its tick on a neighbour signal and activates the vanishing block beside it",
        "level": 3,
        "covers": ["pops to air after its tick", "triggers neighbours"],
        "text": f"{SPEC} section 3.2 (tower_translucent_vanish): after its tick becomes air with a pop; triggers neighbour vanish activation.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, ANTI_BUILT]},
            {"setblock": [1, 1, 0, VANISHING]},
            {"wait": 2},
            {"expect_block": [0, 1, 0, ANTI_BUILT]},
            {"expect_block": [1, 1, 0, VANISHING]},
            {"command": "tick freeze"},
            {"setblock": [0, 2, 0, "minecraft:redstone_block"]},
            {"command": "tick step 1"},
            {"wait": 2},
            {"expect_block": [0, 1, 0, AIR]},
            {"expect_block": [1, 1, 0, "\\[active=true\\]"]},
            {"command": "tick unfreeze"},
            {"wait": 10},
            {"expect_block": [1, 1, 0, AIR]},
        ],
    }


def anti_reverter():
    return {
        "name": "reverter replaces a changed east-facing top stair with tower_translucent_replaced, and the same stair returns when the anti-builder is gone and the chunk reloads",
        "level": 3,
        "covers": ["a restored non-air cell becomes tower_translucent_replaced"],
        "text": f"{SPEC} section 3.2 (antibuilder_block, tower_translucent_replaced): a restored non-air cell becomes tower_translucent_replaced.",
        "steps": base()
        + [
            {"setblock": [2, 1, 0, "minecraft:oak_stairs[facing=east,half=top]"]},
            {"setblock": [0, 1, 0, ANTI]},
            {"wait": 5},
            {"setblock": [2, 1, 0, "minecraft:dirt"]},
            {"wait": 1200},
            {"expect_block": [2, 1, 0, REPLACED]},
            {"setblock": [0, 1, 0, AIR]},
            {"wait": 5},
            {"reload_chunk": True},
            {"wait": 20},
            {"expect_block": [2, 1, 0, "minecraft:oak_stairs\\[facing=east,half=top,shape=straight,waterlogged=false\\]"]},
        ],
    }


def chest_kept():
    return {
        "name": "reverter leaves a chest with items alone, and the items stay through a chunk reload",
        "level": 3,
        "covers": [],
        "text": f"{SPEC} section 3.2 (antibuilder_block): the reverter restores changed cells only; a chest with items is a block entity and is not replaced.",
        "steps": base()
        + [
            {"setblock": [3, 1, 0, "minecraft:chest"]},
            {"ctl": ["command", 'data merge block {x} {y} {z} {Items:[{Slot:0b,id:"minecraft:stone",Count:5b}]}'], "at": [3, 1, 0]},
            {"setblock": [0, 1, 0, ANTI]},
            {"wait": 60},
            {"expect_container": [3, 1, 0, "minecraft:stone", "==5"]},
            {"reload_chunk": True},
            {"wait": 20},
            {"expect_block": [3, 1, 0, "minecraft:chest"]},
            {"expect_container": [3, 1, 0, "minecraft:stone", "==5"]},
        ],
    }


def builder_unpowered():
    return {
        "name": "tower builder goes back to idle when its signal is removed",
        "level": 3,
        "covers": ["unpowered goes back to builder_block"],
        "text": f"{SPEC} section 3.2 (builder_block_timed_out): unpowered goes back to builder_block.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, BUILDER]},
            {"setblock": [0, 2, 0, "minecraft:redstone_block"]},
            {"wait": 25},
            {"expect_block": [0, 1, 0, "\\[state=active\\]"]},
            {"setblock": [0, 2, 0, AIR]},
            {"wait": 2},
            {"expect_block": [0, 1, 0, "\\[state=idle\\]"]},
        ],
    }


def builder_timeout():
    return {
        "name": "tower builder times out 60 ticks after it stops on a blocked cell",
        "level": 3,
        "covers": ["set 60 ticks after builder stops"],
        "text": f"{SPEC} section 3.2 (builder_block_timed_out): set 60 ticks after the builder stops.",
        "steps": base()
        + [
            {"setblock": [1, 1, 0, "minecraft:stone"]},
            {"setblock": [-1, 1, 0, "minecraft:stone"]},
            {"setblock": [0, 1, 1, "minecraft:stone"]},
            {"setblock": [0, 1, -1, "minecraft:stone"]},
            {"setblock": [0, 0, 0, "minecraft:stone"]},
            {"setblock": [0, 2, 0, "minecraft:redstone_block"]},
            {"setblock": [0, 1, 0, BUILDER]},
            {"wait": 30},
            {"expect_block": [0, 1, 0, "\\[state=active\\]"]},
            {"wait": 60},
            {"expect_block": [0, 1, 0, "\\[state=timeout\\]"]},
        ],
    }


def smoker_harmless():
    return {
        "name": "smoking block placed beside a cow (smoke and no-damage not yet tested)",
        "level": 3,
        "covers": [],
        "text": f"{SPEC} section 3.1 (fire_jet_smoker): smoke particles every 4 ticks, no damage. Open: the harness cannot see smoke particles, and a cow beside an unlit block is not hurt by anything, so this checks nothing.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, SMOKING]},
            {"ctl": ["command", "summon minecraft:cow {x} {y} {z}"], "at": [1, 1, 0]},
            {"wait": 60},
            {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=minecraft:cow,distance=..6]"], "at": [0, 1, 0], "expect": "Test passed"},
        ],
    }


SCENARIOS = {
    "vanishing_block": [vanish_timer(), vanish_neighbours()],
    "anti_built_block": [anti_pop()],
    "tower_builder": [builder_unpowered(), builder_timeout()],
    "anti_builder": [anti_reverter(), chest_kept()],
    "reappearing_block": [reappear_timer()],
    "fire_jet": [jet_cycle()],
    "smoking_block": [smoker_harmless()],
}
