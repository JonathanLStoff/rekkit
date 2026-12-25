"""World facts outside the reactor: the terraformer and its blueprints, a nuke's fuse, and the rubber sapling that harvested
rubber leaves drop."""

from gen_lib import MOD
from gen_steps import became, holds, items as stacks, keeps, merge, put, read, shows, test, wait
from scenario_text import attr, item

FLINT = "minecraft:flint_and_steel"
TF = (5, 3, 5)  # the terraformer in its patch; the ground is at y 2 (y 4 for flatification), dx and dz 1 to 9
BOX = (1, 9)
WRENCH = "industrialcraft_2:wrench"


def layer(y, block, cells=None):
    """`block` on the layer `y` of the patch, at every cell of `cells` (the whole 9 by 9 box when none is given)."""
    cells = cells or [(x, z) for x in range(BOX[0], BOX[1] + 1) for z in range(BOX[0], BOX[1] + 1)]
    return {"build": [[x, y, z, block] for x, z in cells]}


def count(y, block, save):
    """How many `block` are on the layer `y` of the patch, saved as `save`."""
    return {"blocks": [BOX[0], y, BOX[0], BOX[1], y, BOX[1], block], "save": save}


def tfbp(name, cost, ground, y, target, grow, after):
    """A blueprint in a terraformer with 40000 EU on a patch of `ground`: after 200 ticks it spent at least its cost, and the
    layer at `y` has `target` (`grow`: more of it, or fewer for the removal and the plant blueprints, which count the air)."""
    top = y
    cnt = (lambda s: count(top, target, s))
    if grow == "less":
        checks = [{"expect_value": "$n1 < $n0"}]
    else:
        checks = [{"expect_value": "$n1 >= 1"}]
    if grow == "more":
        checks = [{"expect_value": "$n1 > $n0"}]
    return test(f"{name} changes the ground: {after} (not shown: range)", 2,
                [attr(name, "insert into a terraformer"), attr(name, f"{cost} EU per attempt")],
                ground, put(*TF, "terraformer", energy=40000, Items=stacks(item(name))), read(*TF, "energy", "e0"), cnt("n0"), wait(200),
                read(*TF, "energy", "e1"), cnt("n1"), {"expect_value": f"$e0 - $e1 >= {cost}"}, checks, area=[12, 12])


def tfbp_rows():
    """(blueprint, cost, ground layer, layer y, what to count, how it changes, what it does)."""
    return [
        ("tfbp_chilling", 2000, layer(2, "minecraft:water"), 2, "minecraft:ice", "any", "water turns to ice"),
        ("tfbp_cultivation", 4000, layer(2, "minecraft:grass_block"), 3, "minecraft:air", "less", "grows plants"),
        ("tfbp_desertification", 2500, layer(2, "minecraft:grass_block"), 2, "minecraft:sand", "any", "makes desert"),
        ("tfbp_flatification", 4000, layer(4, "minecraft:stone"), 4, "minecraft:stone", "less", "removes listed blocks"),
        ("tfbp_irrigation", 3000, layer(2, "minecraft:dirt"), 2, "minecraft:grass_block", "more", "spreads grass"),
        ("tfbp_mushroom", 8000, layer(2, "minecraft:podzol"), 3, "minecraft:air", "less", "grows mushrooms"),
    ]


def tfbp_scenario(name, cost, ground, y, target, grow, what):
    return tfbp(name, cost, ground, y, target, grow, what)


def terraformer_tests():
    """Terraformer facts: insert and eject, the blueprint's GUI, its cost per attempt and its failure cost, and its idle state."""
    chill = item("tfbp_chilling")
    eject = test("the wrench ejects the blueprint that was clicked in", 2, attr("terraformer", "right-click inserts"),
                 put(*TF, "terraformer"), {"give": chill, "count": 1}, {"hold": chill}, {"use": chill, "on": list(TF)},
                 holds(*TF, chill, "==1"), {"give": WRENCH, "count": 1}, {"hold": WRENCH}, {"use": WRENCH, "on": list(TF)},
                 holds(*TF, chill, "==0"), {"expect_entity": ["minecraft:item", ">=1"], "radius": 3})
    gui = test("its screen shows its blueprint slot", 2, attr("terraformer", "GUI with one blueprint slot"),
               put(*TF, "terraformer"), merge(*TF, Items=stacks(chill)), {"interact": list(TF)}, {"expect_slot": [0, chill, "==1"]})
    spends = test("each attempt spends the blueprint's EU (2000 to 8000) (not shown: the other blueprints' costs here)", 3,
                  attr("terraformer", "each attempt spends"), layer(2, "minecraft:water"), put(*TF, "terraformer", energy=20000, Items=stacks(chill)),
                  read(*TF, "energy", "s0"), wait(60), read(*TF, "energy", "s1"), {"expect_value": "$s0 - $s1 >= 2000"})
    failed = test("a failure costs a tenth of the blueprint's EU (not shown: exact tick count)", 3,
                  attr("terraformer", "a failure costs a tenth"), put(*TF, "terraformer", energy=20000, Items=stacks(chill)),
                  read(*TF, "energy", "f0"), wait(20), read(*TF, "energy", "f1"),
                  {"expect_value": "$f0 - $f1 >= 3200"}, {"expect_value": "$f0 - $f1 <= 4800"})
    idle = test("idle for 30 ticks it goes inactive (not shown: the exact 30)", 3, attr("terraformer", "idle for 30 ticks"),
                put(*TF, "terraformer", energy=2000, Items=stacks(chill)), wait(10), shows(*TF, f"{MOD}:terraformer", ".*active[^a-z]+true"),
                wait(40), shows(*TF, f"{MOD}:terraformer", ".*active[^a-z]+false"))
    kept = keeps("blueprint and energy", put(*TF, "terraformer", energy=5000, Items=stacks(chill)), at=TF,
                 seen=[chill.split(":")[-1], r"energy[^0-9]+[1-9]"])
    return [eject, gui, spends, failed, idle, kept]


SCENARIOS = {name: [tfbp_scenario(name, cost, ground, y, target, grow, what)]
             for name, cost, ground, y, target, grow, what in tfbp_rows()}
SCENARIOS["terraformer"] = terraformer_tests()
def big(area, name, level, covers, *steps):
    """A test on a patch of `area` (its size in blocks)."""
    return test(name, level, covers, *steps, area=area)


def light(block, at, name=FLINT):
    """Flint and steel on the block at `at`: the block is no longer there at once, a primed TNT entity stands in for it."""
    return [{"give": name, "count": 1}, {"hold": name}, {"use": name, "on": list(at)}, wait(2), became(*at, "minecraft:air")]


def hold(name):
    return [{"give": name, "count": 1}, {"hold": name}]


def nuke_tests():
    """A nuke: its 300 tick fuse and power 35 (a stone 6 away goes, a vanilla TNT would not), the wrench that defuses it,
    and the hunger and radiation it gives players around it."""
    stone6 = [6, 0, 0]
    fuse = big([10, 10], "a lit nuke goes off after its 300 tick fuse, with power 35", 2,
                attr("nuke", "fuse 300 ticks, power 35"),
                put(0, 0, 0, "nuke"), put(*stone6, "minecraft:stone"), light("nuke", (0, 0, 0)), wait(248),
                shows(*stone6, "minecraft:stone"), wait(90), became(*stone6, "minecraft:air"))
    defuse = big([10, 10], "a wrench in hand defuses a lit nuke with no explosion (not shown: the wrench's 1 damage)", 4,
                  attr("nuke", "a wrench in hand defuses"),
                  put(0, 0, 0, "nuke"), put(*stone6, "minecraft:stone"), light("nuke", (0, 0, 0))[:3],
                  hold(WRENCH), {"interact_entity": "minecraft:tnt"}, wait(5),
                  {"expect_entity": ["minecraft:tnt", "==0"], "radius": 8}, wait(340), shows(*stone6, "minecraft:stone"))
    hunger = big([16, 16], "players within 100 blocks without full hazmat get hunger (not shown: the 100 minus distance scale)", 3,
                  attr("nuke", "players within 100 blocks"),
                  put(0, 0, 10, "nuke"), light("nuke", (0, 0, 10))[:3], wait(305), {"expect_effect": "hunger"})
    radiation = big([16, 16], "within 30 blocks they get radiation (not shown: the 80 per block scale)", 3,
                     attr("nuke", "within 30 they get radiation"),
                     put(0, 0, 10, "nuke"), light("nuke", (0, 0, 10))[:3], wait(305), {"expect_effect": "radiation"})
    return [fuse, defuse, hunger, radiation]


def industrial_tnt_tests():
    """Industrial TNT: lit by flint, its 60 tick entity fuse and power, which takes a stone 2 away."""
    lit = test("industrial TNT lit by flint goes at once (not shown: redstone)", 2, attr("industrial_tnt", "lit by flint"),
               put(0, 0, 0, "industrial_tnt"), light("industrial_tnt", (0, 0, 0))[:3] + [wait(0)],
               became(0, 0, 0, "minecraft:air"))
    fuse = big([8, 8], "the industrial TNT entity fuse is 60 ticks and its blast takes a neighbour (not shown: power 5.5 exact, drop rate)", 2,
                attr("industrial_tnt", "the entity fuse is 60 ticks"),
                put(0, 0, 0, "industrial_tnt"), put(2, 0, 0, "minecraft:stone"), light("industrial_tnt", (0, 0, 0))[:3],
                wait(38), shows(2, 0, 0, "minecraft:stone"), wait(40), became(2, 0, 0, "minecraft:air"))
    return [lit, fuse]


def dynamite_tests():
    """Dynamite: a stick placed on a block face, a placed stick lit, its entity when the support goes, and the remote."""
    dyn = item("dynamite")
    place = test("right-click a block face places a stick (not shown: throw, stack of 16)", 2,
                 attr("dynamite", "right-click a block face"), put(0, 0, 0, "minecraft:stone"), hold(dyn),
                 {"use": dyn, "on": [0, 0, 0]}, shows(0, 1, 0, f"{MOD}:placed_dynamite", r"\[.*facing"))
    return [place]


def placed_dynamite_tests():
    """A placed stick: placed by plain dynamite, lit by flint (not redstone), and a dynamite entity when its support goes."""
    stick = "placed_dynamite[facing=up]"
    placed = test("placed on a block face by plain dynamite (not shown: the throw)", 2,
                  attr("placed_dynamite", "placed on a block face"), put(0, 0, 0, "minecraft:stone"), hold(item("dynamite")),
                  {"use": item("dynamite"), "on": [0, 0, 0]}, shows(0, 1, 0, f"{MOD}:placed_dynamite", r"\[.*facing"))
    lit = test("a placed stick lit by flint goes off (not shown: redstone)", 2, attr("placed_dynamite", "lit by redstone"),
               put(0, 0, 0, stick), light("placed_dynamite", (0, 0, 0))[:3], wait(8), became(0, 0, 0, "minecraft:air"))
    support = test("a placed stick whose support goes becomes a primed TNT entity (not shown: its fuse length)", 3,
                   attr("placed_dynamite", "when its support goes"), put(0, 0, 0, "minecraft:stone"), put(0, 1, 0, stick),
                   {"remove": [0, 0, 0]}, wait(3), became(0, 1, 0, "minecraft:air"), {"expect_entity": ["minecraft:tnt", ">=1"], "radius": 3})
    return [placed, lit, support]


def remote_tests():
    """The Dynamite-O-Mote: link a stick, unlink it with a second right-click, and launching detonates a linked stick."""
    remote = item("remote_dynamite")
    stick = "placed_dynamite[facing=up]"
    link = test("a stick linked to the remote (not shown: the stored coordinates)", 2, attr("remote_dynamite", "a stick linked"),
                put(0, 0, 0, "minecraft:stone"), put(0, 1, 0, stick), hold(remote), {"use": remote, "on": [0, 1, 0]},
                {"use_item": 1}, wait(10), became(0, 1, 0, "minecraft:air"))
    unlink = test("right-click again with the same remote unlinks the stick (not shown: a second stick)", 2, attr("remote_dynamite", "right-click again"),
                  put(0, 0, 0, "minecraft:stone"), put(0, 1, 0, stick), hold(remote), {"use": remote, "on": [0, 1, 0]},
                  {"use": remote, "on": [0, 1, 0]}, {"use_item": 1}, wait(10), shows(0, 1, 0, f"{MOD}:placed_dynamite", r"\[.*facing"))
    launch = test("launching detonates each linked stick (not shown: the stored coordinates' exact values)", 3,
                  [attr("remote_dynamite", "launching detonates"), attr("remote_dynamite", "the remote keeps")],
                  put(0, 0, 0, "minecraft:stone"), put(0, 1, 0, stick), hold(remote), {"use": remote, "on": [0, 1, 0]},
                  {"use_item": 1}, wait(10), became(0, 1, 0, "minecraft:air"))
    return [link, unlink, launch]


SCENARIOS["nuke"] = nuke_tests()
SCENARIOS["industrial_tnt"] = industrial_tnt_tests()
SCENARIOS["dynamite"] = dynamite_tests()
SCENARIOS["placed_dynamite"] = placed_dynamite_tests()
SCENARIOS["remote_dynamite"] = remote_tests()


def leaves_drop_sapling():
    """225 rubber leaves harvested at 1 in 35 each: a sapling drops (the chance of none is about 0.1 percent)."""
    cells = [(x, z) for x in range(15) for z in range(15)]
    steps = [put(x, 0, z, "rubber_leaves") for x, z in cells] + [{"break": [x, 0, z]} for x, z in cells]
    return big([16, 16], "225 harvested rubber leaves drop a rubber sapling", 2,
                attr("rubber_leaves", "drops a rubber sapling 1 time in 35"),
                steps, wait(5), {"expect_item": [item("rubber_tree_sapling"), ">=1"]})


SCENARIOS["rubber_leaves"] = [leaves_drop_sapling()]
