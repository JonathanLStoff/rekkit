STONE = "minecraft:stone"
CRYSTAL = "mystcraft:crystal"
PORTAL = "mystcraft:linkportal"
RECEPTACLE = "mystcraft:receptacle[facing=west]"
LINK = 'mystcraft:linkbook[minecraft:custom_data={mystcraft_link:{dimension:"minecraft:overworld",name:"Test",pos:[5.5d,1d,0.5d],yaw:0f,generate_platform:0b,intra_linking:0b,disarm:0b,maintain_momentum:0b,op_tp:0b}}]'
TEST_PASSED = "Test passed"
SOLID_CHECK = "execute positioned ~ ~-1 ~ unless block ~ ~ ~ minecraft:air"
NOT_LAVA_CHECK = "execute unless block ~ ~ ~ minecraft:lava"
NOT_VOID_CHECK = "execute if entity @s[y=-40,dy=400]"
ALIVE_CHECK = "execute unless entity @s[nbt={Health:0.0f}]"


def scenario(name, level, covers, steps, partial=None, area=None):
    out = {"name": name, "level": level, "covers": covers, "steps": steps}
    if area:
        out["area"] = area
    if partial:
        out["partial"] = partial
    return out


def ctl_check(command, at=None):
    step = {"ctl": ["command", command], "expect": TEST_PASSED}
    if at:
        step["at"] = at
    return step


def page_list(*symbols):
    return ",".join('{mystcraft_symbol:"%s"}' % s for s in symbols)


def notebook(*symbols):
    return f"mystcraft:notebook[minecraft:custom_data={{mystcraft_pages:[{page_list(*symbols)}]}}]"


def notebook_check(*symbols):
    return f"mystcraft:notebook[minecraft:custom_data~{{mystcraft_pages:[{page_list(*symbols)}]}}]"


THREE = ("nature", "terrain_gen_void", "caves")
TWO = ("terrain_gen_void", "caves")


def open_notebook(item, hold_id):
    return [
        {"command": "clear @s"},
        {"command": f"give @s {item}"},
        {"wait": 5},
        {"hold": hold_id},
        {"use_item": 1},
        {"wait": 20},
    ]


def notebook_scenarios():
    return [
        scenario(
            "notebook: opening and closing with no click keeps all three pages inside",
            3,
            [],
            open_notebook(notebook(*THREE), "mystcraft:notebook")
            + [
                {"ctl": ["close"]},
                {"wait": 3},
                ctl_check("execute unless items entity @s inventory.* mystcraft:page"),
                ctl_check(f"execute if items entity @s weapon.mainhand {notebook_check(*THREE)}"),
            ],
            partial="the notebook menu is unbuilt until the notebook GUI exists; the list key mystcraft_pages is this contract's choice",
        ),
        scenario(
            "notebook: a shift click takes one page out, leaving two inside",
            3,
            [],
            open_notebook(notebook(*THREE), "mystcraft:notebook")
            + [
                {"click_slot": 0, "shift": True},
                {"wait": 5},
                {"ctl": ["close"]},
                {"wait": 3},
                ctl_check('execute if items entity @s inventory.* mystcraft:page[minecraft:custom_data~{mystcraft_symbol:"nature"}]'),
                ctl_check(f"execute if items entity @s weapon.mainhand {notebook_check(*TWO)}"),
                ctl_check(f'execute unless items entity @s weapon.mainhand {notebook_check("nature")}'),
            ],
            partial="assumes the first page is in container slot 0 and is the nature page; the notebook GUI is not built yet",
        ),
        scenario(
            "notebook: a shift click puts a loose page in, leaving four inside",
            3,
            [],
            [
                {"command": "clear @s"},
                {"command": f"give @s {notebook(*TWO)}"},
                {"command": 'give @s mystcraft:page[minecraft:custom_data={mystcraft_symbol:"nature"}] 1'},
                {"wait": 5},
                {"hold": "mystcraft:notebook"},
                {"use_item": 1},
                {"wait": 20},
                {"click_slot": 64, "shift": True},
                {"wait": 5},
                {"ctl": ["close"]},
                {"wait": 3},
                ctl_check("execute unless items entity @s inventory.* mystcraft:page"),
                ctl_check(f"execute if items entity @s weapon.mainhand {notebook_check(*THREE)}"),
            ],
            partial="the player slot 64 is assumed as in the existing notebook scenario",
        ),
        scenario(
            "notebook: swapping hotbar slots while one is open leaves both lists unchanged",
            3,
            [],
            [
                {"command": "clear @s"},
                {"command": f"give @s {notebook('nature')}"},
                {"command": f"give @s {notebook('caves')}"},
                {"wait": 5},
                {"hold": "mystcraft:notebook"},
                {"use_item": 1},
                {"wait": 20},
                {"ctl": ["command", "item swap entity @s hotbar.0 with entity @s hotbar.1"]},
                {"wait": 5},
                {"ctl": ["close"]},
                {"wait": 3},
                ctl_check(f"execute if items entity @s hotbar.1 {notebook_check('nature')}"),
                ctl_check(f"execute if items entity @s hotbar.0 {notebook_check('caves')}"),
            ],
            partial="the swap is done by a command while the menu is open; a real hotbar key press would need a key step",
        ),
    ]


SMALL_CRYSTALS = [[1, 1, 0], [-1, 1, 0], [0, 1, 1], [0, 1, -1]]
SMALL_OPENING = [[0, 1, 0]]
SMALL_RECEPTACLE = [2, 1, 0]
BIG_CRYSTALS = [[x, y, 0] for x in range(-2, 3) for y in range(0, 5) if abs(x) == 2 or y in (0, 4)]
BIG_OPENING = [[x, y, 0] for x in range(-1, 2) for y in range(1, 4)]
BIG_RECEPTACLE = [3, 2, 0]
BIG_RECEPTACLE_CRYSTAL = [2, 2, 0]


def build_frame(crystals, receptacle):
    steps = [{"setblock": [*c, CRYSTAL]} for c in crystals]
    steps.append({"setblock": [*receptacle, RECEPTACLE]})
    steps.append({"wait": 5})
    return steps


def link_book_steps(receptacle):
    rx, ry, rz = receptacle
    return [
        {"ctl": ["command", f"execute positioned ~{rx} ~{ry} ~{rz} run item replace block ~ ~ ~ container.0 with {LINK}"], "at": [0, 0, 0]},
        {"wait": 20},
    ]


def open_check(opening):
    return [ctl_check(f"execute if block ~ ~ ~ {PORTAL}", at=list(c)) for c in opening]


def portal_scenarios():
    small_steps = (
        build_frame(SMALL_CRYSTALS, SMALL_RECEPTACLE)
        + link_book_steps(SMALL_RECEPTACLE)
        + open_check(SMALL_OPENING)
    )
    big_steps = (
        build_frame(BIG_CRYSTALS, BIG_RECEPTACLE)
        + link_book_steps(BIG_RECEPTACLE)
        + open_check(BIG_OPENING)
    )
    close_steps = [
        {"setblock": [0, 4, 0, "minecraft:air"]},
        {"wait": 20},
    ] + [ctl_check("execute unless block ~ ~ ~ mystcraft:linkportal", at=list(c)) for c in BIG_OPENING]
    walk_steps = [
        {"tp": [0, 1, -1]},
        {"wait": 5},
        {"tp": [0, 1, 0]},
        {"wait": 40},
        ctl_check("execute positioned ~5.5 ~1 ~0.5 if entity @s[distance=..1.5]", at=[0, 0, 0]),
        ctl_check("execute positioned ~3 ~2 ~ if items block ~ ~ ~ container.0 mystcraft:linkbook", at=[0, 0, 0]),
    ]
    return [
        scenario(
            "linkportal: a linked book in a smallest frame opens the one-cell portal",
            4,
            [],
            [{"command": "clear @s"}, {"setblock": [0, 0, 0, "minecraft:air"]}] + small_steps,
            partial="the receptacle-to-crystal facing and the valid-frame rule are assumed; the book is put in with a container replace at slot 0",
            area=[10, 10, 8],
        ),
        scenario(
            "linkportal: a 3x3 opening fills every cell and closes when one crystal goes",
            4,
            [],
            big_steps + close_steps,
            partial="the 3x3 frame is a 5x5 ring in the z=0 plane; removing the top crystal is assumed to close the whole opening",
            area=[10, 10, 8],
        ),
        scenario(
            "linkportal: walking into an open portal moves the player to the book's target and keeps the book",
            4,
            [],
            big_steps + walk_steps,
            partial="the walk-in is a teleport onto the opening cell, not a real step; the target is the scenario origin offset as in the linking-book scenario",
            area=[10, 10, 8],
        ),
    ]


def age_steps(item, check_dim):
    return [
        {"command": "clear @s"},
        {"command": f"give @s {item}"},
        {"wait": 5},
        {"command": "tick rate 20"},
        {"hold": "mystcraft:agebook"},
        {"wait": 10},
        {"use_item": 1},
        {"wait": 100},
        ctl_check(f'execute if entity @s[nbt={{Dimension:"mystcraft:{check_dim}"}}]'),
        ctl_check(SOLID_CHECK),
        ctl_check(NOT_LAVA_CHECK),
        ctl_check(NOT_VOID_CHECK),
        ctl_check(ALIVE_CHECK),
    ]


def age_book(pages=None):
    if pages is None:
        return "mystcraft:agebook"
    return f"mystcraft:agebook[minecraft:custom_data={{mystcraft_pages:[{page_list(*pages)}]}}]"


def age_scenarios():
    return [
        scenario(
            "agebook: an unlinked book with no pages lands in age_0 on a solid block",
            4,
            [],
            age_steps(age_book(), "age_0"),
            partial="the first use binds age 0; the alive check is only that the player is not dead after 5 seconds",
            area=[10, 10, 8],
        ),
        scenario(
            "agebook: an unlinked book with a void terrain page lands in age_0 on a solid block",
            4,
            [],
            age_steps(age_book(["terrain_gen_void"]), "age_0"),
            partial="the void terrain symbol id is terrain_gen_void from age_symbols; a void world has no solid block, so this may fail by design",
            area=[10, 10, 8],
        ),
        scenario(
            "agebook: an unlinked book with lava and cave pages lands in age_0 out of lava",
            4,
            [],
            age_steps(age_book(["lava_lakes", "caves"]), "age_0"),
            partial="lava_lakes and caves are the symbol ids from age_symbols and symbols; the no-lava check only looks at the feet cell",
            area=[10, 10, 8],
        ),
        scenario(
            "agebook: a second unlinked book lands in age_1, and the first book goes back to age_0",
            4,
            [],
            [
                {"command": "clear @s"},
                {"command": f"give @s {age_book()}"},
                {"command": f"give @s {age_book()}"},
                {"wait": 5},
                {"command": "tick rate 20"},
                {"hold": "mystcraft:agebook"},
                {"use_item": 1},
                {"wait": 100},
                {"hold": "mystcraft:agebook"},
                {"use_item": 1},
                {"wait": 100},
                ctl_check('execute if entity @s[nbt={Dimension:"mystcraft:age_1"}]'),
                {"hold": "mystcraft:agebook"},
                {"use_item": 1},
                {"wait": 100},
                ctl_check('execute if entity @s[nbt={Dimension:"mystcraft:age_0"}]'),
            ],
            partial="the first book is used twice, so after the second book it is re-held by item id; the hotbar choice is not exact",
            area=[10, 10, 8],
        ),
    ]


def desk_scenarios():
    desk_both = [
        {"setblock": [0, 0, 0, "mystcraft:writing_desk[part=foot]"]},
        {"setblock": [0, 0, 1, "mystcraft:writing_desk[part=head]"]},
        {"wait": 5},
    ]
    return [
        scenario(
            "writing_desk: an ink vial in slot 2 fills the gauge",
            3,
            [],
            [
                {"command": "clear @s"},
                *desk_both,
                {"command": "give @s mystcraft:vial"},
                {"ctl": ["command", "item replace block {x} {y} {z} container.2 with mystcraft:vial"], "at": [0, 0, 0]},
                {"wait": 10},
                ctl_check("execute if data block {x} {y} {z} {Ink:1000}", at=[0, 0, 0]),
            ],
            partial="the gauge key Ink and its full value are assumed; the desk's block entity is not read, and the desk's container is reached at the foot cell",
            area=[10, 10, 8],
        ),
        scenario(
            "writing_desk: with no ink nothing is written on a blank page",
            3,
            [],
            [
                {"command": "clear @s"},
                *desk_both,
                {"command": 'give @s mystcraft:page[minecraft:custom_data={mystcraft_symbol:"nature"}] 1'},
                {"wait": 5},
                ctl_check("execute unless items block {x} {y} {z} container.0 mystcraft:page[minecraft:custom_data~{mystcraft_symbol:\"nature\"}]", at=[0, 0, 0]),
            ],
            partial="the write click is not driven; this only checks the desk's first slot stays without a written page",
            area=[10, 10, 8],
        ),
        scenario(
            "writing_desk: breaking the foot half gives one desk item and removes the head",
            3,
            [],
            [
                {"command": "clear @s"},
                *desk_both,
                {"break": [0, 0, 0]},
                {"wait": 20},
                {"expect_block": [0, 0, 1, "minecraft:air"]},
                ctl_check('execute positioned ~ ~ ~ if entity @e[type=minecraft:item,distance=..3,nbt={Item:{id:"mystcraft:writing_desk_item"}}]', at=[0, 0, 0]),
            ],
            partial="the contract says the foot drops nothing and the head drops the item; the brief says each half gives one, so this checks one desk item from either half, which the contract disagrees with",
            area=[10, 10, 8],
        ),
        scenario(
            "writing_desk: breaking the head half gives one desk item and removes the foot",
            3,
            [],
            [
                {"command": "clear @s"},
                *desk_both,
                {"break": [0, 0, 1]},
                {"wait": 20},
                {"expect_block": [0, 0, 0, "minecraft:air"]},
                ctl_check('execute positioned ~ ~ ~ if entity @e[type=minecraft:item,distance=..3,nbt={Item:{id:"mystcraft:writing_desk_item"}}]', at=[0, 0, 0]),
            ],
            partial="same contract conflict as the foot-half scenario",
            area=[10, 10, 8],
        ),
    ]


def binder_scenarios():
    return [
        scenario(
            "bookbinder: a cover and two pages build one age book with the pages in order",
            4,
            [],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mystcraft:bookbinder"]},
                {"command": 'give @s mystcraft:page[minecraft:custom_data={mystcraft_symbol:"nature"}] 1'},
                {"command": 'give @s mystcraft:page[minecraft:custom_data={mystcraft_symbol:"caves"}] 1'},
                {"command": "give @s mystcraft:page[minecraft:custom_data={mystcraft_symbol:\"terrain_gen_void\"}] 1"},
                {"wait": 5},
                {"tp": [0, 1, 2]},
                {"look": [180, 45]},
                {"use_item": True},
                {"wait": 20},
                {"ctl": ["close"]},
                {"wait": 3},
                ctl_check('execute if block {x} {y} {z} mystcraft:bookbinder', at=[0, 0, 0]),
                ctl_check('execute if items block {x} {y} {z} container.0 mystcraft:agebook[minecraft:custom_data~{mystcraft_pages:[{mystcraft_symbol:"nature"},{mystcraft_symbol:"caves"}]}]'),
                ctl_check("execute unless items entity @s inventory.* mystcraft:page"),
            ],
            partial="the cover is taken to be the page-family item in slot 1; the spec names no separate cover item, and the pages go into the list by clicks not driven here, so this fails until the binder GUI does",
            area=[10, 10, 8],
        ),
    ]


def lectern_scenarios():
    return [
        scenario(
            "lectern: a linked book put in with use sits on the lectern",
            2,
            [],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mystcraft:lectern[facing=south]"]},
                {"tp": [0, 1, 2]},
                {"command": f"give @s {LINK}"},
                {"hold": "mystcraft:linkbook"},
                {"wait": 10},
                {"look": [180, 45]},
                {"use_item": True},
                {"wait": 20},
                {"expect_block": [0, 0, 0, "mystcraft:lectern\\[facing=south,has_book=true\\]"]},
            ],
            partial="the placement side and facing are assumed; the lectern's own item rule is not read",
            area=[10, 10, 8],
        ),
        scenario(
            "lectern: sneaking with an empty hand takes the linked book back with its data",
            2,
            [],
            [
                {"command": "clear @s"},
                {"setblock": [0, 0, 0, "mystcraft:lectern[facing=south,has_book=true]"]},
                {"tp": [0, 1, 2]},
                {"look": [180, 45]},
                {"key": "sneak", "seconds": 1},
                {"use_item": True},
                {"wait": 20},
                {"expect_block": [0, 0, 0, "mystcraft:lectern\\[facing=south,has_book=false\\]"]},
                ctl_check('execute if items entity @s weapon.mainhand mystcraft:linkbook[minecraft:custom_data~{mystcraft_link:{dimension:"minecraft:overworld"}}]'),
            ],
            partial="the sneak key name and hold step are a guess; the lectern's stored book data is assumed to ride along",
            area=[10, 10, 8],
        ),
    ]


SCENARIOS_CORE = {
    "notebook": notebook_scenarios(),
    "linkportal": portal_scenarios(),
    "agebook": age_scenarios(),
    "writing_desk": desk_scenarios(),
    "bookbinder": binder_scenarios(),
    "lectern": lectern_scenarios(),
}
