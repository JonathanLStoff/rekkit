from contract_scenarios_blocks import axe_level_zero, grows_tree


def switch_scenario(block):
    return [
        {
            "name": f"{block}: right click switches active on, then off",
            "level": 3,
            "covers": ["right click switches active (true, false)"],
            "steps": [
                {"setblock": [0, 1, 0, block]},
                {"wait": 2},
                {"interact": [0, 1, 0]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[active=true\\b"]},
                {"interact": [0, 1, 0]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, "\\[active=false\\b"]},
            ],
        }
    ]


def root_support_steps():
    supports = ["minecraft:dirt", "minecraft:grass_block", "twilight_forust:roots"]
    steps = []
    for i, support in enumerate(supports):
        steps += [
            {"setblock": [2 * i, 1, 0, support]},
            {"setblock": [2 * i, 0, 0, "twilight_forust:root_strands"]},
        ]
    steps += [
        {"setblock": [6, 2, 0, "twilight_forust:roots"]},
        {"setblock": [6, 1, 0, "twilight_forust:root_strands"]},
        {"setblock": [6, 0, 0, "twilight_forust:root_strands"]},
    ]
    steps.append({"wait": 4})
    steps.append({"expect_blocks": [0, 0, 0, 6, 0, 0, "twilight_forust:root_strands", "==4"]})
    for x in (0, 2, 4, 6):
        steps.append({"setblock": [x, 1, 0, "minecraft:air"]})
    steps.append({"wait": 4})
    steps.append({"expect_blocks": [0, 0, 0, 6, 0, 0, "twilight_forust:root_strands", "==0"]})
    return steps


SCENARIOS = {
    "minewood_core": switch_scenario("twilight_forust:minewood_core"),
    "sortingwood_engine": switch_scenario("twilight_forust:sortingwood_engine"),
    "timewood_clock": switch_scenario("twilight_forust:timewood_clock"),
    "heart_of_transformation": switch_scenario("twilight_forust:heart_of_transformation"),
    "minewood_sapling": grows_tree(
        "twilight_forust:minewood_sapling", "twilight_forust:minewood_log", "twilight_forust:minewood_leaves", "grows miner's tree"
    ),
    "sortingwood_sapling": grows_tree(
        "twilight_forust:sortingwood_sapling", "twilight_forust:sortingwood_log", "twilight_forust:sortingwood_leaves", "grows sorting tree"
    ),
    "timewood_sapling": grows_tree(
        "twilight_forust:timewood_sapling", "twilight_forust:timewood_log", "twilight_forust:timewood_leaves", "grows tree of time"
    ),
    "transwood_sapling": grows_tree(
        "twilight_forust:transwood_sapling", "twilight_forust:transwood_log", "twilight_forust:transwood_leaves", "grows tree of transformation"
    ),
    "twilight_oak_log": axe_level_zero("twilight_forust:twilight_oak_log"),
    "root_strands": [
        {
            "name": "root strands stay on roots, root strand, grass or dirt and pop off when the support goes",
            "level": 2,
            "covers": ["needs roots, root strand, grass or dirt above"],
            "area": [16, 16],
            "steps": root_support_steps(),
        }
    ],
    "sortingwood_log": [
        {
            "name": "sortingwood_engine: once per second moves a whole stack into the chest holding the most of that item",
            "level": 3,
            "covers": ["once per second moves one stack between chests within 16 blocks"],
            "steps": [
                {"setblock": [-2, 1, 0, "minecraft:chest"]},
                {"setblock": [2, 1, 0, "minecraft:chest"]},
                {"setblock": [0, 1, 0, "twilight_forust:sortingwood_engine[active=true]"]},
                {"wait": 2},
                {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 64"], "at": [-2, 1, 0]},
                {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 1"], "at": [2, 1, 0]},
                {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:cobblestone 1"], "at": [2, 1, 0]},
                {"wait": 120},
                {"expect_container": [2, 1, 0, "minecraft:cobblestone", "==66"]},
                {"expect_container": [-2, 1, 0, "minecraft:cobblestone", "==0"]},
            ],
        }
    ],
}
