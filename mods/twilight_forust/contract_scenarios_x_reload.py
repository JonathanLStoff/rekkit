MOD = "twilight_forust:"
UNCRAFTING = MOD + "uncrafting_table"
DIAMOND = "minecraft:diamond"
PLAYER = [0.0, 2.0, 12.0]
DAMAGE = 50
BOSSES = {"hydra": 360, "lich": 100, "naga": 200}


def boss_reload(name, max_hp):
    kind = f"type={MOD}{name}"
    real = f"{kind},nbt={{ShadowClone:0}}" if name == "lich" else kind
    boss = f"@e[{real},limit=1]"
    one = {"ctl": ["command", f"execute if entity @e[{real}]"], "expect": r"[Cc]ount: 1\b"}
    bounded = [{"ctl": ["command", f"execute if entity @e[{kind}]"], "expect": r"[Cc]ount: [0-3]\b"}] if name == "lich" else []
    return [
        {
            "name": f"{name}: after its chunk is saved and loaded, exactly one remains, with no more health than before",
            "level": 5,
            "covers": [],
            "steps": [
                {"command": "difficulty easy"},
                {"command": "gamemode creative @a"},
                {"command": "clear @a"},
                {"tp": PLAYER},
                {"summon": MOD + name, "at": [0, 1, 0], **({"nbt": "{ShieldStrength:0}"} if name == "lich" else {})},
                {"wait": 20},
                {"ctl": ["command", f"damage {boss} {DAMAGE}"]},
                {"wait": 5},
                {"data": {"entity": boss, "path": "Health"}, "save": "before"},
                *([] if name == "hydra" else [{"expect_value": f"$before < {max_hp}"}]),
                one,
                {"reload_chunk": True},
                {"wait": 80},
                one,
                {"data": {"entity": boss, "path": "Health"}, "save": "after"},
                {"expect_value": "$after <= $before + 1"},
                *bounded,
            ],
        }
    ]


def uncrafting_reload():
    return [
        {
            "name": "uncrafting table: an item laid in it is still in the table after a reload",
            "level": 5,
            "covers": [],
            "steps": [
                {"setblock": [0, 1, 0, UNCRAFTING]},
                {"wait": 2},
                {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.0 with {DIAMOND} 1"], "at": [0, 1, 0]},
                {"expect_container": [0, 1, 0, DIAMOND, "==1"]},
                {"reload_chunk": True},
                {"wait": 20},
                {"expect_block": [0, 1, 0, UNCRAFTING]},
                {"expect_container": [0, 1, 0, DIAMOND, "==1"]},
            ],
        }
    ]


SCENARIOS = {
    **{f"{name}_spawner": boss_reload(name, hp) for name, hp in BOSSES.items()},
    "uncrafting_table": uncrafting_reload(),
}
