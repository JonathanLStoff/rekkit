"""Last open facts of IC2: barrel, CF backpack and sprayer, compressor and pump, foam and fences, fuel cans,
generators, scaffolds, wet rubber holes, scrap box, sticky dynamite, blasts and the terraformer's range. Left open, as no step can read it: that the water mill's
screen has no storage bar (expect_photo can demand a change in a region, not that a picture stays the same). The wind mill's gauges, the solar panel's sun and the
seed bag's tooltip are checked by photos (wind_facts.gauges, generators.sun_icon, crop_facts.seed_tooltip)."""

from gen_steps import POWER, became, check, items, merge, put, read, saved, shows, test, wait, holds
from scenario_text import attr, charge_of, item

SAND = "minecraft:sand"
PAINTER = "inrustrialcraft_2:red_painter"
CELLS = "inrustrialcraft_2:coalfuel_cell"
TORCH = "minecraft:torch"
TREETAP = item("treetap")
WRENCH = item("wrench")
SURVIVAL = {"command": "gamemode survival @s"}
FAST_RANDOM = {"command": "gamerule random_tick_speed 1000"}
SLOW_RANDOM = {"command": "gamerule random_tick_speed 3"}


def pellet_count(name):
    """Saves the damage of the CF backpack the inventory reply shows."""
    return {"ctl": ["inventory"], "save": {"name": name, "regex": r"\"damage\": (\d+)[^{}]*\"item\": \"inrustrialcraft_2:cf_backpack\""}}


def barrel_ages():
    """A barrel with rum in it ages a tick a tick: 200 ticks later its age is about 200."""
    return test("rum in a barrel ages after waiting (not shown: the 1200 x amount x 0.95 duration)", 3,
                [attr("barrel", "rum ages for 1200")],
                put(0, 0, 0, "barrel", state="'" + '{"kind":2,"booze":1,"age":0}' + "'"), wait(200),
                {"expect_data": [0, 0, 0, r"age\W+(1[5-9]\d|2[0-4]\d)\b"]})


def barrel_tapped():
    """A treetap set on the barrel's north side, then an empty mug held to that side fills with booze."""
    return test("a treetap taps a barrel and an empty mug fills from it (not shown: the booze value)", 2,
                [attr("barrel", "a treetap taps it")],
                put(0, 0, 0, "barrel", state="'" + '{"kind":2,"booze":1,"age":600}' + "'"),
                {"give": TREETAP, "count": 1}, {"hold": TREETAP}, {"use": TREETAP, "on": [0, 0, 0]}, wait(5),
                shows(0, 0, 0, item("barrel"), r"\[.*tapped=north"),
                {"give": item("stone_mug"), "count": 1}, {"hold": item("stone_mug")},
                {"use": item("stone_mug"), "on": [0, 0, 0]}, wait(5),
                {"expect_item": [item("booze_mug"), ">=1"]})


def barrel_breaks():
    """A player breaks a barrel with rum in it: its item lies on the ground."""
    return test("breaking a barrel drops it on the ground (not shown: the booze in the item's meta)", 3,
                [attr("barrel", "breaking it drops the barrel")],
                SURVIVAL, put(0, 0, 0, "barrel", state="'" + '{"kind":2,"booze":1,"age":0}' + "'"),
                {"break": [0, 0, 0]}, wait(10),
                {"expect_entity": ["minecraft:item", ">=1"], "radius": 6})


def cf_pellets(name, level, covers):
    """A CF backpack at 258 damage gives one pellet to the first spray and none to the next: 259 is its limit."""
    sprayer = item("cf_sprayer", 10000)
    return test(name, level, covers,
                put(0, 0, 0, "minecraft:stone"), {"hold": sprayer}, {"command": "gamemode survival"},
                {"equip": f"{item('cf_backpack')}[damage=258,max_damage=260]", "slot": "chest"},
                {"use": sprayer, "on": [0, 0, 0]}, wait(5), pellet_count("d1"),
                {"command": "fill ~-3 ~-1 ~-3 ~3 ~2 ~3 minecraft:air replace inrustrialcraft_2:construction_foam"},
                {"use": sprayer, "on": [0, 0, 0]}, wait(5), pellet_count("d2"),
                check("$d1 == 259"), check("$d2 == 259"))


def pump_snow(label, covers):
    """A charged pump on water with a powered compressor beside it: the water goes and a snowball comes out."""
    return test(f"{label} makes a snowball from the pump's water (not shown: one per cycle)", 4, covers,
                put(0, 0, 0, "pump", energy=200), put(0, -1, 0, "minecraft:water"),
                put(1, 0, 0, "compressor", energy=1000), wait(640),
                became(0, -1, 0, "minecraft:air"), holds(1, 0, 0, "minecraft:snowball", ">=1"))


def foam_walk_through():
    """`BlockFoam#e` gives no collision box: a pig over the foam falls through it to the floor."""
    return test("things fall through construction foam (BlockFoam.java:38 has no collision box)", 2,
                [attr("construction_foam", "a non-cube")], put(0, 0, 0, "construction_foam"),
                {"summon": "minecraft:pig", "at": [0, 1, 0], "nbt": "{NoAI:0b}"}, wait(20),
                {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=pig,dx=0,dy=0,dz=0] run data get entity @e[type=pig,limit=1,sort=nearest] Pos[1]"],
                 "at": [0, 0, 0], "expect": "100\\.0"})


def foam_not_cube(block, label, covers):
    """A torch cannot hang on the foam block: the torch use leaves no torch on its north side (stone is the control)."""
    return [
        test(f"a torch hangs on {label} (BlockFoam.java:34 isBlockNormalCube is true; not shown: the light)", 2, covers,
             put(0, 0, 0, block), {"give": TORCH, "count": 1}, {"hold": TORCH},
             {"use": TORCH, "on": [0, 0, 0]}, wait(5),
             {"expect_blocks": [0, 0, -1, 0, 0, -1, "minecraft:wall_torch", "==1"]},
             {"expect_blocks": [0, 0, -1, 0, 0, -1, "minecraft:torch", "==0"]}),
        test(f"a torch hangs on stone beside the {label} test (control)", 2, [],
             put(0, 0, 0, "minecraft:stone"), {"give": TORCH, "count": 1}, {"hold": TORCH},
             {"use": TORCH, "on": [0, 0, 0]}, wait(5),
             {"expect_blocks": [0, 0, -1, 0, 0, -1, "minecraft:wall_torch", "==1"]}),
    ]


def foam_wall_cube(covers):
    """A foam wall is a full cube (BlockWall keeps Block's rules): a torch hangs on its north side."""
    return test("a torch hangs on a foam wall (not shown: the wall is a cube, like stone)", 2, covers,
                put(0, 0, 0, "inrustrialcraft_2:construction_foam_wall"), {"give": TORCH, "count": 1}, {"hold": TORCH},
                {"use": TORCH, "on": [0, 0, 0]}, wait(5),
                {"expect_blocks": [0, 0, -1, 0, 0, -1, "minecraft:wall_torch", "==1"]})


def fences_connect():
    """Two iron fences side by side: the west one shows it connects east."""
    return test("iron fences beside each other connect (not shown: the pole model's thickness)", 2,
                [attr("iron_fence", "a pole fence")],
                put(0, 0, 0, "iron_fence"), put(1, 0, 0, "iron_fence"), wait(2),
                shows(0, 0, 0, item("iron_fence"), r"\[.*east=true"))


def fence_boost():
    """A raised iron fence, stood in with metal boots on: its state counts down from 5."""
    return test("a raised iron fence loses its state in metal boots (not shown: the 0.075 climb speed)", 3,
                [attr("iron_fence", "each boosted tick")],
                put(0, 0, 0, "iron_fence[state=5]"),
                {"equip": item("quantumsuit_boots", 1000000), "slot": "feet"},
                {"tp": [0, 0, 0]}, wait(40),
                shows(0, 0, 0, item("iron_fence"), r"\[.*state=[0-4]\b"))


def scaffold_holds(block, reach, label, covers):
    """A scaffold chain on a stone pillar: the scaffold `reach` blocks out holds, the one beyond it falls."""
    cells = [put(x, 1, 0, block) for x in range(reach + 2)]
    return test(f"{label} holds {reach} blocks out from its pillar (not shown: the reinforced strength)", 2, covers,
                put(0, 0, 0, "minecraft:stone"), cells, wait(10),
                shows(reach, 1, 0, item(block), ""), became(reach + 1, 1, 0, "minecraft:air"))


def scaffold_fall():
    """Scaffolds are solid, 1/32 in from the edge of their block: a fall against the column's side is slowed."""
    column = [put(0, y, 0, "scaffold") for y in range(13)]
    return test("a fall against a scaffold column is slowed (not shown: walking on it)", 2,
                [attr("scaffold", "walkable with fall capped")],
                SURVIVAL, column, {"tp": [0, 0, -0.78]}, wait(5), {"fall": 12, "save": "hurt"}, check("$hurt < 3"))


def generator_wrench(machine, label):
    """A plain wrench takes 20 of the generator in a row; at least one comes back as its item on the ground."""
    steps = [{"give": WRENCH, "count": 1}, {"hold": WRENCH}]
    for x in range(20):
        steps += [put(x, 0, 0, machine), {"tp": [x, 0, -1.5]}, {"use": WRENCH, "on": [x, 0, 0]}, wait(2)]
    steps.append({"expect_entity": ["minecraft:item", ">=1"], "radius": 25})
    return test(f"{label} comes back as its item from a wrench (not shown: the exact 0.9 rate)", 2,
                [attr(machine, "wrench drop rate 0.9")], steps, area=[22, 4])


def foamed_cable_sealed():
    """A copper cable sprayed with CF foam becomes a foamed cable."""
    sprayer = item("cf_sprayer", 10000)
    return test("a cable sprayed with CF foam becomes a foamed cable (not shown: the spread to other cells)", 2,
                [attr("foamed_cable", "a cable sealed in construction foam")],
                put(0, 0, 0, "uninsulated_copper_cable"), {"give": sprayer, "count": 1}, {"hold": sprayer},
                {"equip": f"{item('cf_backpack')}[damage=0,max_damage=260]", "slot": "chest"},
                {"use": sprayer, "on": [0, 0, 0]}, wait(5),
                shows(0, 0, 0, item("foamed_cable"), r"\[.*hard=false"))


def foamed_cable_repaint():
    """Soft foam keeps its foam colour when painted red; a hard foam wall beside it takes red (the control)."""
    return test("soft foamed cable keeps its foam colour under paint (not shown: the other colours)", 2,
                [attr("foamed_cable", "soft foam can only be repainted")],
                put(0, 0, 0, "foamed_cable[hard=false,color=light_gray]"),
                put(1, 0, 0, "construction_foam_wall"),
                {"give": PAINTER, "count": 1}, {"hold": PAINTER},
                {"use": PAINTER, "on": [0, 0, 0]}, wait(2),
                {"use": PAINTER, "on": [1, 0, 0]}, wait(2),
                shows(1, 0, 0, item("construction_foam_wall"), r"\[.*color[^a-z]+red"),
                shows(0, 0, 0, item("foamed_cable"), r"\[.*color[^a-z]+light_gray"))


def foamed_cable_hardens():
    """Soft foamed cable under a glowstone: random ticks at 1000 a tick harden it to hard=true."""
    return test("soft foamed cable hardens in light (not shown: the exact 1/500 roll)", 3,
                [attr("foamed_cable", "soft foam hardens")],
                FAST_RANDOM, put(0, 0, 0, "foamed_cable[hard=false,color=light_gray]"),
                put(0, 1, 0, "minecraft:glowstone"), wait(600),
                shows(0, 0, 0, item("foamed_cable"), r"\[.*hard=true"), SLOW_RANDOM)


def fuel_can_total():
    """A canning machine with six coal fuel cells fills an empty fuel can whose value is the fuel total."""
    return test("a filled fuel can holds the fuel total of six coal fuel cells (15288)", 3,
                [attr("filled_fuel_can", "its NBT value is the fuel total")],
                put(0, 0, 0, "canning_machine", energy=1000,
                    Items=items((CELLS, 6), None, None, item("empty_fuel_can"))),
                wait(620), {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": r"value\D+15288"})


def furnace_burns_can():
    """An iron furnace with sand and a filled fuel can in it smelts the sand: the can burns."""
    can = f"{{Slot:1b,id:\"{item('filled_fuel_can')}\",count:1,components:{{\"minecraft:custom_data\":{{value:15288}}}}}}"
    return test("an iron furnace burns a filled fuel can (not shown: the value x 2 ticks)", 3,
                [attr("filled_fuel_can", "an iron furnace burns value")],
                put(0, 0, 0, "iron_furnace", Items=f"{items(SAND)[:-1]},{can}]"),
                wait(260), holds(0, 0, 0, "minecraft:glass", ">=1"))


def scrap_boxes():
    """Sixty scrap boxes used one by one give several different items."""
    uses = [{"use_item": 1} for _ in range(60)]
    return test("sixty scrap boxes give several different items (not shown: the exact weights)", 3,
                [attr("scrap_box", "the rest weigh 0.05 to 5.0"), attr("scrap_box", "first entry weight 5.01")],
                {"give": item("scrap_box"), "count": 60}, {"hold": item("scrap_box")}, uses, wait(20),
                {"expect_item": ["minecraft:dirt", ">=1"]}, {"expect_item": ["minecraft:stick", ">=1"]},
                {"expect_item": ["minecraft:gravel", ">=1"]}, {"expect_item": ["minecraft:wooden_hoe", ">=1"]})


def fill(x, y, z, size, block):
    """A box of `size` blocks from this corner on."""
    far = " ".join(f"~{n - 1}" for n in size)
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run fill ~ ~ ~ {far} {block}"], "at": [x, y, z]}


def tnt_data(path, name):
    return {"data": {"entity": "@e[type=minecraft:tnt,limit=1,sort=nearest]", "path": path}, "save": name}


def sticky_sticks():
    """Thrown at a wall of wool, the stick hangs where it hit, goes off soon after and takes a few blocks of it."""
    return test("sticky dynamite hangs on a wall and goes off with a small blast (not shown: the exact power)", 2,
                [attr("sticky_dynamite", "sticks to any face"), attr("sticky_dynamite", "thrown, it runs its fuse"),
                 attr("sticky_dynamite", "a 1.0-power blast")],
                fill(-3, 0, 6, (7, 5, 1), "minecraft:white_wool"), {"give": item("sticky_dynamite"), "count": 1},
                {"hold": item("sticky_dynamite")}, {"tp": [0, 0, 0]}, {"look": [0, -10]}, {"state": "position.1", "save": "floor"},
                {"command": "tick rate 20"},  # stuck, it burns four times as fast: over in half a second at the tests' 60
                {"use_item": 0.1}, wait(2), tnt_data("Pos[1]", "y1"), tnt_data("fuse", "fuse"), wait(1), tnt_data("Pos[1]", "y2"),
                {"command": "tick rate 60"},
                check("$y1 == $y2"), check("$y1 > $floor + 0.3"), check("$fuse <= 25"), wait(40),
                {"expect_entity": ["minecraft:tnt", "==0"], "radius": 16},
                {"blocks": [-3, 0, 6, 3, 4, 6, "minecraft:white_wool"], "save": "left"}, check("$left < 35"), check("$left >= 20"), area=[8, 8])


def tnt_drops():
    """Industrial TNT in a cube of dirt: nearly all that breaks drops, not all of it."""
    return test("industrial TNT drops about nine tenths of what it breaks (not shown: entity damage 0.3)", 3,
                [attr("industrial_tnt", "entity drop rate 0.9")], fill(0, 0, 0, (9, 9, 9), "minecraft:dirt"),
                put(4, 4, 4, "industrial_tnt"), {"blocks": [0, 0, 0, 8, 8, 8, "minecraft:dirt"], "save": "before"},
                put(4, 5, 4, POWER), wait(100), {"blocks": [0, 0, 0, 8, 8, 8, "minecraft:dirt"], "save": "after"},
                {"command": "tp @e[type=item,distance=..40] @s"}, wait(60),
                {"ctl": ["command", "clear @s minecraft:dirt 0"], "save": {"name": "got", "regex": r"(\d+) matching"}},
                check("$got <= $before - $after"), check("$got >= ($before - $after) * 0.8"), area=[10, 10])


def scrap_bonus():
    """The same batbox beside a fabricator with scrap and one without."""
    def fed(x, **state):
        return [put(x, 0, 0, "batbox[facing=east]", energy=10000), put(x + 1, 0, 0, "mass_fabricator", energy=0, **state)]
    return test("scrap makes each EU worth six in a mass fabricator", 3, [attr("mass_fabricator", "while scrap lasts")],
                fed(0), fed(4, state=saved({"scrap": 1000})), wait(20), read(1, 0, 0, "energy", "bare"), read(5, 0, 0, "energy", "fed"),
                check("$bare > 0"), check("$fed >= $bare * 5"), check("$fed <= $bare * 7"), area=[8, 4])


def far_snow():
    """A chilling blueprint (range 50) snows on stone 28 to 47 blocks away, and never past 50."""
    near, past = (28, 0, 28), (52, 0, 52)
    chill = items(item("tfbp_chilling"))
    runs = [[merge(0, 0, 0, energy=100000), wait(400)] for _ in range(4)]
    return test("a terraformer works as far as its blueprint's range (not shown: the other five ranges)", 3,
                [attr("terraformer", "range 25 to 60")], fill(*near, (20, 1, 20), "minecraft:stone"), fill(*past, (8, 1, 8), "minecraft:stone"),
                put(0, 0, 0, "terraformer", energy=100000, Items=chill), runs,
                {"blocks": [28, 1, 28, 47, 1, 47, "minecraft:snow"], "save": "inside"}, {"blocks": [52, 1, 52, 59, 1, 59, "minecraft:snow"], "save": "out"},
                put(0, 0, 0, "minecraft:air"), check("$inside >= 1"), check("$out == 0"), area=[62, 62])


def wet_hole_steps():
    """Twelve dry holes tapped once each: some close and some stay; at 1000 random ticks some fill again."""
    steps = [put(x, 0, 0, "rubber_wood[hole=dry_north]") for x in range(12)]
    steps += [{"give": TREETAP, "count": 12}, {"hold": TREETAP}]
    for x in range(12):
        steps += [{"tp": [x, 0, -1.5]}, {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [x, 0, 0]}, {"use": TREETAP, "on": [x, 0, 0]}, wait(2)]
    steps += [wait(5), {"expect_blocks": [0, 0, 0, 11, 0, 0, "inrustrialcraft_2:rubber_wood[hole=dry_north]", "<12"]},
              {"expect_blocks": [0, 0, 0, 11, 0, 0, "inrustrialcraft_2:rubber_wood[hole=dry_north]", ">=1"]},
              FAST_RANDOM, wait(1200), SLOW_RANDOM,
              {"expect_blocks": [0, 0, 0, 11, 0, 0, "inrustrialcraft_2:rubber_wood[hole=wet_north]", ">=1"]}]
    return steps


def wet_holes(name, level, covers):
    return test(name, level, covers, wet_hole_steps(), area=[14, 4])


SCENARIOS = {
    "barrel": [barrel_ages(), barrel_tapped(), barrel_breaks()],
    "treetap": [wet_holes("a treetap closes a dry hole (not shown: the exact 1/5 chance)", 2,
                          [attr("treetap", "a dry hole closes with chance 1/5 per tap")])],
    "cf_backpack": [cf_pellets("a CF backpack holds 259 pellets (not shown: the 100 EU per spray)", 2,
                               [attr("cf_backpack", "holds 259 CF pellets")])],
    "compressor": [pump_snow("a compressor beside a ready pump", [attr("compressor", "with a ready pump beside it")])],
    "pump": [pump_snow("a pump beside a compressor", [attr("pump", "the compressor beside it turns its water into snow")])],
    "construction_foam": [*foam_not_cube("inrustrialcraft_2:construction_foam", "construction foam", []), foam_walk_through()],
    "construction_foam_wall": [foam_wall_cube([attr("construction_foam_wall", "a cube wall")])],
    "iron_fence": [fences_connect(), fence_boost()],
    "iron_scaffold": [scaffold_holds("iron_scaffold", 5, "an iron scaffold",
                                     [attr("iron_scaffold", "iron scaffold, strength 5")])],
    "scaffold": [scaffold_holds("scaffold", 2, "a wood scaffold", [attr("scaffold", "wood scaffold, strength 2")]),
                 scaffold_fall()],
    "foamed_cable": [foamed_cable_sealed(), foamed_cable_repaint(), foamed_cable_hardens()],
    "filled_fuel_can": [fuel_can_total(), furnace_burns_can()],
    "generator": [generator_wrench("generator", "a generator")],
    "geothermal_generator": [generator_wrench("geothermal_generator", "a geothermal generator")],
    "rubber_wood": [wet_holes("a wet hole closes on a tap and dries back (not shown: the exact 1/5 and 1/200 chances)", 3,
                              [attr("rubber_wood", "a dry hole closes with chance 1/5 per tap and fills")])],
    "scrap_box": [scrap_boxes()],
    "sticky_dynamite": [sticky_sticks()],
    "industrial_tnt": [tnt_drops()],
    "mass_fabricator": [scrap_bonus()],
    "terraformer": [far_snow()],
    "nuke": [test("crafting nukes is on, as in the original's own settings: a nuke has a recipe (not shown: the creative list)", 2, [attr("nuke", "creative list only")],
                  {"ctl": ["command", f"recipe give @s {item('nuke')}"], "expect": "(?i)unlocked|no new recipes"})],
}
