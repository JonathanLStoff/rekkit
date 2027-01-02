from contract_scenarios_x_particles import AIR_REGION, moving

MOD = "twilight_forust:"
SMOKER = MOD + "smoking_block"
FIRE_JET = MOD + "fire_jet"
STONE = "minecraft:stone"
PART_VIEW = [0, 2.5, -3]
PART_LOOK = [0, 22]
PART_REGION = [0.3, 0.3, 0.7, 0.9]
SMOKER_SETUP = [{"setblock": [0, 0, 0, STONE]}, {"setblock": [0, 1, 0, SMOKER]}]
PIG = "minecraft:pig"
PIG_TAG = "tfsmoke"


def stage(setup):
    return [{"command": "time set noon"}, {"tp": PART_VIEW}, {"look": PART_LOOK}] + setup


def pig_on_block():
    return [
        {"command": f"kill @e[tag={PIG_TAG}]"},
        {"command": f'summon {PIG} 0.5 2 0.5 {{NoAI:1b,Tags:["{PIG_TAG}"]}}'},
    ]


CICADA = MOD + "cicada"
CICADA_AT = [0, 1, 0]
SONG_SAMPLES = 90
SONG_STATE = (r"(?=[^\0]*singing\W+true)(?=[^\0]*left\W+\d{1,2}\D)"
              r"|(?=[^\0]*singing\W+false)(?=[^\0]*left\W+(1\d\d|\d{1,2})\D)")


def cicada_song():
    steps = [
        {"command": "scoreboard objectives add tfs dummy"},
        {"command": "scoreboard players set #sing tfs 0"},
        {"command": "scoreboard players set #rest tfs 0"},
        {"setblock": [0, 0, 0, STONE]},
        {"setblock": [0, 1, 0, CICADA]},
        {"wait": 5},
    ]
    for _ in range(SONG_SAMPLES):
        steps += [
            {"ctl": ["command", 'execute if data block {x} {y} {z} {singing:"true"} run scoreboard players add #sing tfs 1'],
             "at": CICADA_AT, "expect": "ok"},
            {"ctl": ["command", 'execute if data block {x} {y} {z} {singing:"false"} run scoreboard players add #rest tfs 1'],
             "at": CICADA_AT, "expect": "ok"},
            {"ctl": ["command", "data get block {x} {y} {z}"], "at": CICADA_AT, "expect": SONG_STATE},
            {"wait": 5},
        ]
    return steps + [
        {"command": "scoreboard players get #sing tfs", "save": {"name": "sing", "regex": r"has (\d+)"}},
        {"command": "scoreboard players get #rest tfs", "save": {"name": "rest", "regex": r"has (\d+)"}},
        {"command": "scoreboard objectives remove tfs"},
        {"expect_value": f"$sing + $rest >= {SONG_SAMPLES - 5}"},
        {"expect_value": f"$sing + $rest <= {SONG_SAMPLES + 5}"},
        {"expect_value": "$sing * 100 >= $rest * 40"},
        {"expect_value": "$sing * 100 <= $rest * 125"},
    ]


SCENARIOS = {
    "cicada": [
        {
            "name": "cicada: it sings 100 ticks, then rests 100 to 199 ticks, again and again",
            "for": ["cicada"],
            "level": 3,
            "covers": ["sings 100 ticks every 100 to 199 ticks"],
            "steps": cicada_song(),
        },
    ],
    "smoking_block": [
        moving("smoking_block: smoke only: smoke rises from the block over time", 3, ["smoke only"], SMOKER, "smk", AIR_REGION),
        {
            "name": "smoking_block: smoke only: a pig standing on it for 200 ticks takes no damage and does not burn",
            "level": 3,
            "covers": ["smoke only"],
            "steps": stage(SMOKER_SETUP) + pig_on_block() + [
                {"command": f"data get entity @e[tag={PIG_TAG},limit=1] Health", "save": {"name": "sm_h0", "regex": r"([0-9.]+)f?"}},
                {"wait": 200},
                {"command": f"data get entity @e[tag={PIG_TAG},limit=1] Health", "save": {"name": "sm_h1", "regex": r"([0-9.]+)f?"}},
                {"command": f"data get entity @e[tag={PIG_TAG},limit=1] Fire", "save": {"name": "sm_f", "regex": r"(-?[0-9]+)s"}},
                {"expect_value": "$sm_h1 >= $sm_h0"},
                {"expect_value": "$sm_f <= 0"},
                {"command": f"kill @e[tag={PIG_TAG}]"},
            ],
        },
        {
            "name": "smoking_block: smoke only: no fire or fire jet appears around it after 200 ticks",
            "level": 3,
            "covers": ["smoke only"],
            "steps": stage(SMOKER_SETUP) + [
                {"wait": 200},
                {"expect_blocks": [-1, 0, -1, 1, 3, 1, "minecraft:fire", "==0"]},
                {"expect_blocks": [-1, 0, -1, 1, 3, 1, FIRE_JET, "==0"]},
            ],
        },
    ],
}
