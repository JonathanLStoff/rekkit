FIELD = "field"
AIR = "air"
AREA = [16, 16]
PROJECTOR = "mrfs:projector[facing=north]"


def projector_setup(module, extra=(), power="infinite_power_card"):
    steps = [
        {"command": "clear @s"},
        {"setblock": [0, 0, 0, PROJECTOR]},
        {"setblock": [0, -1, 0, "minecraft:redstone_block"]},
        item_slot(0, f"mrfs:{power}"),
        item_slot(1, f"mrfs:{module}"),
    ]
    for item in extra:
        steps.append(item_slot(2, f"mrfs:{item}"))
    steps.append({"wait": 60})
    return steps


def field_at(points):
    return [
        {"expect_block": [x, y, z, "mrfs:force_field(\\[.*\\])?" if kind == FIELD else "minecraft:air(\\[.*\\])?"]}
        for x, y, z, kind in points
    ]


def scenario(name, items, covers, steps, area=AREA, level=2):
    return {"name": name, "level": level, "for": items, "covers": covers, "steps": steps, "area": list(area)}


def item_slot(slot, item, count=1, at=(0, 0, 0)):
    return {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {item} {count}"], "at": list(at), "expect": "(?i)replaced"}


def capacitor(cap, energy=1000000):
    return [
        {"setblock": [*cap, "mrfs:capacitor"]},
        {"ctl": ["command", f'data merge block {{x}} {{y}} {{z}} {{"mrfs:stored":"{energy}","mrfs:switch_mode":"2","mrfs:switch_value":"1"}}'], "at": list(cap), "expect": "(?i)modified"},
    ]


def linked(cap, at=(0, 0, 0)):
    x, y, z = at
    return [
        {"use": "mrfs:blank_card", "on": list(cap)},
        {"ctl": ["command", "item replace block {x} {y} {z} container.0 from entity @s weapon.mainhand"], "at": list(at)},
    ]


def slotted_setup(module, slots=None, cap=None, at=(0, 0, 0)):
    x, y, z = at
    steps = [{"command": "clear @s"}]
    if cap is None:
        steps += [{"setblock": [x, y, z, PROJECTOR]}, {"setblock": [x, y - 1, z, "minecraft:redstone_block"]}, item_slot(0, "mrfs:infinite_power_card", at=at)]
    else:
        steps += [*capacitor(cap), {"setblock": [x, y, z, PROJECTOR]}, {"setblock": [x, y - 1, z, "minecraft:redstone_block"]}] + linked(cap, at)
    steps.append(item_slot(1, f"mrfs:{module}", at=at))
    for slot, (item, count) in (slots or {}).items():
        steps.append(item_slot(slot, item, count, at))
    return steps + [{"wait": 60}]


def marks(fields, airs):
    return field_at([(*p, FIELD) for p in fields] + [(*p, AIR) for p in airs])


def block_marks(fields, airs, field_regex):
    return [{"expect_block": [*p, field_regex]} for p in fields] + [
        {"expect_block": [*p, "minecraft:air(\\[.*\\])?"]} for p in airs
    ]


def fusion_steps():
    return (
        [{"command": "clear @s"}, *capacitor((0, 0, 8)), {"tp": [0, 1, 12]}, {"setblock": [0, 0, 0, PROJECTOR]}, {"setblock": [0, -1, 0, "minecraft:redstone_block"]}]
        + linked((0, 0, 8))
        + [item_slot(1, "mrfs:module_cube"), item_slot(2, "mrfs:option_field_fusion")]
        + [{"setblock": [6, 0, 0, PROJECTOR]}, {"setblock": [6, -1, 0, "minecraft:redstone_block"]}]
        + linked((0, 0, 8), (6, 0, 0))
        + [
            item_slot(1, "mrfs:module_cube", at=(6, 0, 0)),
            item_slot(2, "mrfs:option_field_fusion", at=(6, 0, 0)),
            {"wait": 60},
        ]
    )


def jammer_steps():
    return (
        [{"build": {"layers": [["B" * 11] * 11] + [[" " * 11] * 11] * 11, "key": {"B": "minecraft:stone"}, "at": [-5, -5, -5]}}]
        + slotted_setup("module_cube")
        + marks(JAM_F, CUBE_A)
        + [*capacitor((8, 0, 8)), {"setblock": [8, 0, 0, PROJECTOR]}, {"setblock": [8, -1, 0, "minecraft:redstone_block"]}]
        + [{"tp": [8, 1, 4]}]
        + linked((8, 0, 8), (8, 0, 0))
        + capacitor((0, 0, 8))
        + [{"tp": [0, 1, 12]}]
        + linked((0, 0, 8), (0, 0, 0))
        + [{"tp": [8, 1, 4]}]
        + [
            item_slot(1, "mrfs:module_cube", at=(8, 0, 0)),
            item_slot(2, "mrfs:option_field_jammer", at=(8, 0, 0)),
            {"wait": 100},
            {"expect_data": [0, 0, 0, "burnt\\D+true"]},
        ]
        + field_at([(*p, AIR) for p in JAM_F])
        + [
            {"ctl": ["command", 'execute positioned {x} {y} {z} if entity @e[type=minecraft:item,distance=..10,nbt={Item:{id:"' + item + '"}}]'], "at": [8, 0, 0], "expect": "(?i)Test passed"}
            for item in ("mrfs:module_cube", "mrfs:option_field_jammer")
        ]
    )


def tube_dome(name, covers):
    return scenario(
        name,
        ["module_tube", "option_dome"],
        [covers],
        slotted_setup("module_tube", {2: DOME, 6: STRENGTH2}) + marks(TUBE_DOME_F, TUBE_DOME_A),
    )


def adv_dome(name, covers):
    return scenario(
        name,
        ["module_advanced_cube", "option_dome"],
        [covers],
        slotted_setup("module_advanced_cube", {2: DOME, 7: F3, 8: F3, 9: F3, 10: F3})
        + marks(ADV_DOME_F, ADV_DOME_A),
    )


DOME = ("mrfs:option_dome", 1)
F2 = ("mrfs:focus_matrix", 2)
F3 = ("mrfs:focus_matrix", 3)
STRENGTH2 = ("mrfs:strength_modulator", 2)
CAMO_RE = "mrfs:force_field_camouflage(\\[.*\\])?"
PLAIN_RE = "mrfs:force_field(\\[.*\\])?"
FOCUS_COVER = "a containment shape and an advanced cube reach exactly the focus count on each side"
WALL_COVER = "draws a plus of surface blocks per layer, S+1 layers at distance D+k"
TUBE_COVER = "draws a hollow tube centred on the projector, half-width D+2, from S behind to S ahead along the facing, open at both ends; dome keeps the facing half"
DIAG_COVER = "draws the filled diagonal band per layer, S+1 layers at distance D+k, bounded by the focus counts"
OPT_COVER = "halves the field shape; accepted by tube, cube, sphere and advanced cube"
CAMO_COVER = "field blocks take the look of the slot 11 block; the block id must be below 4095"
ZAPPER_COVER = "turns the field into a zapper field; accepted by wall, deflector and tube only"
MOOB_COVER = "runs the mob defence pass every 20 ticks while active, 10 damage per hit and 10,000 FE per hit"
DEF_COVER = "runs the defence station pass every 20 ticks while active; refused when the power source is an item card"
FUSION_COVER = "lets two same-source projectors share interior blocks; refused when the power source is an item card"
JAM_COVER = "burns out an overlapping other-source projector's field; refused when the power source is an item card"

CUBE_F = [(4, 0, 0), (0, 4, 0), (0, 0, 4), (4, 4, 4), (-4, 0, 0), (0, -4, 0)]
CUBE_A = [(2, 0, 0), (1, 1, 1), (0, 0, 2), (3, 3, 3), (5, 0, 0)]
CUBE_DOME_F = [(4, 0, 0), (0, 4, 0), (0, 0, 4), (4, 4, 4), (-4, 4, 0), (0, 2, 4)]
CUBE_DOME_A = [(0, -4, 0), (4, -4, 4), (-4, -4, -4), (2, 0, 0), (0, -2, 0)]
SPH_F = [(4, 0, 0), (0, 4, 0), (0, 0, 4), (0, 2, 3), (-4, 0, 0), (0, 0, -4), (2, 2, 3)]
SPH_A = [(0, -4, 0), (2, 0, 0), (1, 1, 1), (0, -2, 0), (5, 0, 0)]
TUBE_F = [(2, 0, 0), (0, 2, -1), (-2, -2, -2), (1, -2, 1)]
TUBE_A = [(0, 0, -1), (0, 0, 2), (3, 0, 0), (0, 0, -3)]
TUBE_DOME_F = [(2, 0, 0), (0, 2, -1), (-2, -2, -2), (-2, 0, -2)]
TUBE_DOME_A = [(1, -2, 1), (2, 0, 1), (0, 0, 2), (0, 0, -1)]
WALL_F = [(2, 0, -2), (0, 2, -2), (-1, 0, -2), (0, 2, -3), (1, 0, -3), (0, 0, -3), (0, 1, -2)]
WALL_A = [(0, -1, -2), (-2, 0, -2), (1, 1, -2), (0, 0, -4), (3, 0, -2)]
WALL_ZAP_F = [(0, 0, -1), (1, 0, -1), (2, 0, -1), (0, 1, -1), (0, 2, -1)]
WALL_ZAP_A = [(3, 0, -1), (1, 1, -1), (-1, 0, -1), (0, 0, -2), (0, -2, -1)]
WR_F = [(0, 0, -1), (1, 0, -1), (2, 0, -1), (-1, 0, -1), (-2, 0, -1), (0, 1, -1), (0, 2, -1), (0, -1, -1), (0, -2, -1)]
WR_A = [(3, 0, -1), (0, 3, -1), (1, 1, -1), (0, 0, -2), (-3, 0, -1)]
ADV_F = [(0, 0, 1), (0, 0, -1)]
ADV_A = [(1, 0, 0), (0, 0, 2), (0, 0, -2)]
ADV_DOME_F = [(3, 0, 0), (0, 3, 0), (3, 3, -1), (-3, 0, -1)]
ADV_DOME_A = [(0, 0, 1), (2, 2, 1), (1, 0, 0), (0, 0, -2)]
CONT_F = [(0, 0, -1), (0, 0, -2), (0, 0, -3)]
CONT_A = [(1, 0, -1), (-1, 0, -2), (0, 0, -4)]
DIAG_F = [(1, 1, -1), (2, 1, -1), (1, 2, -1), (2, 2, -1), (3, 2, -1), (2, 3, -1), (3, 3, -1)]
DIAG_A = [(-1, -1, -1), (1, -1, -1), (-1, 1, -1), (3, 1, -1), (1, 3, -1), (4, 4, -1)]
JAM_F = [(0, 4, 0), (-4, 0, 0), (0, 0, 4), (0, 0, -4), (-4, 4, -4), (0, -4, 0), (-4, -4, 4)]
FUS_F = [(-4, 0, 0), (0, 4, 0), (0, 0, -4), (-4, 4, -4), (10, 0, 0), (6, 4, 0), (6, 0, 4)]
FUS_A = [(3, 0, 0), (3, 1, 1), (1, 0, 0), (-2, 0, 0), (12, 0, 0)]


def zombie_health(save):
    return [{"data": {"entity": "@e[type=minecraft:zombie,limit=1]", "path": "Health"}, "save": save}]


ITEM_SCENARIOS = {
    "forcicium": [
        scenario(
            "forcicium: a fresh stack of forcicium stacks to 64",
            ["forcicium"],
            ["stacks to 64"],
            [
                {"command": "clear @s"},
                {"give": "mrfs:forcicium", "count": 1},
                {"hold": "mrfs:forcicium"},
                {"ctl": ["command", "execute if items entity @s weapon.mainhand mrfs:forcicium[minecraft:max_stack_size=64]"], "expect": "Test passed"},
            ],
            level=3,
        ),
        scenario(
            "forcicium: an extractor in fuel mode burns one forcicium from the inventory",
            ["forcicium"],
            [],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mrfs:extractor[facing=north]"]},
                {"give": "mrfs:forcicium", "count": 1},
                {"insert": [0, 0, 0, "mrfs:forcicium", 1]},
                {"ctl": ["command", 'data merge block {x} {y} {z} {"energy":200000,"mrfs:active":"true","mrfs:ex_cycles":"249"}'], "at": [0, 0, 0], "expect": "(?i)modified"},
                {"wait": 60},
                {"expect_container": [0, 0, 0, "mrfs:forcicium", "==0"]},
            ],
        ),
        scenario(
            "forcicium: one lasts 250 work cycles, so a pair is still whole after a few passes",
            ["forcicium"],
            ["burns as extractor fuel for 250 work cycles"],
            [
                {"setblock": [0, 0, 0, "mrfs:extractor[facing=north]"]},
                {"ctl": ["command", "item replace block {x} {y} {z} container.0 with mrfs:forcicium 2"], "at": [0, 0, 0], "expect": "(?i)replaced"},
                {"ctl": ["command", 'data merge block {x} {y} {z} {"energy":200000,"mrfs:active":"true","mrfs:ex_cycles":"200"}'], "at": [0, 0, 0], "expect": "(?i)modified"},
                {"wait": 150},
                {"expect_container": [0, 0, 0, "mrfs:forcicium", "==2"]},
                {"data": [0, 0, 0, "mrfs:ex_cycles"], "save": "c"},
                {"expect_value": "$c >= 201 && $c <= 249"},
            ],
        ),
    ],
    "forcicium_cell": [
        scenario(
            "forcicium_cell: switched on, it takes forcicium from the inventory; switched off, it stops",
            ["forcicium_cell"],
            ["right-click toggles filling; while on, it pulls one forcicium per tick from the player's inventory until full"],
            [
                {"command": "clear @s"},
                {"give": "mrfs:forcicium_cell", "count": 1},
                {"give": "mrfs:forcicium", "count": 10},
                {"hold": "mrfs:forcicium_cell"},
                {"use_item": 0.5},
                {"wait": 60},
                {"expect_item": ["mrfs:forcicium", "==0"]},
                {"use_item": 0.5},
                {"give": "mrfs:forcicium", "count": 5},
                {"wait": 60},
                {"expect_item": ["mrfs:forcicium", "==5"]},
            ],
            level=3,
        ),
    ],
    "infinite_power_card": [
        scenario(
            "infinite_power_card: a projector with only this card in its slot draws a cube shell",
            ["module_cube", "infinite_power_card"],
            [],
            projector_setup("module_cube") + field_at([(4, 0, 0, FIELD), (2, 0, 0, AIR)]),
        ),
    ],
    "power_link_card": [
        scenario(
            "power_link_card: a blank card used on a capacitor becomes a power link card",
            ["power_link_card"],
            [],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mrfs:capacitor"]},
                {"give": "mrfs:blank_card", "count": 1},
                {"use": "mrfs:blank_card", "on": [0, 0, 0]},
                {"expect_item": ["mrfs:power_link_card", "==1"]},
            ],
        ),
    ],
    "option_zapper": [
        scenario(
            "option_zapper: a zombie beside a wall field with the zapper loses health",
            ["module_wall", "option_zapper"],
            [ZAPPER_COVER],
            slotted_setup("module_wall", {2: ("mrfs:option_zapper", 1), 7: F2, 9: F2})
            + marks(WALL_ZAP_F, WALL_ZAP_A)
            + [{"command": "time set midnight"}, {"command": "difficulty easy"}, {"ctl": ["command", "execute positioned {x} {y} {z} run summon minecraft:zombie ~1.5 ~ ~-1.3 {NoAI:1b,Health:200f,attributes:[{id:\"minecraft:max_health\",base:200d}]}"], "at": [0, 0, 0], "expect": "(?i)summoned"}]
            + zombie_health("h0")
            + [{"wait": 60}]
            + zombie_health("h1")
            + [{"expect_value": "$h1 < $h0"}],
        ),
        scenario(
            "option_zapper: refused by a cube, which ejects it from its slot",
            ["module_cube", "option_zapper"],
            [ZAPPER_COVER],
            [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-14 ~-5 ~-14 ~18 ~12 ~18 minecraft:air"], "at": [0, 0, 0], "expect": "(?i)filled"}, {"wait": 20}]
            + slotted_setup("module_cube", {2: ("mrfs:option_zapper", 1)})
            + marks(CUBE_F, CUBE_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_zapper", "==0"]}],
        ),
        scenario(
            "option_zapper: accepted by a tube and kept in its slot",
            ["module_tube", "option_zapper"],
            [ZAPPER_COVER],
            slotted_setup("module_tube", {2: ("mrfs:option_zapper", 1), 6: STRENGTH2})
            + marks(TUBE_F, TUBE_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_zapper", "==1"]}],
        ),
    ],
    "option_subwater": [
        scenario(
            "option_subwater: a wall field replaces water on its shell",
            ["module_wall", "option_subwater"],
            ["clears replaceable blocks inside the field"],
            [{"setblock": [0, 0, -1, "minecraft:water"]}, {"setblock": [0, 0, -2, "minecraft:water"]}]
            + projector_setup("module_wall", ("option_subwater",))
            + field_at([(0, 0, -1, FIELD)])
            + [{"expect_block": [0, 0, -2, "minecraft:water(\\[.*\\])?"]}],
            level=3,
        ),
    ],
    "option_cutter": [
        scenario(
            "option_cutter: a wall field breaks a plain cobblestone block and its drop stays",
            ["module_wall", "option_cutter"],
            ["breaks ordinary blocks under the field, drops go to a neighbouring inventory else at the projector; no drop is lost"],
            [{"setblock": [0, 0, -1, "minecraft:cobblestone"]}, {"setblock": [1, 0, 0, "minecraft:chest"]}]
            + projector_setup("module_wall", ("option_cutter",))
            + field_at([(0, 0, -1, FIELD)])
            + [{"expect_container": [1, 0, 0, "minecraft:cobblestone", ">=1"]}],
            level=3,
        ),
    ],
    "option_moob_ex": [
        scenario(
            "option_moob_ex: a zombie inside a cube field loses 10 health per pass and the capacitor pays 10,000 FE",
            ["module_cube", "option_moob_ex"],
            [MOOB_COVER],
            slotted_setup("module_cube", {2: ("mrfs:option_moob_ex", 1)}, cap=(-2, 0, -2))
            + marks(CUBE_F, CUBE_A)
            + [{"data": [-2, 0, -2, "mrfs:stored"], "save": "e0"}]
            + [{"command": "difficulty easy"}, {"summon": "minecraft:zombie", "at": [2, 0, 0], "nbt": "{NoAI:1b,Health:100f,attributes:[{id:\"minecraft:armor\",base:0d},{id:\"minecraft:max_health\",base:100d}]}"}, {"command": "effect give @e[type=minecraft:zombie,limit=1] minecraft:fire_resistance 60 0 true"}]
            + zombie_health("h0")
            + [{"wait": 20}]
            + zombie_health("h1")
            + [{"data": [-2, 0, -2, "mrfs:stored"], "save": "e1"}, {"expect_value": "$h0 - $h1 >= 10 && ($h0 - $h1) % 10 == 0"}, {"expect_value": "$e0 - $e1 >= 10000"}],
        ),
    ],
    "option_defence_station": [
        scenario(
            "option_defence_station: refused when the power source is an item card, so the option is ejected",
            ["module_cube", "option_defence_station"],
            [DEF_COVER],
            slotted_setup("module_cube", {2: ("mrfs:option_defence_station", 1)})
            + marks(CUBE_F, CUBE_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_defence_station", "==0"]}],
        ),
        scenario(
            "option_defence_station: with a capacitor power source the option stays in its slot",
            ["module_cube", "option_defence_station"],
            [DEF_COVER],
            [{"build": {"layers": [[" " * 11] * 11] * 11, "at": [-5, -4, -5]}}]
            + [{"setblock": [-2, 0, -5, "minecraft:stone"]}, {"tp": [-2, 1, -5]}]
            + slotted_setup("module_cube", {2: ("mrfs:option_defence_station", 1)}, cap=(-2, 0, -2))
            + marks(CUBE_F, CUBE_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_defence_station", "==1"]}],
        ),
    ],
    "module_advanced_cube": [
        adv_dome("module_advanced_cube: with a dome option the half behind the projector is left out", "dome keeps the half on the facing side"),
    ],
    "focus_matrix": [
        scenario(
            "focus_matrix: an advanced cube with no focus draws a one-wide column from one behind to one ahead of the projector",
            ["focus_matrix", "module_advanced_cube"],
            [FOCUS_COVER],
            slotted_setup("module_advanced_cube") + marks(ADV_F, ADV_A),
        ),
        scenario(
            "focus_matrix: a containment shape with no focus draws a one-wide column from one to three out from the projector",
            ["focus_matrix", "module_containment"],
            [FOCUS_COVER],
            [{"tp": [8, 1, 5]}] + slotted_setup("module_containment", {6: ("mrfs:strength_modulator", 1)}) + marks(CONT_F, CONT_A),
        ),
    ],
    "module_wall": [
        scenario(
            "module_wall: a plus of surface blocks at distance 2 with one extra layer, focus 2 up, 1 left, 2 right",
            ["module_wall"],
            [WALL_COVER],
            [{"setblock": [0, -1, -2, "minecraft:air"]}]
            + slotted_setup(
                "module_wall",
                {5: ("mrfs:distance_modulator", 1), 6: ("mrfs:strength_modulator", 1), 7: F2, 9: F2, 10: ("mrfs:focus_matrix", 1)},
            )
            + marks(WALL_F, WALL_A),
        ),
    ],
    "module_tube": [
        scenario(
            "module_tube: a hollow tube of half-width 2 with layers two behind to two ahead of the projector and an empty bore",
            ["module_tube"],
            [TUBE_COVER],
            slotted_setup("module_tube", {6: STRENGTH2}) + marks(TUBE_F, TUBE_A),
        ),
        tube_dome("module_tube: with dome the half behind the projector is left out", TUBE_COVER),
    ],
    "module_diagonal_wall": [
        scenario(
            "module_diagonal_wall: a filled diagonal band at distance 1, bounded by focus 3 up and 3 right",
            ["module_diagonal_wall"],
            [DIAG_COVER],
            [{"setblock": [-1, -1, -1, "minecraft:air"]}, {"setblock": [1, -1, -1, "minecraft:air"]}]
            + slotted_setup("module_diagonal_wall", {7: F3, 9: F3}) + marks(DIAG_F, DIAG_A),
        ),
    ],
    "option_dome": [
        scenario(
            "option_dome: a cube keeps only its upper half",
            ["module_cube", "option_dome"],
            [OPT_COVER],
            slotted_setup("module_cube", {2: DOME}) + marks(CUBE_DOME_F, CUBE_DOME_A),
        ),
        scenario(
            "option_dome: a sphere keeps only its upper half",
            ["module_sphere", "option_dome"],
            [OPT_COVER],
            slotted_setup("module_sphere", {2: DOME}) + marks(SPH_F, SPH_A),
        ),
        tube_dome("option_dome: a tube keeps only its upper half", OPT_COVER),
        adv_dome("option_dome: an advanced cube keeps the half on the facing side", OPT_COVER),
        scenario(
            "option_dome: refused by a wall, which keeps its lower arm and ejects the option",
            ["module_wall", "option_dome"],
            [OPT_COVER],
            [{"setblock": [0, -1, -1, "minecraft:air"]}]
            + slotted_setup("module_wall", {2: DOME, 7: F2, 8: F2, 9: F2, 10: F2})
            + marks(WR_F, WR_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_dome", "==0"]}],
        ),
    ],
    "force_field": [
        scenario(
            "force field: camouflaged field takes the look of its camouflage block and has a block entity",
            ["force_field"],
            ["camouflaged field takes the look of its camouflage block and is the only kind with a block entity"],
            slotted_setup("module_cube", {2: ("mrfs:option_camouflage", 1), 11: ("minecraft:stone", 1)})
            + [{"expect_data": [4, 0, 0, "Camo\\D+stone"]}],
            level=1,
        ),
        scenario(
            "force field: a player with an access card walks through for 1 damage",
            ["force_field"],
            ["an authorized player takes 1 damage with a chat warning and passes"],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mrfs:projector"]},
                {"setblock": [0, -1, 0, "minecraft:redstone_block"]},
                {"setblock": [2, 0, -2, "mrfs:security_station"]},
                {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:id":"5","mffs_owner":"\\"1\\""}'], "at": [2, 0, -2], "expect": "(?i)modified|replaced"},
                {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:access":"3"}'], "at": [0, 0, 0], "expect": "(?i)modified|replaced"},
                {"ctl": ["command", "item replace block {x} {y} {z} container.0 with mrfs:infinite_power_card"], "at": [0, 0, 0], "expect": "(?i)modified|replaced"},
                {"ctl": ["command", 'item replace block {x} {y} {z} container.12 with mrfs:security_link_card[custom_data={mffs_card:"link",mffs_link:"5",mffs_rights:"0"}]'], "at": [0, 0, 0], "expect": "(?i)modified|replaced"},
                {"ctl": ["command", "item replace block {x} {y} {z} container.1 with mrfs:module_cube"], "at": [0, 0, 0], "expect": "(?i)modified|replaced"},
                {"wait": 60},
                {"expect_block": [0, 0, 4, "mrfs:force_field(\\[.*\\])?"]},
                {"command": "gamemode survival @s"},
                {"command": "effect give @s minecraft:health_boost 1000 49"},
                {"command": "effect give @s minecraft:instant_health 1 10"},
                {"command": 'give @s mrfs:access_card[custom_data={mffs_card:"access",mffs_link:"5",mffs_validity:"100000",mffs_rights:"1"}] 1'},
                {"wait": 5},
                {"ctl": ["command", "tp @s {x}.5 {y} {z}.5 0 0"], "at": [0, 0, 2], "expect": "(?i)teleported"},
                {"wait": 10},
                {"key": "w", "seconds": 2},
                {"wait": 5},
                {"expect_message": "access granted"},
                {"ctl": ["command", "execute positioned {x} {y} {z} if entity @s[dx=0,dy=1,dz=10]"], "at": [0, 0, 5], "expect": "Test passed"},
            ],
            level=3,
        ),
    ],
    "option_camouflage": [
        scenario(
            "option_camouflage: field blocks take the look of a stone block in slot 11",
            ["module_cube", "option_camouflage"],
            [CAMO_COVER],
            [{"build": {"layers": [[" " * 11] * 11] * 11, "at": [-5, -5, -5]}}]
            + slotted_setup("module_cube", {2: ("mrfs:option_camouflage", 1), 11: ("minecraft:stone", 1)})
            + [{"wait": 100}]
            + block_marks(CUBE_F, CUBE_A, CAMO_RE)
            + [{"expect_data": [4, 0, 0, "stone"]}],
        ),
        scenario(
            "option_camouflage: with a non-solid block in slot 11 the field stays plain",
            ["module_cube", "option_camouflage"],
            [CAMO_COVER],
            slotted_setup("module_cube", {11: ("minecraft:poppy", 1)}) + block_marks(CUBE_F, CUBE_A, PLAIN_RE),
        ),
    ],
    "option_field_fusion": [
        scenario(
            "option_field_fusion: two same-source projectors share interior blocks, a shared inside cell is air",
            ["module_cube", "option_field_fusion"],
            [FUSION_COVER],
            fusion_steps() + marks(FUS_F, FUS_A),
        ),
        scenario(
            "option_field_fusion: refused when the power source is an item card",
            ["module_cube", "option_field_fusion"],
            [FUSION_COVER],
            slotted_setup("module_cube", {2: ("mrfs:option_field_fusion", 1)})
            + marks(CUBE_F, CUBE_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_field_fusion", "==0"]}],
        ),
    ],
    "option_field_jammer": [
        scenario(
            "option_field_jammer: a projector on another source burns out, its field goes and its items fall",
            ["module_cube", "option_field_jammer"],
            [JAM_COVER],
            jammer_steps(),
        ),
        scenario(
            "option_field_jammer: refused when the power source is an item card, so the option is ejected",
            ["module_cube", "option_field_jammer"],
            [JAM_COVER],
            slotted_setup("module_cube", {2: ("mrfs:option_field_jammer", 1)})
            + marks(CUBE_F, CUBE_A)
            + [{"expect_container": [0, 0, 0, "mrfs:option_field_jammer", "==0"]}],
        ),
    ],
    "distance_modulator": [
        scenario(
            "distance_modulator: a fresh stack stacks to 64; with one in a cube projector the shell moves out by one",
            ["module_cube", "distance_modulator"],
            ["stacks to 64 and raises distance by one per item for the shapes that support it"],
            [
                {"command": "clear @s"},
                {"give": "mrfs:distance_modulator", "count": 1},
                {"hold": "mrfs:distance_modulator"},
                {"ctl": ["command", "execute if items entity @s weapon.mainhand mrfs:distance_modulator[minecraft:max_stack_size=64]"], "expect": "Test passed"},
            ]
            + slotted_setup("module_cube", {5: ("mrfs:distance_modulator", 1)})
            + field_at([(5, 0, 0, FIELD), (4, 0, 0, AIR)]),
        ),
    ],
    "multitool": [
        scenario(
            "multitool: Shift plus right-click in the air cycles the tool mode and keeps its stored FE",
            ["multitool"],
            ["Shift plus right-click cycles the tool mode and keeps its charge"],
            [
                {"command": "clear @s"},
                {"command": 'give @s mrfs:multitool[minecraft:custom_data={mffs_fe:"500000"}]'},
                {"hold": "mrfs:multitool"},
                {"key": "shift", "action": "down"},
                {"use_item": 0.5},
                {"key": "shift", "action": "up"},
                {"wait": 5},
                {"ctl": ["command", "execute if items entity @s weapon.mainhand mrfs:multitool[minecraft:custom_data~{mffs_mode:1,mffs_fe:500000}]"], "expect": "Test passed"},
            ],
            level=3,
        ),
    ],
    "wrench": [
        scenario(
            "wrench: a running projector is neither rotated nor picked up by the wrench",
            ["module_cube", "wrench"],
            ["a running projector, security station or defence station refuses rotate and pick-up"],
            projector_setup("module_cube")
            + [
                {"command": 'give @s mrfs:wrench[minecraft:custom_data={mffs_fe:"5000"}]'},
                {"hold": "mrfs:wrench"},
                {"use": "mrfs:wrench", "on": [0, 0, 0], "face": "up"},
                {"wait": 5},
                {"expect_block": [0, 0, 0, "mrfs:projector\\[facing=north\\]"]},
                {"key": "shift", "action": "down"},
                {"use": "mrfs:wrench", "on": [0, 0, 0], "face": "up"},
                {"wait": 5},
                {"key": "shift", "action": "up"},
                {"expect_block": [0, 0, 0, "mrfs:projector\\[facing=north\\]"]},
            ]
            + field_at([(4, 0, 0, FIELD)]),
            level=3,
        ),
    ],
}

EXTRA = {
    "access_card": [
        scenario(
            "access_card: a card with 1 minute left becomes a blank card after 1200 ticks",
            ["access_card"],
            ["validity counts down one minute per 1200 ticks and the card expires at zero"],
            [
                {"command": "clear @s"},
                {"command": "give @s mrfs:access_card[minecraft:custom_data={mffs_card:\"access\",mffs_validity:\"1\"}]"},
                {"hold": "mrfs:access_card"},
                {"wait": 1500},
                {"ctl": ["command", "execute if items entity @s weapon.mainhand mrfs:blank_card"], "expect": "Test passed"},
            ],
            level=3,
        ),
        scenario(
            "access_card: a card with 5 minutes left is still an access card after 1500 ticks",
            ["access_card"],
            ["validity counts down one minute per 1200 ticks and the card expires at zero"],
            [
                {"command": "clear @s"},
                {"command": "give @s mrfs:access_card[minecraft:custom_data={mffs_card:\"access\",mffs_validity:\"5\"}]"},
                {"hold": "mrfs:access_card"},
                {"wait": 1500},
                {"ctl": ["command", "execute if items entity @s weapon.mainhand mrfs:access_card"], "expect": "Test passed"},
            ],
            level=3,
        ),
    ],
    "debugger": [
        scenario(
            "debugger: used on a capacitor, it reports the machine in chat",
            ["debugger"],
            ["reports the state of a machine in chat only, with no stdout output"],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mrfs:capacitor"]},
                {"give": "mrfs:debugger", "count": 1},
                {"hold": "mrfs:debugger"},
                {"use": "mrfs:debugger", "on": [0, 0, 0], "face": "up"},
                {"wait": 20},
                {"expect_message": "(?i)capacitor"},
            ],
            level=3,
        ),
    ],
    "module_diagonal_wall": [
        scenario(
            "module_diagonal_wall: with zero focus on every side the projector builds nothing",
            ["module_diagonal_wall"],
            ["zero focus on every side builds nothing"],
            projector_setup("module_diagonal_wall")
            + field_at([(0, 0, -1, AIR), (0, 0, -2, AIR), (0, 0, -3, AIR), (2, 0, -1, AIR), (0, 1, -1, AIR)]),
        ),
    ],
    "infinite_power_card": [
        scenario(
            "infinite_power_card: has no crafting recipe",
            ["infinite_power_card"],
            ["creative tab and NEI list only, with no crafting recipe"],
            [
                {"command": "clear @s"},
                {"ctl": ["command", "recipe give @s mrfs:infinite_power_card"], "expect": "Can't find element"},
            ],
            level=3,
        ),
    ],
}

for _name, _entries in EXTRA.items():
    ITEM_SCENARIOS.setdefault(_name, []).extend(_entries)

for _name, _entries in ITEM_SCENARIOS.items():
    if _name.startswith("option_"):
        for _entry in _entries:
            _entry["level"] = 3
