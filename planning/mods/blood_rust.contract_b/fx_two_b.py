"""Effects of expulsion, zephyr, harvest, full stomach, crafting and phantom hands (writer b).

Java: RitualEffect{Expulsion,ItemSuction,Harvest,FullStomach,Crafting,ItemRouting}.java, RoutingFocus.java.
"""
from gen_ritual_fx_two import MASTER, MOD, activate, at, centre, lp, lp_set, sc, stand, tanks

FREEZE, UNFREEZE = {"command": "tick freeze"}, {"command": "tick unfreeze"}
SURVIVAL = {"command": "gamemode survival"}


def cmd(text):
    return {"command": text}


def step(n):
    return [cmd(f"tick step {n}"), {"wait": 10}]


def block(p, name):
    return {"setblock": p + [name]}


def chest(p, **items):
    """A chest holding `items` (name=count), from slot 0."""
    inside = ",".join(f'{{Slot:{i}b,id:"minecraft:{k}",count:{v}}}' for i, (k, v) in enumerate(items.items()))
    return block(p, "minecraft:chest{Items:[%s]}" % inside)


def cont(p, item, count):
    return {"expect_container": p + [f"minecraft:{item}", count]}


def hand_to(here, p, slot):
    """Moves the held stack into the container at `p`; the player stands at `here`."""
    d = " ".join(f"~{p[i] - here[i]}" for i in range(3))
    return cmd(f"execute at @p run item replace block {d} container.{slot} from entity @p weapon.mainhand")


def val(expr):
    return {"expect_value": expr}


def data(entity, path, name):
    return {"data": {"entity": entity, "path": path}, "save": name}


def pos(n):
    return [{"state": "position.0", "save": f"x{n}"}, {"state": "position.2", "save": f"z{n}"}]


# --- expulsion ---------------------------------------------------------------------------------------------
E = "ritual_expulsion"
EC = centre(E, 8)
ES = stand(E, EC)
NAUSEA = {"expect_effect": "nausea"}
EATTR = "Essence < refresh cost: nausea"


def other_owner():
    nbt = '{owner:"SomeoneElse",isActive:1b,currentRitualString:"AW021Expulsion",direction:1}'
    return [cmd("bloodmagic network set SomeoneElse 5000000"), block(EC, MASTER + nbt)]


def other_lp(name):
    return {"command": "bloodmagic network get SomeoneElse", "save": {"name": name, "regex": r"(\d+)LP"}}


def expel(name, starts, mine):
    """Survival player at stand(); `mine`: a chest above the master holds the player's bound crystal."""
    steps = activate(E, EC)
    if mine:
        steps += [block(at(EC, 0, 1), "minecraft:chest"), hand_to(ES, at(EC, 0, 1), 0)]
    steps += pos(0) + [FREEZE, SURVIVAL] + other_owner() + [other_lp("o0")] + step(1) + pos(1) + [other_lp("o1"), UNFREEZE]
    if mine:
        steps += [val("abs($x1 - $x0) + abs($z1 - $z0) < 1"), val("$o1 == $o0")]
    else:
        steps += [val("abs($x1 - $x0) + abs($z1 - $z0) > 1"), val("$o0 - $o1 == 1000")]
    return sc(E, name, starts, steps, margin=8)


PIG = "@e[type=minecraft:pig,limit=1]"


def pig(name, amount):
    steps = activate(E, EC, nbt=tanks(tenebrae=amount) if amount else "") + [
        FREEZE, {"summon": "minecraft:pig", "at": at(EC, 3, 0, 3), "nbt": "{NoAI:1b,PersistenceRequired:1b}"},
        data(PIG, "Pos[0]", "x0"), data(PIG, "Pos[2]", "z0"), lp("a")] + step(3) + [
        data(PIG, "Pos[0]", "x1"), data(PIG, "Pos[2]", "z1"), lp("b"), UNFREEZE]
    moved = "abs($x1 - $x0) + abs($z1 - $z0)"
    steps += [val(f"{moved} > 1"), val("$a - $b == 1000")] if amount else [val(f"{moved} < 0.1"), val("$a == $b")]
    return sc(E, name, [EATTR], steps, margin=8)


def owner_stays():
    steps = activate(E, EC) + [SURVIVAL] + pos(0) + [lp("a"), {"wait": 20}] + pos(1) + [
        lp("b"), val("abs($x1 - $x0) + abs($z1 - $z0) < 1"), val("$a == $b")]
    return sc(E, "expulsion: the survival owner is not moved and pays nothing", ["teleports non-owner"], steps, margin=8)


FAR = at(EC, 35, 0, 0)


def far(name, amount, moves):
    steps = activate(E, EC, nbt=tanks(potentia=amount) if amount else "") + [{"tp": FAR}, {"wait": 5}] + pos(0) + [
        FREEZE, SURVIVAL] + other_owner()
    if amount:  # the swapped master keeps the reagent
        nbt = tanks(potentia=amount)[1:-1]
        steps[-1] = block(EC, MASTER + '{owner:"SomeoneElse",isActive:1b,currentRitualString:"AW021Expulsion",'
                          f'direction:1,{nbt}}}')
    steps += step(1) + pos(1) + [UNFREEZE, val(f"abs($x1 - $x0) + abs($z1 - $z0) {'> 1' if moves else '< 1'}")]
    return sc(E, name, [EATTR], steps, area=[EC[0] + 40, 32])


expulsion = [
    expel("expulsion: a non-owner without a bindable item is teleported and the owner pays 1000 LP",
          ["teleports non-owner", EATTR], False),
    expel("expulsion: a non-owner whose bound item is in the chest above stays",
          ["needs an owned bindable"], True),
    owner_stays(),
    far("expulsion: a player 35 blocks out is beyond range 25", 0, False),
    far("expulsion: potentia widens the range to 50", 100, True),
    pig("expulsion: tenebrae teleports a pig for 1000 LP", 5),
    pig("expulsion: without tenebrae a pig stays", 0),
    sc(E, "expulsion: under 1000 LP the owner gets nausea", [EATTR],
       activate(E, EC) + [lp_set(500), {"wait": 10}, NAUSEA], margin=8),
]

# --- zephyr -------------------------------------------------------------------------------------------------
Z = "ritual_zephyr"
ZC = centre(Z, 13)
ZUP = at(ZC, 0, 1)
ZATTR = "Needs an IInventory above"


def drop(dx, dz, item="diamond"):
    return {"summon": "minecraft:item", "at": at(ZC, dx, 0, dz),
            "nbt": f'{{Item:{{id:"minecraft:{item}",count:5}},PickupDelay:32767s}}'}


def zeph(name, starts, steps, nbt="", box=True):
    before = [block(ZUP, "minecraft:chest")] if box else []
    return sc(Z, name, starts, [cmd("kill @e[type=minecraft:item]")]
              + activate(Z, ZC, nbt=nbt, before_use=before) + steps, margin=13)


zephyr = [
    zeph("zephyr: two item entities 8 blocks away go into the chest above for 10 LP", ["pulls item", ZATTR],
         [lp("a"), drop(8, 0), drop(0, -8, "emerald"), {"wait": 10}, lp("b"), cont(ZUP, "diamond", 5),
          cont(ZUP, "emerald", 5), val("$a - $b == 10")]),
    zeph("zephyr: an item 14 blocks away is out of range", ["pulls item"],
         [drop(14, 0), {"wait": 20}, cont(ZUP, "diamond", 0)]),
    zeph("zephyr: reductus holds a young item until age 60", ["reductus gates"],
         [drop(6, 0), {"wait": 20}, cont(ZUP, "diamond", 0), {"wait": 70}, cont(ZUP, "diamond", 5)],
         nbt=tanks(reductus=10)),
    zeph("zephyr: under 500 LP the items stay and the owner gets nausea", [ZATTR],
         [lp_set(499), drop(6, 0), {"wait": 20}, cont(ZUP, "diamond", 0), NAUSEA]),
]

# --- harvest ------------------------------------------------------------------------------------------------
H = "ritual_harvest"
HC = centre(H, 12)
HATTR = "Essence < refresh x 100"
RADIUS = "radius from the modifier"
WHEAT = "wheat.*age=7"


def plant(p):
    return [block(at(p, 0, -1), "minecraft:farmland[moisture=7]"), block(p, "minecraft:wheat[age=7]")]


def harvest(name, starts, dist, modifier, cut):
    p = at(HC, dist, 0, 0)
    before = [block(at(HC, 0, -1), modifier)] if modifier else []
    steps = activate(H, HC, before_use=before) + [FREEZE, lp("a")] + plant(p) + step(10) + [lp("b"), UNFREEZE]
    steps += [{"expect_block": p + ["wheat.*age=0" if cut else WHEAT]}, val(f"$a - $b == {20 if cut else 0}")]
    return sc(H, name, starts, steps, margin=12)


def many():
    spots = [(x, z) for x in range(-6, 7) for z in range(-6, 7) if max(abs(x), abs(z)) > 3][:110]
    crops = [s for x, z in spots for s in plant(at(HC, x, 0, z))]
    steps = activate(H, HC, before_use=[block(at(HC, 0, -1), "minecraft:iron_block")]) + [FREEZE, lp("a")]
    steps += crops + step(5) + [lp("b"), UNFREEZE, val("$a - $b == 2000"),
                                {"blocks": at(HC, -6, 0, -6) + at(HC, 6, 0, 6) + ["minecraft:wheat[age=7]"], "save": "left"},
                                val("$left == 0")]
    return sc(H, "harvest: 110 ripe crops are all cut in one run, LP charged for 100", ["harvests up to"], steps, margin=12)


harvest_sc = [
    harvest("harvest: a ripe crop 4 blocks out is cut and replanted for 20 LP", ["harvests up to", HATTR], 4, None, True),
    harvest("harvest: a crop 5 blocks out is left without a modifier", [RADIUS], 5, None, False),
    harvest("harvest: an iron block below gives radius 6", [RADIUS], 6, "minecraft:iron_block", True),
    harvest("harvest: a gold block below gives radius 10", [RADIUS], 10, "minecraft:gold_block", True),
    harvest("harvest: a diamond block below gives radius 15", [RADIUS], 15, "minecraft:diamond_block", True),
    many(),
    sc(H, "harvest: under 2000 LP nothing is cut and the owner gets nausea", [HATTR],
       activate(H, HC) + [lp_set(1999)] + plant(at(HC, 4, 0, 0))
       + [{"wait": 20}, {"expect_block": at(HC, 4, 0, 0) + [WHEAT]}, NAUSEA], margin=12),
]

# --- full stomach ---------------------------------------------------------------------------------------------
F = "ritual_full_stomach"
FC = centre(F)
FATTR = "Every 20 world ticks"
SAT = "data get entity @p foodSaturationLevel"


def sat(name):
    return {"command": SAT, "save": {"name": name, "regex": r"data: ([0-9.]+)f"}}


def eat(name, starts, dy, ticks, checks):
    p = at(FC, 0, dy)
    steps = activate(F, FC) + [SURVIVAL, FREEZE, sat("s0"), val("$s0 <= 14"), lp("a"), chest(p, bread=8)]
    steps += step(ticks) + [sat("s1"), lp("b"), UNFREEZE] + checks(p)
    return sc(F, name, starts, steps)


ONE = lambda p: [cont(p, "bread", 7), val("$a - $b == 100"), val("abs($s1 - $s0 - 6) < 0.1")]
stomach = [
    eat("full stomach: one bread from the chest above feeds 6 saturation for 100 LP", ["players eat", "one item per", FATTR],
        1, 20, ONE),
    eat("full stomach: with no chest above, the chest below is used", ["players eat"], -1, 20, ONE),
    eat("full stomach: eating stops when 6 more saturation would pass 20", [FATTR], 1, 100,
        lambda p: [val("$s1 > 14"), val("$s1 <= 20"), val("abs($a - $b - ($s1 - $s0) / 6 * 100) < 1")]),
    sc(F, "full stomach: under 100 LP nobody eats and the owner gets nausea", [FATTR],
       activate(F, FC) + [SURVIVAL, lp_set(99), chest(at(FC, 0, 1), bread=8), {"wait": 40},
                          cont(at(FC, 0, 1), "bread", 8), NAUSEA]),
]

# --- crafting -------------------------------------------------------------------------------------------------
R = "ritual_crafting"
RC = centre(R)
IN, OUT, GRID = at(RC, 0, -1, -2), at(RC, 0, -1, 2), at(RC, 0, 2, 0)
CATTR = "Runs every tick if potentia"
CRAFTS = "crafts the 3x3 grid"
ONCE = "syphons refresh; one craft"


def craft(name, starts, checks, nbt="", grid=None, out=None, logs=64, ticks=40):
    before = [chest(IN), chest(OUT, **(out or {})), chest(GRID, **(grid or {"oak_log": 1}))]
    steps = activate(R, RC, nbt=nbt, before_use=before) + [FREEZE, lp("a")]
    if logs:
        steps.append({"insert": IN + ["minecraft:oak_log", logs]})
    steps += step(ticks) + [lp("b"), UNFREEZE] + checks
    return sc(R, name, starts, steps)


crafting = [
    craft("crafting: every 4 ticks one log becomes 4 planks in the output for 10 LP a craft", [CRAFTS, ONCE, CATTR],
          [cont(OUT, "oak_planks", ">=32"), cont(OUT, "oak_planks", "<=40"), val("$a - $b >= 80"),
           val("$a - $b <= 100"), cont(GRID, "oak_log", 1)]),
    craft("crafting: potentia makes it craft every tick", [CATTR],
          [cont(OUT, "oak_planks", ">=140"), val("$a - $b >= 350")], nbt=tanks(potentia=1000)),
    craft("crafting: after a grid that matches no recipe the next slot is tried", [ONCE],
          [cont(OUT, "oak_planks", ">=4")], grid={"dirt": 1, "oak_log": 1}),
    craft("crafting: a log in the output chest is not an input without virtus", [CRAFTS],
          [cont(OUT, "oak_planks", 0), val("$a == $b")], out={"oak_log": 1}, logs=0),
    craft("crafting: virtus lets the output chest feed the recipe", [CATTR],
          [cont(OUT, "oak_planks", 4), cont(OUT, "oak_log", 0), val("$a - $b == 10")],
          nbt=tanks(virtus=100), out={"oak_log": 1}, logs=0),
    sc(R, "crafting: under 10 LP nothing is crafted and the owner gets nausea", [CATTR],
       activate(R, RC, before_use=[chest(IN), chest(OUT), chest(GRID, oak_log=1)])
       + [lp_set(5), {"insert": IN + ["minecraft:oak_log", 4]}, {"wait": 20}, cont(OUT, "oak_planks", 0), NAUSEA]),
]

# --- phantom hands --------------------------------------------------------------------------------------------
P = "ritual_phantom_hands"
PC = centre(P, 4)
PS = stand(P, PC)
SRC, DST = at(PC, 0, 0, -8), at(PC, 0, 0, 8)
KEYS, FEED = at(PC, 2, 0, 2), at(PC, 1, 0, 0)
PATTR = "Every 20 world ticks"


def focus(item, target, near, into, slot):
    """Right-clicks `target` with a focus (stores its position and face), then puts the focus into `into`."""
    item = f"{MOD}:{item}"
    return [{"tp": near}, {"give": item, "count": 1}, {"hold": item}, {"use": item, "on": target},
            {"tp": PS}, hand_to(PS, into, slot)]


def route(name, starts, key, checks):
    before = [chest(SRC, diamond=10, dirt=5), chest(DST), chest(KEYS), chest(FEED)]
    steps = activate(P, PC, before_use=before) + [FREEZE, lp("a")]
    steps += focus("default_output_routing_focus", DST, at(DST, 0, 0, -1), KEYS, 0)
    if key:
        steps.append(cmd("execute at @p run item replace block " + " ".join(f"~{KEYS[i] - PS[i]}" for i in range(3))
                         + f" container.1 with minecraft:{key}"))
    steps += focus("input_routing_focus", SRC, at(SRC, 0, 0, 1), FEED, 0)
    steps += step(20) + [lp("b"), UNFREEZE, val("$a == $b")] + checks
    return sc(P, name, starts, steps, margin=4)


phantom = [
    route("phantom hands: only the filtered item moves to the focused chest, for no LP",
          ["moves items", "no refresh cost", PATTR], "diamond",
          [cont(DST, "diamond", 10), cont(SRC, "diamond", 0), cont(SRC, "dirt", 5), cont(DST, "dirt", 0)]),
    route("phantom hands: with no filter item nothing moves", ["moves items"], None,
          [cont(DST, "diamond", 0), cont(SRC, "diamond", 10)]),
]


def entry(java, notes, effects, **start):
    return {"java": java, "notes": notes, "start": {"slack": 2000, **start}, "effects": effects}


RITUALS = {
    E: entry("RitualEffectExpulsion (AW021Expulsion)",
             "RitualEffectExpulsion.java:36-135, 142-166. The non-owner is made by replacing the master stone with "
             "owner SomeoneElse. Teleport is random: the floor is wide so one of 101 tries lands. Not tested: distance "
             "300 with virtus (leaves the plot), reagent drain amounts.", expulsion),
    Z: entry("RitualEffectItemSuction (AW023Zephyr)",
             "RitualEffectItemSuction.java:24-76. LP is refresh (5) per item entity, not per item.", zephyr),
    H: entry("RitualEffectHarvest (AW024Harvest)",
             "RitualEffectHarvest.java:21-60, 67-77. Quirk kept: the cap of 100 limits only the LP charged; every "
             "ripe crop in range is harvested.", harvest_sc),
    F: entry("RitualEffectFullStomach (AW030FullStomach)",
             "RitualEffectFullStomach.java:22-78. Only saturation is raised, not hunger. Creative players count too.",
             stomach),
    R: entry("RitualEffectCrafting (AW034Crafting)",
             "RitualEffectCrafting.java:34-269, 302-317. Assumes activation sets direction 1 (grid 2 above, output 2 "
             "south and 1 below). The grid chests are a template; ingredients come from the input chests.", crafting),
    P: entry("RitualEffectItemRouting (AW035PhantomHands)",
             "RitualEffectItemRouting.java:30-198, RoutingFocus.java:26-90. Foci are bound by right-clicking a chest "
             "(absolute position). Not tested: amount limits and the other focus logics.", phantom),
}
