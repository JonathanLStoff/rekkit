from contract_scenarios_x_items2 import base

POWDER = "twilight_forust:transformation_powder"


def clear_mobs():
    return [{"command": "kill @e[distance=..24,type=!minecraft:player]"}, {"wait": 40}]


def pair_steps(src, dst):
    return clear_mobs() + [
        {"summon": src, "at": [0, 1, 0], "nbt": "{NoAI:1b}"},
        {"wait": 20},
        {"interact_entity": src},
        {"wait": 10},
        {"expect_entity": [dst, "==1"], "radius": 4},
        {"expect_entity": [src, "==0"], "radius": 4},
    ]


def powder_steps(pairs):
    steps = base() + [
        {"command": "difficulty easy"},
        {"give": POWDER, "count": 30},
        {"hold": POWDER},
        {"wait": 5},
    ]
    for a, b in pairs:
        steps += pair_steps(a, b) + pair_steps(b, a)
    return steps


def scenario(name, pairs, covers):
    return {"name": name, "level": 2, "covers": [covers], "steps": powder_steps(pairs)}


SCENARIOS = {
    "transformation_powder": [
        scenario(
            "transformation powder turns a raven into a chicken and back",
            [("twilight_forust:raven", "minecraft:chicken")],
            "raven pair is chicken",
        ),
        scenario(
            "transformation powder turns a penguin into a squid and back",
            [("twilight_forust:penguin", "minecraft:squid")],
            "penguin pair is squid",
        ),
        scenario(
            "transformation powder turns a redcap into a zombie and back",
            [("twilight_forust:redcap", "minecraft:zombie")],
            "redcap pair is zombie",
        ),
        scenario(
            "transformation powder turns a wraith into a skeleton and back",
            [("twilight_forust:wraith", "minecraft:skeleton")],
            "wraith pair is skeleton",
        ),
        {
            "name": "transformation powder turns a skeleton druid into a skeleton",
            "level": 2,
            "covers": ["skeleton druid pair is skeleton"],
            "steps": powder_steps([])
            + pair_steps("twilight_forust:skeleton_druid", "minecraft:skeleton"),
        },
    ]
}
