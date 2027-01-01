"""The plain products of the bees and the meads: art, item files, recipes and contracts. Bees, frames, tools and
armour are not here."""
import json

import gen_lib as g
from gen_steps import holds, items, put, saved, sees, test, wait, water

F = "forustry:"
ALL = {e["id"]: e for e in json.loads((g.ROOT / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))["items"]}
WHITE, WAX, DROP = 16777215, "beeswax", "honey_drop"
# EnumHoneyComb: the two layers' colours, and what the centrifuge always gives (None: it takes no such comb)
COMBS = {
    "honey": (15258986, 16752939, WAX), "cocoa": (6766614, 16758315, WAX), "simmering": (9967897, 16758315, "refractory_wax"),
    "stringy": (13155943, 12429630, "propolis"), "frozen": (16383999, 10551295, ""), "dripping": (14448147, 16776960, "honeydew"),
    "silky": (5277959, 14548736, DROP), "parched": (14466579, 16776960, WAX), "mysterious": (1447446, 14719487, "pulsating_propolis"),
    "irradiated": (15400947, 15662848, ""), "powdery": (15000804, WHITE, ""), "reddened": (4915200, 6422759, None),
    "darkened": (3487029, 3402699, None), "omega": (1644825, 7196662, None), "wheaten": (16711567, WHITE, ""),
    "mossy": (2765587, 8296761, WAX), "mellow": (8937472, 16775520, "")}
# id -> its layers (source, texture, colour)
LAYERS = {f"{n}_comb": [("beeCombs.0", "comb_0", a), ("beeCombs.1", "comb_1", b)] for n, (a, b, _) in COMBS.items()}
for name, a, b in (("honey_drop", 15512621, 15255572), ("charged_drop", 8389893, 10225415), ("omega_drop", 1644825, 4885671)):
    LAYERS[name] = [("honeyDrop.0", "honey_drop_0", a), ("honeyDrop.1", "honey_drop_1", b)]
for name, a, b in (("pollen_cluster", 10652197, 10652197), ("crystalline_pollen_cluster", WHITE, 12975871)):
    LAYERS[name] = [("pollen.0", "pollen_0", a), ("pollen.1", "pollen_1", b)]
for name, a in (("propolis", 12956238), ("sticky_propolis", 13012567), ("pulsating_propolis", 2936241), ("silky_propolis", 14548736)):
    LAYERS[name] = [("propolis.0", "propolis", a)]
for name, source in (("honeydew", "honeydew"), ("royal_jelly", "royalJelly"), ("wax_cast", "waxCast")):
    LAYERS[name] = [(source, name, None)]
MEADS = {"beverage_mead_short": (15505945, 1, 0.4), "beverage_mead_curative": (12975871, 1, 0.4), "beverage_mead": (13395456, 10, 2.0)}
for name, (colour, _, _) in MEADS.items():
    LAYERS[name] = [("liquids/glass.bottle", "glass_bottle", WHITE), ("liquids/glass.contents", "glass_contents", colour)]

SURVIVAL, CLEAR = {"command": "gamemode survival @a"}, {"command": "clear @a"}
scenarios = {name: [] for name in LAYERS}


def add(names, only, label, level, *steps):
    """A scenario for `names`, covering their attributes of the level that hold `only`."""
    covers = sorted({a.split(": ", 1)[1] for n in names for a in ALL[n]["attributes"] if a.startswith(f"L{level}: ") and only in a})
    made = {"for": names, **test(label, level, covers, *steps)}
    scenarios[names[0]].append(made)


def have(item, count):
    return {"expect_item": [item if ":" in item else F + item, count]}


def drink(name):
    # As vanilla's drinks: a second and a half, then the empty bottle.
    _, hunger, saturation = MEADS[name]
    return {"components": {
        "minecraft:food": {"nutrition": hunger, "saturation": saturation, "can_always_eat": True},
        "minecraft:consumable": {"animation": "drink", "sound": "minecraft:entity.generic.drink", "has_consume_particles": False},
        "minecraft:use_remainder": {"id": "minecraft:glass_bottle", "count": 1}}}


sprites = {}
for name, layers in LAYERS.items():
    refs = [g.art(source, texture, kind="item") for source, texture, _ in layers]
    sprites[name] = refs[0]
    g.item(name, ALL[name]["name"], layers[0][1], **(drink(name) if name in MEADS else {}))
    if layers[0][2] is None:
        continue
    g.write(g.ASSETS / f"models/item/{name}.json", {"parent": "minecraft:item/generated",
            "textures": {f"layer{n}": f"{F}item/{texture}" for n, (_, texture, _) in enumerate(layers)}})
    g.write(g.ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{F}item/{name}",
            "tints": [{"type": "minecraft:constant", "value": colour} for _, _, colour in layers]}})

g.recipe("wax_cast", ["###", "# #", "###"], {"#": F + WAX})
FOOD = {"#": F + DROP}
g.recipe("honeyed_slice", ["###", "#X#", "###"], {**FOOD, "X": "minecraft:bread"}, count=4)
g.recipe("honey_pot", ["# #", " X ", "# #"], {**FOOD, "X": F + "wax_capsule_empty"})
g.recipe("ambrosia", ["#Y#", "XXX", "###"], {"#": F + "honeydew", "X": F + "royal_jelly", "Y": F + "wax_capsule_empty"})
g.recipe("infuser", ["X", "#", "X"], {"#": "#c:ingots/iron", "X": "#c:ingots/bronze"})
g.recipe("pulsating_mesh", ["# #", " # ", "# #"], {"#": F + "pulsating_propolis"})
g.recipe("slime_ball", ["#X#"] * 3, {"#": F + "propolis", "X": F + "pollen_cluster"}, result="minecraft:slime_ball")
g.recipe("glistering_melon_slice", ["#X#", "#Y#", "#X#"], {**FOOD, "X": F + "honeydew", "Y": "minecraft:melon_slice"},
         result="minecraft:glistering_melon_slice")
g.recipe("torch_from_beeswax", ["#", "#", "Y"], {"#": F + WAX, "Y": "minecraft:stick"}, count=3, result="minecraft:torch")
g.shapeless("candle_washed", [F + "candle"], result="candle")
for tag, *members in (("drops/honey", DROP), ("drops/honeydew", "honeydew"), ("drops/royal_jelly", "royal_jelly"),
                      ("propolis", "propolis", "sticky_propolis", "pulsating_propolis", "silky_propolis"),
                      ("pollen", "pollen_cluster", "crystalline_pollen_cluster"),
                      ("combs", *[n for n in LAYERS if n.endswith("_comb")])):
    g.tag(f"{'c' if tag.startswith('drops') else 'forustry'}/tags/item/{tag}", *members)

plain = [n for n in LAYERS if n not in MEADS]
for at in range(0, len(plain), 10):
    some = plain[at:at + 10]
    add(some, "stack 64", f"bee products stack to 64, {at // 10 + 1}", 2, SURVIVAL,
        [[CLEAR, {"give": F + n, "count": 65}, {"expect_slot": [0, F + n, "==64"]}, {"expect_slot": [1, F + n, "==1"]}] for n in some])
combs = [n for n in plain if n.endswith("_comb")]
add(combs, "variant", "combs keep their kinds in a chest", 5, put(0, 0, 0, "minecraft:chest", Items=items(*[F + n for n in combs])),
    {"reload_chunk": True}, wait(5), [holds(0, 0, 0, F + n, "==1") for n in combs])
spun = [n for n in combs if COMBS[n[:-5]][2] is not None]
for at in range(0, len(spun), 5):
    some = spun[at:at + 5]
    add(some, "centrifuge", f"the centrifuge spins combs, {at // 5 + 1}", 6,
        [put(2 * x, 0, 0, "centrifuge", Items=items((F + n, 2)), energy=6000) for x, n in enumerate(some)], wait(115),
        [[holds(2 * x, 0, 0, F + n, "==1")] + ([holds(2 * x, 0, 0, F + COMBS[n[:-5]][2])] if COMBS[n[:-5]][2] else [])
         for x, n in enumerate(some)])
drops = ["honey_drop", "charged_drop", "omega_drop"]
add(drops, "dropHoney", "the squeezer takes honey drops alone", 6,
    [put(2 * x, 0, 0, "squeezer", Items=items((F + n, 2)), energy=6000) for x, n in enumerate(drops)], wait(70),
    holds(0, 0, 0, F + DROP, "==1"), sees(0, 0, 0, r'fluid_honey"?[^}]*\b100\b'), [holds(2 * x, 0, 0, F + drops[x], "==2") for x in (1, 2)])
P, J, C, W = "minecraft:oak_planks", F + "royal_jelly", F + "pollen_cluster", F + WAX
add(["pollen_cluster"], "itemPollen", "scented paneling takes pollen", 6,
    put(0, 0, 0, "carpenter", energy=6000, fluids=water(500, F + "fluid_honey"),
        Items='[' + ",".join(f'{{Slot:{12 + n}b,id:"{i}",count:{k}}}' for n, (i, k) in enumerate(((P, 3), (J, 1), (C, 1), (W, 2)))) + ']',
        state=saved({"grid": ["", J, "", P, P, P, W, C, W]})),
    [[wait(50), {"command": 'data merge block {x} {y} {z} {energy:6000}'}] for _ in range(5)], wait(30),
    holds(0, 0, 0, F + "scented_paneling", "==1"), holds(0, 0, 0, C, "==0"))
for name, (_, hunger, _) in MEADS.items():
    text = f"{name} is drunk and leaves its bottle"
    steps = [SURVIVAL, CLEAR, {"give": F + name, "count": 1}, {"hold": F + name}, {"use_item": 2}, wait(5),
             have(name, "==0"), have("minecraft:glass_bottle", "==1")]
    add([name], "drunk", text, 2, steps)
    add([name], "drink", f"{name} is a drink", 1, steps)

for name in LAYERS:
    g.contract(name, scenarios[name], type="item", id=name, java=ALL[name].get("java"), sprite=sprites[name], max_stack=64)
print(f"{len(LAYERS)} items, {sum(map(len, scenarios.values()))} scenarios")
