from contract_scenarios_x_items2 import base

SPEC = "planning/mods/twilight_forust.md"
DRUID = "twilight_forust:skeleton_druid"
TOME = "twilight_forust:death_tome"


def bolt_effect(name, mob, difficulty, effect_regex, wait, covers):
    return {
        "name": name,
        "level": 2,
        "covers": covers,
        "text": f"{SPEC} section 5 projectiles: {mob} bolt effect by difficulty.",
        "steps": base()
        + [
            {"command": f"difficulty {difficulty}"},
            {"command": f"summon {mob} ~ ~ ~-8"},
            {"wait": wait},
            {"ctl": ["command", "data get entity @s active_effects"], "expect": effect_regex},
        ],
    }


SCENARIOS = {
    "skeleton_druid": [
        bolt_effect(
            "skeleton druid nature bolt poisons for 7 s on easy",
            DRUID,
            "easy",
            r"poison.*amplifier:0b",
            200,
            ["nature bolt poison amplifier 0 at difficulty 1"],
        ),
    ],
    "death_tome": [
        bolt_effect(
            "death tome bolt gives wither amplifier 1 on easy",
            TOME,
            "easy",
            r"wither.*amplifier:1b",
            200,
            ["tome bolt effect at amplifier 1", "death tome fires twilight_forust:tome_bolt, a sprite-drawn projectile of its own type, not an arrow"],
        ),
    ],
}
