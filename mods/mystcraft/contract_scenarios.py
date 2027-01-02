STONE = "minecraft:stone"
ITEM = '{Item:{id:"minecraft:stone",count:1}}'
LIGHT_CHECK = 'execute positioned {x} {y} {z} if predicate {type:"minecraft:location_check",predicate:{light:{light:{min:15,max:15}}}}'
FELL_CHECK = "execute positioned ~ ~-0.5 ~ if entity @e[type=minecraft:item,dx=1,dy=1.2,dz=1]"
ON_SOLID_CHECK = "execute positioned ~ ~0.5 ~ if entity @e[type=minecraft:item,dx=1,dy=1.2,dz=1]"
NOT_ON_TOP_CHECK = "execute positioned ~ ~0.5 ~ unless entity @e[type=minecraft:item,dx=1,dy=1.2,dz=1]"
REST_ON_PLATE_CHECK = "execute positioned ~ ~0.35 ~ if entity @e[type=minecraft:item,dx=1,dy=0.05,dz=1]"
TINT_REGION = [0.6, 0.55, 0.95, 0.95]


def scenario(name, level, covers, steps, partial=None):
    out = {"name": name, "level": level, "covers": covers, "steps": steps}
    if partial:
        out["partial"] = partial
    return out


def held(item):
    return [
        {"command": "clear @s"},
        {"command": f"give @s {item}"},
        {"hold": item},
        {"wait": 40},
        {"ctl": ["command", f"execute if items entity @s weapon.mainhand {item}"], "expect": "Test passed"},
    ]


def lit_cell(block):
    sealed = [[0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]]
    return [{"setblock": [*p, STONE]} for p in sealed] + [{"setblock": [0, 0, 0, block]}, {"wait": 5}]


def light_scenario(block, name):
    return scenario(
        f"{name}: lights its own cell to light 15 in a sealed spot",
        1,
        ["light 255"],
        lit_cell(block) + [{"ctl": ["command", LIGHT_CHECK], "at": [0, 0, 0], "expect": "Test passed"}],
    )


def drop_on(block, name, level, covers, check, guard, floor=True, partial=None):
    steps = ([{"setblock": [0, -1, 0, STONE]}] if floor else [])
    steps += [
        {"setblock": [0, 0, 0, block]},
        {"expect_block": [0, 0, 0, guard]},
        {"summon": "minecraft:item", "at": [0, 2, 0], "nbt": ITEM},
        {"wait": 60},
        {"ctl": ["command", check], "at": [0, 0, 0], "expect": "Test passed"},
    ]
    return scenario(name, level, covers, steps, partial)


def tint_scenario(name, damage, mean, photo):
    return scenario(
        name,
        2,
        ["tinted dark grey for meta 0 and white for other metas"] if damage == 0 else [],
        [
            {"command": "clear @s"},
            {"command": f"give @s mystcraft:liquid[minecraft:damage={damage}]"},
            {"hold": f"mystcraft:liquid[minecraft:damage={damage}]"},
            {"wait": 40},
            {"photo": photo},
            {"expect_photo": {"name": photo, "region": TINT_REGION, "min_colors": 3, "mean": mean}},
        ],
        partial="the region and mean ranges are untuned guesses for the held item's render; calibrate from a real photo",
    )


SCENARIOS = {
    "lavaflow": [light_scenario("mystcraft:lavaflow[level=0]", "flowing myst lava")],
    "lavastill": [light_scenario("mystcraft:lavastill", "still myst lava")],
    "volcanocontroller": [
        light_scenario("mystcraft:volcanocontroller", "volcano controller"),
        scenario(
            "volcano controller: on a random tick it raises lava above it",
            4,
            ["on a random tick, runs its tile entity's pipe update and effects"],
            [
                {"command": "gamerule randomTickSpeed 100"},
                {"setblock": [0, 0, 0, "mystcraft:volcanocontroller"]},
                {"wait": 100},
                {"ctl": ["command", "execute positioned ~ ~1 ~ if block ~ ~ ~ mystcraft:lavaflow"], "at": [0, 0, 0], "expect": "Test passed"},
                {"command": "gamerule randomTickSpeed 3"},
            ],
            partial="the pipe is built from world height 0 upward; a relative placement may not reach the random-tick pipe update, so this may fail until a bottom-of-world build exists. Hardness is not checked: the break step reports no time.",
        ),
    ],
    "agebook": [
        scenario(
            "agebook: a bound book moves its holder into the bound age on use",
            4,
            ["travelling with it moves the holder into the bound age"],
            [
                {"command": "clear @s"},
                {"command": "give @s mystcraft:agebook[minecraft:custom_data={mystcraft_age:0}]"},
                {"hold": "mystcraft:agebook"},
                {"wait": 40},
                {"use_item": 1},
                {"wait": 60},
                {"ctl": ["command", 'execute if entity @s[nbt={Dimension:"mystcraft:age_0"}]'], "expect": "Test passed"},
            ],
        )
    ],
    "liquid": [
        scenario(
            "liquid: the item is held and can be used",
            2,
            [],
            held("mystcraft:liquid"),
        ),
        tint_scenario("liquid: meta 0 renders dark grey", 0, {"r": [30, 110], "g": [30, 110], "b": [30, 110]}, "liquid_meta0"),
        tint_scenario("liquid: other metas render white", 1, {"r": [200, 255], "g": [200, 255], "b": [200, 255]}, "liquid_meta1"),
    ],
    "vial": [
        scenario(
            "vial: the item is held and can be used",
            2,
            [],
            held("mystcraft:vial"),
        ),
        scenario(
            "vial: renders as a glass vial with its liquid level",
            2,
            ["renders as a glass vial with its liquid level"],
            [
                {"command": "clear @s"},
                {"command": "give @s mystcraft:vial"},
                {"hold": "mystcraft:vial"},
                {"wait": 40},
                {"photo": "vial_held"},
                {"expect_photo": {"name": "vial_held", "region": TINT_REGION, "min_colors": 3}},
            ],
            partial="only that several colours show (glass and liquid); the liquid level is not measured. The region is an untuned guess.",
        ),
    ],
    "bookstand": [
        scenario(
            "bookstand: placed turned to face the placer in eight steps of 45 degrees",
            1,
            ["turns to face the placer in eight steps (45 degree increments)"],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, STONE]},
                {"tp": [0, 1, 2]},
                {"command": "give @s mystcraft:bookstand"},
                {"hold": "mystcraft:bookstand"},
                {"look": [180, 45]},
                {"wait": 10},
                {"use_item": True},
                {"wait": 10},
                {"expect_block": [0, 1, 0, "mystcraft:bookstand\\[rotation=[0-7]\\]"]},
            ],
            partial="a real placement by the player at yaw 180 onto the stone top; the stored value is checked as one of eight steps, not the exact step for that yaw",
        )
    ],
    "linkportal": [
        drop_on(
            "mystcraft:linkportal",
            "linkportal: no collision, an item falls through it to the floor",
            1,
            ["has no collision box of its own; its visible box grows toward neighbouring portal blocks"],
            FELL_CHECK,
            "mystcraft:linkportal",
            partial="needs a valid frame to keep the block; without one the portal collapses and the guard fails",
        ),
        drop_on(
            STONE,
            "collision control: a solid stone block holds the same item on top",
            1,
            [],
            ON_SOLID_CHECK,
            STONE,
            floor=False,
        ),
    ],
    "starfissure": [
        scenario(
            "starfissure: no collision, an item is not held on top of it",
            1,
            ["no collision box and no visible outline"],
            [
                {"setblock": [0, -1, 0, STONE]},
                {"setblock": [0, 0, 0, "mystcraft:starfissure"]},
                {"expect_block": [0, 0, 0, "mystcraft:starfissure"]},
                {"summon": "minecraft:item", "at": [0, 2, 0], "nbt": ITEM},
                {"wait": 60},
                {"ctl": ["command", NOT_ON_TOP_CHECK], "at": [0, 0, 0], "expect": "Test passed"},
            ],
            partial="passes whether the item falls through or the fissure moves it away; the structure is unknown so the guard may fail until a fissure can be built",
        )
    ],
    "receptacle": [
        drop_on(
            "mystcraft:receptacle",
            "receptacle: an item dropped on the plate rests at y + 0.375",
            1,
            ["its plate is 6/16 thick on the attached face"],
            REST_ON_PLATE_CHECK,
            "mystcraft:receptacle",
            floor=False,
            partial="the receptacle may need a crystal behind it to stay placed; the guard fails if it pops",
        )
    ],
    "linkbook": [
        scenario(
            "linkbook: a linked book sends its holder to the recorded place and leaves a book behind",
            4,
            ["using a linked book moves the holder to the recorded place and drops a linking entity"],
            [
                {"command": "clear @s"},
                {"command": 'give @s mystcraft:linkbook[minecraft:custom_data={mystcraft_link:{dimension:"minecraft:overworld",name:"Test",pos:[5.5d,1d,0.5d],yaw:0f,generate_platform:0b,intra_linking:0b,disarm:0b,maintain_momentum:0b,op_tp:0b}}]'},
                {"hold": "mystcraft:linkbook"},
                {"wait": 40},
                {"use_item": 1},
                {"wait": 40},
                {"click_at": [0.5, 0.5], "size": [1280, 720]},
                {"wait": 40},
                {"ctl": ["command", "execute positioned ~5.5 ~1 ~0.5 if entity @s[distance=..1.5]"], "at": [0, 0, 0], "expect": "Test passed"},
                {"ctl": ["command", 'execute positioned ~ ~1 ~ if entity @e[type=minecraft:item,distance=..4,nbt={Item:{id:"mystcraft:linkbook"}}]'], "at": [0, 0, 0], "expect": "Test passed"},
            ],
            partial="the destination is taken as the scenario origin offset; the panel click position and size are guesses, and a dropped book with a link entity may not match the item id. Expected to fail until the link screen panel exists.",
        )
    ],
    "unstable": [
        scenario(
            "unstable: placed as its kind, it keeps that kind",
            1,
            ["places as the decay block it stands for"],
            [
                {"setblock": [0, 0, 0, "mystcraft:unstable[kind=white]"]},
                {"wait": 5},
                {"expect_block": [0, 0, 0, "mystcraft:unstable\\[kind=white\\]"]},
            ],
            partial="the kind property name is assumed to be kind",
        ),
        scenario(
            "unstable: breaking it drops an unstable item",
            4,
            ["a player breaking it triggers the handler"],
            [
                {"setblock": [0, 0, 0, "mystcraft:unstable[kind=black]"]},
                {"wait": 5},
                {"break": [0, 0, 0]},
                {"wait": 20},
                {"ctl": ["command", 'execute positioned ~ ~ ~ if entity @e[type=minecraft:item,distance=..3,nbt={Item:{id:"mystcraft:unstable"}}]'], "at": [0, 0, 0], "expect": "Test passed"},
            ],
            partial="the drop's item id is assumed to be the block id; the lang-key name is not checked",
        ),
        scenario(
            "unstable: a neighbour is eaten on random ticks",
            3,
            [],
            [
                {"command": "gamerule randomTickSpeed 100"},
                {"setblock": [1, 0, 0, STONE]},
                {"setblock": [0, 0, 0, "mystcraft:unstable[kind=black]"]},
                {"wait": 100},
                {"ctl": ["command", "execute positioned ~1 ~ ~ if block ~ ~ ~ minecraft:air"], "at": [0, 0, 0], "expect": "Test passed"},
                {"command": "gamerule randomTickSpeed 3"},
            ],
            partial="eaten is assumed to mean the neighbour becomes air; the decay type's spread is not read",
        ),
    ],
    "notebook": [
        scenario(
            "notebook: a notebook holds the pages put into it",
            3,
            ["stores pages in its inventory"],
            [
                {"command": "clear @s"},
                {"command": "give @s mystcraft:notebook"},
                {"command": 'give @s mystcraft:page[minecraft:custom_data={mystcraft_symbol:"nature"}] 1'},
                {"wait": 5},
                {"hold": "mystcraft:notebook"},
                {"use_item": 1},
                {"wait": 20},
                {"click_slot": 64, "shift": True},
                {"wait": 5},
                {"ctl": ["close"]},
                {"wait": 3},
                {"ctl": ["command", 'execute if items entity @s weapon.mainhand mystcraft:notebook[minecraft:custom_data~{mystcraft_pages:[{mystcraft_symbol:"nature"}]}]'], "expect": "Test passed"},
                {"ctl": ["command", 'execute unless items entity @s inventory.* mystcraft:page[minecraft:custom_data~{mystcraft_symbol:"nature"}]'], "expect": "Test passed"},
            ],
            partial="the page's player-inventory slot (64, first hotbar slot after the notebook's 36 page slots) and the entry key mystcraft_symbol are assumed; the notebook menu is not built yet, so this fails until it is",
        )
    ],
}
