"""Forustry's core items and crates: contracts, content, art, hand recipes and scenarios.
Behaviour that needs a hook (wrench, pipette, kits, crates' right-click, tool remnants, soldering iron, infuser)
is only tested here, from the original's numbers."""

import json
import shutil

import gen_lib as g
from gen_steps import check, holds, put, saved, scoop, sees, shows, test, use, wait, water

M = g.MOD
F = f"{M}:"
features = json.loads((g.ROOT / f"planning/mods/{M}.features.json").read_text(encoding="utf-8"))
ALL = {x["id"]: x for x in features["items"]}
ids = list(ALL)
MINE = ids[ids.index("fertilizer_bio"):ids.index("fruit_papaya") + 1]
MINE += [i for i in ids if i not in MINE and (i in ("peat", "bituminous_peat", "crate", "honeyed_slice", "honey_pot",
                                                    "ambrosia", "infuser") or i.startswith("crated_"))]
OWN = [i for i in MINE if not ALL[i].get("shared_with")]


def c(path):
    return f"#c:{path}"


# ---- art: id -> (original sprite, layer1 sprite or None, tints)
TUBES = {"copper": 14923662, "tin": 15137023, "bronze": 14533238, "iron": 13421772, "gold": 16777099,
         "diamond": 9237987, "obsidian": 8809408, "blaze": 14247424, "rubber": 4473924, "emerald": 52289,
         "apatite": 5741785, "lapis": 1857478, "ender": 3386797}
TUBE_PRIMARY = {"blaze": 16775294, "ender": 2446945}  # layer0; white for the others
BOARDS = {"basic": (7196662, 1), "enhanced": (13335602, 2), "refined": (13224393, 3), "intricate": (14863211, 4)}
SOURCE = {"ingot_tin": "ingotTin", "ingot_bronze": "ingotBronze", "fertilizer_bio": "fertilizerBio", "fertilizer_compound": "fertilizerCompound", "carton": "carton",
          "broken_bronze_pickaxe": "brokenBronzePickaxe", "broken_bronze_shovel": "brokenBronzeShovel",
          "bronze_pickaxe": "bronzePickaxe", "bronze_shovel": "bronzeShovel", "kit_shovel": "kitShovel",
          "kit_pickaxe": "kitPickaxe", "sturdy_casing": "sturdyMachine", "hardened_casing": "hardenedMachine",
          "impregnated_casing": "impregnatedCasing", "gear_bronze": "gearBronze", "gear_copper": "gearCopper",
          "gear_tin": "gearTin", "soldering_iron": "solderingIron", "spectacles": "spectacles",
          "mouldy_wheat": "mouldyWheat", "decaying_wheat": "decayingWheat", "iodine_capsule": "iodineCapsule",
          "impregnated_stick": "oakStick", "wood_pulp": "woodPulp", "refractory_wax": "refractoryWax",
          "pulsating_dust": "pulsatingDust", "pulsating_mesh": "pulsatingMesh", "silk_wisp": "silkWisp",
          "woven_silk": "wovenSilk", "dissipation_charge": "dissipationCharge", "ice_shard": "iceShard",
          "scented_paneling": "scentedPaneling", "bituminous_peat": "bituminousPeat", "honeyed_slice": "honeyedSlice",
          "honey_pot": "honeyPot", "pipette": "pipette.0", "crate": "crate"}
FRUITS = ["cherry", "walnut", "chestnut", "lemon", "plum", "dates", "papaya"]
COMBS = {"honeycombs": ("honey_comb", 15258986, 16752939), "cocoa_comb": ("cocoa_comb", 6766614, 16758315),
         "simmering_combs": ("simmering_comb", 9967897, 16758315), "stringy_combs": ("stringy_comb", 13155943, 12429630),
         "frozen_combs": ("frozen_comb", 16383999, 10551295), "dripping_combs": ("dripping_comb", 14448147, 16776960),
         "silky_combs": ("silky_comb", 5277959, 14548736), "parched_combs": ("parched_comb", 14466579, 16776960),
         "mysterious_combs": ("mysterious_comb", 1447446, 14719487), "powdery_combs": ("powdery_comb", 15000804, 16777215),
         "wheaten_combs": ("wheaten_comb", 16711567, 16777215), "mossy_combs": ("mossy_comb", 2765587, 8296761),
         "mellow_combs": ("mellow_comb", 8937472, 16775520)}

# ---- crate contents: suffix -> (item packed and unpacked, inner icon [(texture, tint)])
MC = "minecraft:"


def vanilla(item, kind="item", texture=None):
    return f"{MC}{item}", [(f"{MC}{kind}/{texture or item}", None)]


def copied(path, name):
    """An original sprite used only inside a crate."""
    out = g.ASSETS / f"textures/item/{name}.png"
    if g.replaced(out):
        return f"{F}item/{name}"
    out.parent.mkdir(parents=True, exist_ok=True)
    file = g.NEW / f"{path}.png"
    shutil.copyfile(file, out)
    g.mapped("copies", {"from": file.relative_to(g.ROOT).as_posix(),
                        "out": out.relative_to(g.ROOT / "mods" / M).as_posix(), "origin": "original"})
    return f"{F}item/{name}"


def ours(item, texture=None, tint=None):
    return F + item, [(f"{F}item/{texture or item}", tint)]


CONTENTS = {
    "peat": ours("peat"), "apatite": ours("apatite"), "fertilizer": ours("fertilizer_compound"), "mulch": ours("mulch"),
    "phosphor": ours("phosphor"), "ash": ours("ash"), "beeswax": ours("beeswax"), "refractory_wax": ours("refractory_wax"),
    "tin": ours("ingot_tin"),
    "copper": vanilla("copper_ingot"),
    "bronze": ours("ingot_bronze"),
    "humus": (F + "soil_humus", [(copied("blocks/soil/humus", "crate_humus"), None)]),
    "bogearth": (F + "soil_bog_earth", [(copied("blocks/soil/bog", "crate_bog_earth"), None)]),
    "wheat": vanilla("wheat"), "cookies": vanilla("cookie"), "redstone": vanilla("redstone"),
    "lapis": vanilla("lapis_lazuli"), "reeds": vanilla("sugar_cane"), "clay": vanilla("clay_ball"),
    "glowstone": vanilla("glowstone_dust"), "apples": vanilla("apple"), "netherwart": vanilla("nether_wart"),
    "charcoal": vanilla("charcoal"), "coal": vanilla("coal"), "seeds": vanilla("wheat_seeds"),
    "potatoes": vanilla("potato"), "carrots": vanilla("carrot"), "wood": vanilla("oak_log", "block"),
    **{f"{w}_wood": vanilla(f"{w}_log", "block") for w in ("spruce", "birch", "jungle", "acacia", "dark_oak")},
    **{n: vanilla(n, "block") for n in ("cobblestone", "dirt", "stone", "sand", "red_sand", "obsidian", "netherrack",
                                        "sandstone", "gravel")},
    "podzol": vanilla("podzol", "block", "podzol_side"), "brick": vanilla("bricks", "block"),
    "cacti": vanilla("cactus", "block", "cactus_side"), "soulsand": vanilla("soul_sand", "block"),
    "netherbrick": vanilla("nether_bricks", "block"), "mycelium": vanilla("mycelium", "block", "mycelium_side"),
    "saplings": vanilla("oak_sapling", "block"),
    **{f"{w}_sapling": vanilla(f"{w}_sapling", "block") for w in ("spruce", "birch", "jungle", "acacia", "dark_oak")},
    **{n: (F + full, [(copied("items/pollen.0", "crate_pollen_0"), a), (copied("items/pollen.1", "crate_pollen_1"), b)])
       for n, full, a, b in (("pollen", "pollen_cluster", 10652197, 10652197),
                             ("crystalline_pollen", "crystalline_pollen_cluster", 16777215, 12975871))},
    "propolis": (F + "propolis", [(copied("items/propolis.0", "crate_propolis"), 12956238)]),
    "honeydew": (F + "honeydew", [(copied("items/honeydew", "crate_honeydew"), None)]),
    "royal_jelly": (F + "royal_jelly", [(copied("items/royalJelly", "crate_royal_jelly"), None)]),
    **{n: (F + full, [(copied("items/beeCombs.0", "crate_comb_0"), a), (copied("items/beeCombs.1", "crate_comb_1"), b)])
       for n, (full, a, b) in COMBS.items()},
    **{f: ours(f"fruit_{f}") for f in FRUITS},
}
CRATED = [i for i in OWN if i.startswith("crated_")]
INNER = {i: CONTENTS[i[len("crated_"):]][0] for i in CRATED}

# ---- what an item is beyond a flat icon of 64
HANDHELD = ("wrench", "pipette", "bronze_pickaxe", "bronze_shovel")


def tool_data(kind):
    return {"template": f"minecraft:iron_{kind}", "components": {
        "minecraft:max_damage": 200,
        "minecraft:attribute_modifiers": [],
        "minecraft:weapon": {"item_damage_per_attack": 0},
        "!minecraft:repairable": {},
        "minecraft:tool": {"rules": [
            {"blocks": "#minecraft:incorrect_for_diamond_tool", "correct_for_drops": False},
            {"blocks": f"#minecraft:mineable/{kind}", "correct_for_drops": True, "speed": 6.0}]}}}


def food(nutrition, saturation, *, drink=False, always=False, glint=False, effects=None):
    eat = {"animation": "drink", "sound": "minecraft:entity.generic.drink", "has_consume_particles": False} if drink else {}
    if effects:
        eat["on_consume_effects"] = [{"type": "minecraft:apply_effects", "effects": effects, "probability": 1.0}]
    return {"components": {
        "minecraft:food": {"nutrition": nutrition, "saturation": saturation, **({"can_always_eat": True} if always else {})},
        "minecraft:consumable": eat,
        **({"minecraft:enchantment_glint_override": True} if glint else {})}}


# id -> (nutrition, saturation points = 2 * nutrition * modifier)
FOODS = {"honeyed_slice": (8, 9.6), "honey_pot": (2, 0.8), "ambrosia": (8, 9.6),
         **{f"fruit_{f}": (1, 0.4) for f in FRUITS}}
FUEL = {"peat": 2000, "bituminous_peat": 4200}
DATA = {
    "bronze_pickaxe": tool_data("pickaxe"), "bronze_shovel": tool_data("shovel"),
    "fertilizer_compound": {"template": "minecraft:bone_meal"},  # the template carries bone meal's use
    "soldering_iron": {"components": {"minecraft:max_damage": 5}},
    "spectacles": {"components": {"minecraft:max_damage": 100,
                                  "minecraft:equippable": {"slot": "head", "asset_id": F + "naturalist"}}},
    "honeyed_slice": food(8, 9.6), "honey_pot": food(2, 0.8, drink=True),
    "ambrosia": food(8, 9.6, drink=True, always=True, glint=True,
                     effects=[{"id": "minecraft:regeneration", "duration": 40, "amplifier": 0}]),
    **{f"fruit_{f}": food(1, 0.4) for f in FRUITS},
    **{i: {"components": {"minecraft:cooking_fuel": {"burn_time": t, "speed_multiplier": 1.0}}} for i, t in FUEL.items()},
}
USE = {"fertilizer_compound": "right-click a block: bone meal, one consumed",
       "wrench": "right-click a block: rotates it around the clicked side",
       "pipette": "right-click a tank: takes up to 1000 mB of one fluid, or gives it back",
       "kit_pickaxe": "right-click: one kit consumed, a bronze pickaxe drops at the player",
       "kit_shovel": "right-click: one kit consumed, a bronze shovel drops at the player",
       "soldering_iron": "right-click: opens the soldering GUI (6 slots)",
       "infuser": "right-click: opens the infuser GUI (6 slots)",
       "spectacles": "right-click: worn in the helmet slot",
       **{i: "right-click: eaten" for i in FOODS},
       **{i: f"right-click: takes 1 crate and drops 9 {INNER[i]} with a 40-tick pickup delay" for i in CRATED}}

# ---- content
sprites = {}
for name in OWN:
    entry = ALL[name]
    stack = 1 if name in ("soldering_iron", "infuser") else entry.get("stack") or 64  # `ItemWithGui`
    layers, tints = None, None
    if name.startswith("electron_tube_"):
        metal = name[len("electron_tube_"):]
        layers = [("thermionicTubes.0", "electron_tube_0"), ("thermionicTubes.1", "electron_tube_1")]
        tints = [TUBE_PRIMARY.get(metal, 16777215), TUBES[metal]]
    elif name.startswith("circuit_board_"):
        layers = [("chipsets.0", "circuit_board_0"), ("chipsets.1", "circuit_board_1")]
        tints = [1644825, BOARDS[name[len("circuit_board_"):]][0]]
    if name == "research_note":
        sprite_ref, texture = "minecraft:item/paper", None
    elif layers:
        refs = [g.art(source, out, kind="item") for source, out in layers]
        sprite_ref, texture = refs[0], layers[0][1]
    else:
        if name.startswith("crated_"):
            source, texture = "crate-filled", "crate_filled"
        elif name.startswith("fruit_"):
            source, texture = f"fruits/{name[6:]}", name
        else:
            source, texture = SOURCE.get(name, name), name
        sprite_ref = g.art(source, texture, kind="item")
    g.item(name, entry["name"], texture or name, max_stack=stack, **DATA.get(name, {}))
    model = g.ASSETS / f"models/item/{name}.json"
    if name == "research_note":
        g.write(model, {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/paper"}})
    if name in HANDHELD:
        g.write(model, {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{F}item/{texture}"}})
    if layers:
        g.write(model, {"parent": "minecraft:item/generated",
                        "textures": {f"layer{n}": f"{F}item/{out}" for n, (_, out) in enumerate(layers)}})
        g.write(g.ASSETS / f"items/{name}.json", {"model": {
            "type": "minecraft:model", "model": f"{F}item/{name}",
            "tints": [{"type": "minecraft:constant", "value": v} for v in tints]}})
    sprites[name] = (sprite_ref, stack)

# pipette: the filled sprite once a hook has written the fluid onto the stack
sprites["pipette"] = ([sprites["pipette"][0], g.art("pipette.1", "pipette_filled", kind="item")], 1)
g.write(g.ASSETS / "models/item/pipette_filled.json",
        {"parent": "minecraft:item/handheld", "textures": {"layer0": F + "item/pipette_filled"}})
g.write(g.ASSETS / "items/pipette.json", {"model": {
    "type": "minecraft:condition", "property": "minecraft:has_component", "component": "minecraft:custom_data",
    "on_true": {"type": "minecraft:model", "model": F + "item/pipette_filled"},
    "on_false": {"type": "minecraft:model", "model": F + "item/pipette"}}})

# spectacles on the head
worn = g.ASSETS / "textures/entity/equipment/humanoid/naturalist.png"
if not g.replaced(worn):
    worn.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(g.NEW / "items/naturalist_armor_1.png", worn)
    g.mapped("copies", {"from": (g.NEW / "items/naturalist_armor_1.png").relative_to(g.ROOT).as_posix(),
                        "out": worn.relative_to(g.ROOT / "mods" / M).as_posix(), "origin": "original"})
g.write(g.ASSETS / "equipment/naturalist.json", {"layers": {"humanoid": [{"texture": F + "naturalist"}]}})

# crated_*: the filled crate with its content at half size on top (x 3..11, y 4..12, as RenderCrateItem puts it)
# shortcut: a block inside is drawn as one flat face, not the original's little cube.
for name in CRATED:
    layers = CONTENTS[name[7:]][1]
    elements = []
    for n in range(len(layers)):
        face = {"texture": f"#layer{n}", "uv": [0, 0, 16, 16], **({"tintindex": n} if layers[n][1] is not None else {})}
        elements.append({"from": [3, 4, 7.4 - n / 100], "to": [11, 12, 8.6 + n / 100],
                         "faces": {"north": face, "south": face}})
    inner = f"crate_inner/{name[7:]}"
    g.write(g.ASSETS / f"models/item/{inner}.json", {
        "parent": "minecraft:item/generated",
        "textures": {**{f"layer{n}": t for n, (t, _) in enumerate(layers)}, "particle": layers[0][0]},
        "elements": elements})
    part = {"type": "minecraft:model", "model": f"{F}item/{inner}"}
    if any(tint is not None for _, tint in layers):
        part["tints"] = [{"type": "minecraft:constant", "value": 16777215 if t is None else t} for _, t in layers]
    g.write(g.ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:composite", "models": [
        {"type": "minecraft:model", "model": f"{F}item/{name}"}, part]}})

# contract_check reads 8-bit PNGs only; several originals are 4-bit
from PIL import Image

for entry in [*g.NOTED["copies"].values()]:
    out = g.ROOT / "mods" / M / entry["out"]
    Image.open(out).convert("RGBA").save(out)

# ---- tags
for path, members in {
        "c/tags/item/gems/apatite": ["apatite"], "c/tags/item/gems": ["apatite"], "c/tags/item/dusts/ash": ["ash"],
        "c/tags/item/pulp_wood": ["wood_pulp"],
        "c/tags/item/ingots": ["ingot_tin", "ingot_bronze"], "c/tags/item/ingots/tin": ["ingot_tin"],
        "c/tags/item/ingots/bronze": ["ingot_bronze"], "c/tags/item/waxes/beeswax": ["beeswax"],
        "c/tags/item/gears": ["gear_bronze", "gear_copper", "gear_tin"],
        **{f"c/tags/item/gears/{m}": [f"gear_{m}"] for m in ("bronze", "copper", "tin")},
        "c/tags/item/tools/wrench": ["wrench"], "c/tags/item/foods/fruit": [f"fruit_{f}" for f in FRUITS],
        **{f"c/tags/item/crops/{'date' if f == 'dates' else f}": [f"fruit_{f}"] for f in FRUITS},
        "minecraft/tags/item/pickaxes": ["bronze_pickaxe"], "minecraft/tags/item/shovels": ["bronze_shovel"]}.items():
    g.tag(path, *members)

# ---- hand recipes
BRONZE, STICK, DIRT = c("ingots/bronze"), "minecraft:stick", "minecraft:dirt"
g.shapeless("ingot_bronze", [c("ingots/tin")] + ["minecraft:copper_ingot"] * 3, count=4)
g.recipe("can_empty", [" # ", "# #"], {"#": c("ingots/tin")}, count=10)
g.recipe("wax_capsule_empty", ["###"], {"#": F + "beeswax"}, count=3)
g.recipe("refractory_empty", ["###"], {"#": F + "refractory_wax"}, count=3)
g.recipe("sturdy_casing", ["###", "# #", "###"], {"#": BRONZE})
g.recipe("gear_bronze", [" # ", "#X#", " # "], {"#": BRONZE, "X": "minecraft:copper_ingot"})
g.recipe("gear_tin", [" # ", "#X#", " # "], {"#": c("ingots/tin"), "X": "minecraft:copper_ingot"})
g.recipe("gear_copper", [" # ", "#X#", " # "], {"#": "minecraft:copper_ingot", "X": "minecraft:copper_ingot"})
g.recipe("bronze_pickaxe", [" X ", " X ", "###"], {"#": BRONZE, "X": STICK})
g.recipe("bronze_shovel", [" X ", " X ", " # "], {"#": BRONZE, "X": STICK})
g.shapeless("kit_pickaxe", [F + "bronze_pickaxe", F + "carton"])
g.shapeless("kit_shovel", [F + "bronze_shovel", F + "carton"])
g.recipe("spectacles", [" X ", "Y Y"], {"X": BRONZE, "Y": "#c:glass_panes"})
g.recipe("wrench", ["# #", " # ", " # "], {"#": BRONZE})
g.recipe("fertilizer_bio_from_wheat", [" X ", "X#X", " X "], {"#": DIRT, "X": "minecraft:wheat"}, count=2,
         result="fertilizer_bio")
g.recipe("fertilizer_bio_from_ash", [" X ", "X#X", " X "], {"#": DIRT, "X": c("dusts/ash")}, result="fertilizer_bio")
g.recipe("fertilizer_compound_from_apatite", [" # ", " X ", " # "], {"#": "#minecraft:sand", "X": c("gems/apatite")},
         count=6, result="fertilizer_compound")
g.recipe("fertilizer_compound_from_ash", ["###", "#X#", "###"], {"#": c("dusts/ash"), "X": c("gems/apatite")},
         count=10, result="fertilizer_compound")
g.recipe("bituminous_peat", [" # ", "XYX", " # "], {"#": c("dusts/ash"), "X": F + "peat", "Y": F + "propolis"})
g.recipe("pipette", ["  #", " X ", "X  "], {"X": "#c:glass_panes", "#": "#minecraft:wool"})
g.shapeless("apatite_from_block", [F + "block_apatite"], count=9, result="apatite")
# the result is vanilla's, which recipe() can't name
g.write(g.DATA / "recipe/string_from_silk_wisp.json", {
    "type": "minecraft:crafting_shaped", "pattern": ["#", "#", "#"], "key": {"#": F + "silk_wisp"},
    "result": {"id": "minecraft:string", "count": 1}})
for name, source, result, xp in (("ash_from_peat", "peat", "ash", 0),):
    g.write(g.DATA / f"recipe/{name}.json", {"type": "minecraft:smelting", "ingredient": F + source,
                                             "result": {"id": F + result}, "experience": xp})

# ---- scenarios
SCENARIOS = {}


def attrs(name, level):
    return [a.split(": ", 1)[1] for a in ALL[name].get("attributes", []) if a.startswith(f"L{level}: ")]


def add(label, level, names, *steps, only=None, area=None):
    """One scenario for `names`, covering their attributes of this level (those holding `only`, if given)."""
    names = [n for n in names if n in OWN]
    covers = sorted({a for n in names for a in attrs(n, level) if only is None or only in a})
    if not covers:
        return
    made = {**test(label, level, covers, *steps, area=area), "for": names}
    SCENARIOS.setdefault(names[0], []).append(made)


def chunks(names, size):
    return [names[i:i + size] for i in range(0, len(names), size)]


SURVIVAL = {"command": "gamemode survival @a"}
CLEAR = {"command": "clear @a"}


def held(item):
    return {"hold": item if ":" in item else F + item}


def have(item, count):
    return {"expect_item": [item if ":" in item else F + item, count]}


def give(item, count=1):
    return {"give": item if ":" in item else F + item, "count": count}


def click(slot, right=False, shift=False):
    return {"click_slot": slot, **({"right": True} if right else {}), **({"shift": True} if shift else {})}


def slot(n, item, count="==1"):
    return {"expect_slot": [n, item if ":" in item else F + item, count]}


def command(text, expect):
    return {"ctl": ["command", text], "expect": expect}


def inventory(regex):
    return {"ctl": ["inventory"], "expect": regex}


USED = {"use_item": 0.2}


def stacks(at):
    """{slot: (id, count)} as a container saves it."""
    return "[" + ",".join(f'{{Slot:{n}b,id:"{i}",count:{k}}}' for n, (i, k) in sorted(at.items())) + "]"


def crafted(name, grid, result, count=None, x=0):
    """A crafter turns `grid` into `result` in the chest under it."""
    cells = {n: (i, 1) for n, i in enumerate(grid) if i}
    return [put(x, 0, 0, "minecraft:chest"), put(x, 1, 0, "minecraft:crafter[orientation=down_north]", Items=stacks(cells)),
            wait(4), put(x + 1, 1, 0, "minecraft:redstone_block"), wait(12),
            holds(x, 0, 0, result, f"=={count}" if count else ">=1")]


def carpenter(x, z, grid, items, fluid=None, mb=10000, box=None):
    """A charged carpenter with this ghost grid, these ingredients (and box in slot 9) and this fluid."""
    at = {12 + n: stack for n, stack in enumerate(items)}
    if box:
        at[9] = (box, 1)
    nbt = {"Items": stacks(at), "energy": 4000, "state": saved({"grid": (grid + [""] * 9)[:9]})}
    if fluid:
        nbt["fluids"] = water(mb, fluid)
    return put(x, 0, z, "carpenter", **nbt)


def work(ticks, *places):
    """Waits for carpenters, refilling before 4000 RF run out (306 RF every 5 ticks)."""
    steps = []
    while ticks > 60:
        steps += [wait(60)] + [{"ctl": ["command", "data merge block {x} {y} {z} {energy:4000}"], "at": [x, 0, z]}
                               for x, z in places]
        ticks -= 60
    return steps + [wait(ticks + 45)]  # a recipe is looked up every 20 ticks


def carp(label, names, time, grid, results, *, fluid=None, box=None, only=None):
    """One carpenter craft of the original: `time` units of 5 ticks."""
    need = {}
    for cell in grid:
        if cell:
            need[cell] = need.get(cell, 0) + 1
    add(label, 3 if any(attrs(n, 3) for n in names) else 2, names,
        carpenter(0, 0, grid, list(need.items()), fluid, box=box), work(time * 5, (0, 0)),
        [holds(0, 0, 0, item, f"=={count}") for item, count in results.items()], only=only)


# plain items the carpenter uses or makes
W, SEED = "minecraft:water", F + "fluid_seed_oil"
LOG, DIA = "minecraft:oak_log", "minecraft:diamond"
OUR_BRONZE = F + "ingot_bronze"


def g9(rows, key):
    return [key.get(ch, "") for row in rows for ch in row.ljust(3)]


ring = ["###", "# #", "###"]
carp("carpenter impregnates a casing", ["impregnated_casing"], 50, g9(ring, {"#": LOG}), {F + "impregnated_casing": 1},
     fluid=SEED)
carp("carpenter impregnates sticks", ["impregnated_stick"], 10, g9(["#", "#"], {"#": LOG}), {F + "impregnated_stick": 2},
     fluid=SEED)
carp("carpenter pulps a log", ["wood_pulp"], 5, g9(["#"], {"#": LOG}), {F + "wood_pulp": 4}, fluid=W, only="carpenter output")
carp("carpenter folds wood pulp into cartons", ["wood_pulp", "carton"], 5, g9([" # ", "# #", " # "], {"#": F + "wood_pulp"}),
     {F + "carton": 2}, fluid=W)
carp("carpenter hardens a sturdy casing", ["hardened_casing", "sturdy_casing"], 75,
     g9(["# #", " Y ", "# #"], {"#": DIA, "Y": F + "sturdy_casing"}), {F + "hardened_casing": 1}, fluid=W)
for kit, rows in (("kit_pickaxe", ["###", " X ", " X "]), ("kit_shovel", [" # ", " X ", " X "])):
    carp(f"carpenter boxes a {kit}", ["carton", kit], 20, g9(rows, {"#": OUR_BRONZE, "X": STICK}), {F + kit: 1},
         box=F + "carton", only="carton")
for broken, n in (("broken_bronze_pickaxe", 2), ("broken_bronze_shovel", 1)):
    carp(f"carpenter recycles a {broken}", [broken], 20, [F + broken], {OUR_BRONZE: n})
carp("carpenter makes humus of mulch", ["mulch"], 5, g9(["###", "#X#", "###"], {"#": DIRT, "X": F + "mulch"}),
     {F + "soil_humus": 9}, fluid=W)
carp("carpenter makes a mesh of pulsating dust", ["pulsating_dust", "pulsating_mesh"], 100,
     g9([" # ", "###", " # "], {"#": F + "pulsating_dust"}), {"minecraft:ender_pearl": 1})
carp("carpenter weaves silk", ["silk_wisp", "woven_silk"], 10, [F + "silk_wisp"] * 9, {F + "woven_silk": 1}, fluid=W)
for charge, comb, drop, name in (("iodine_capsule", "pollen_cluster", "honey_drop", "iodine"),
                                 ("dissipation_charge", "royal_jelly", "honeydew", "dissipation")):
    carp(f"carpenter fills a {name} charge", [charge], 5,
         g9(["Z#Z", "#Y#", "X#X"], {"#": F + comb, "X": "minecraft:gunpowder", "Y": F + "can_empty", "Z": F + drop}),
         {F + charge: 1}, fluid=W)

# hand recipes
def hand(label, level, names, rows, key, result, count=1, *, only=None):
    cells = (g9(rows, key) + [""] * 9)[:9]
    add(label, level, names, crafted(label, cells, result, count), only=only)


hand("silk wisps twist into string", 2, ["silk_wisp"], ["#", "#", "#"], {"#": F + "silk_wisp"}, "minecraft:string")
hand("compost from wheat grows humus", 2, ["fertilizer_bio"], ["###", "#X#", "###"],
     {"#": DIRT, "X": F + "fertilizer_bio"}, F + "soil_humus", 8)
hand("fertilizer from apatite and sand", 3, ["fertilizer_compound"], [" # ", " X ", " # "],
     {"#": "minecraft:sand", "X": F + "apatite"}, F + "fertilizer_compound", 6)
hand("ash and apatite make fertilizer", 4, ["ash", "apatite"], ["###", "#X#", "###"],
     {"#": F + "ash", "X": F + "apatite"}, F + "fertilizer_compound", 10, only="ore dictionary")
hand("bees' bituminous peat", 3, ["bituminous_peat"], [" # ", "XYX", " # "],
     {"#": F + "ash", "X": F + "peat", "Y": F + "propolis"}, F + "bituminous_peat")

# ore dictionary names are c: tags
for name, tag in {"apatite": "gems/apatite", "ash": "dusts/ash", "wood_pulp": "pulp_wood", "beeswax": "waxes/beeswax",
                  "ingot_tin": "ingots/tin", "ingot_bronze": "ingots/bronze",
                  **{f"gear_{m}": f"gears/{m}" for m in ("bronze", "copper", "tin")},
                  **{f"fruit_{f}": f"crops/{'date' if f == 'dates' else f}" for f in FRUITS}}.items():
    add(f"{name} is in its shared tag", 4, [name], held(name),
        command(f"execute if items entity @p weapon.mainhand #c:{tag}", "Test passed"), only="ore dictionary")

# apatite, peat and fuels
add("apatite ore smelts to apatite", 4, ["apatite"],
    put(0, 0, 0, "minecraft:furnace", Items=stacks({0: (F + "ore_apatite", 1), 1: ("minecraft:coal", 1)})), wait(230),
    holds(0, 0, 0, F + "apatite", "==1"), only="smelts to it")
add("peat smelts to ash", 4, ["ash"],
    put(0, 0, 0, "minecraft:furnace", Items=stacks({0: (F + "peat", 1), 1: ("minecraft:coal", 1)})), wait(230),
    holds(0, 0, 0, F + "ash", "==1"), only="smelted from peat")
add("apatite ore drops apatite", 2, ["apatite"], SURVIVAL, put(0, 0, 0, "ore_apatite"), held("minecraft:iron_pickaxe"),
    {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30), have("apatite", ">=2"))
add("apatite stacks to 64", 5, ["apatite"], give("apatite", 64), wait(5), slot(0, "apatite", "==64"))
for name, ticks in FUEL.items():
    add(f"{name} fuels a furnace for {ticks} ticks", 3, [name],
        put(0, 0, 0, "minecraft:furnace", Items=stacks({0: ("minecraft:raw_iron", 8), 1: (F + name, 1)})), wait(5),
        sees(0, 0, 0, rf"lit_total_time\D+{ticks}\b"), only="furnace fuel")
    engine = [put(0, 0, 0, "engine_peat", Items=stacks({0: (F + name, 2)})), put(1, 0, 0, "minecraft:redstone_block"),
              wait(100), holds(0, 0, 0, F + name, "==1")]
    add(f"the peat engine burns {name}", 2, [name], engine, only="Peat-fired Engine")
    add(f"the peat engine takes one {name} at a time", 3, [name], engine, only="engine's fuel slot")
add("a hopper feeds peat to the engine", 6, ["peat"], put(0, 0, 0, "engine_peat"),
    put(1, 0, 0, "minecraft:redstone_block"),
    put(0, 1, 0, "minecraft:hopper[facing=down]", Items=stacks({0: (F + "peat", 1)})), wait(60),
    holds(0, 1, 0, F + "peat", "==0"), sees(0, 0, 0, "peat|[Bb]urn"))
add("peat soil drops peat and dirt", 2, ["peat"], SURVIVAL, put(0, 0, 0, "soil_peat[maturity=3]"),
    held("minecraft:iron_shovel"), {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30), have("peat", ">=1"),
    have("minecraft:dirt", ">=1"), only="peat soil")

# foods: eaten hungry, the food level and saturation rise by the original's numbers
for name, (nutrition, saturation) in FOODS.items():
    meal = [SURVIVAL, {"command": "difficulty easy"}, {"command": "effect give @a minecraft:hunger 7 255"}, wait(150),  # to nothing, however full
            {"data": {"entity": "@p", "path": "foodLevel"}, "save": "food"},
            {"data": {"entity": "@p", "path": "foodSaturationLevel"}, "save": "sat"},
            held(name), {"use_item": 2.5}, wait(10), have(name, "==0"),
            {"data": {"entity": "@p", "path": "foodLevel"}, "save": "fed"},
            {"data": {"entity": "@p", "path": "foodSaturationLevel"}, "save": "full"},
            check(f"$fed == $food + {nutrition}"), check(f"abs($full - min($fed, $sat + {saturation})) < 0.05")]
    add(f"eating {name} (values)", 2, [name], meal, only="heal 1" if name.startswith("fruit_") else "hunger")
    add(f"{name} is food", 1, [name], meal)
add("ambrosia is drunk when full and heals", 2, ["ambrosia"], SURVIVAL, held("ambrosia"),
    {"use_item": 1.8}, {"command": "tick freeze"},  # the effect lasts 40 ticks
    {"expect_effect": "regeneration"}, {"command": "tick unfreeze"}, have("ambrosia", "==0"), only="regeneration")

# fertilizer, wrench, pipette. A held click uses the item again: ripe wheat takes no second one.
add("fertilizer grows wheat like bone meal", 2, ["fertilizer_compound"], SURVIVAL, put(0, 0, 0, "minecraft:farmland"),
    put(0, 1, 0, "minecraft:wheat[age=6]"), give("fertilizer_compound", 2), use(F + "fertilizer_compound", 0, 1, 0), wait(5),
    shows(0, 1, 0, "minecraft:wheat", r".*age[^0-9]+7"), have("fertilizer_compound", "==1"), only="bonemeal")


def turned(x):
    return [put(x, 0, 0, "minecraft:furnace[facing=north]"), use(F + "wrench", x, 0, 0), wait(5),
            shows(x, 0, 0, "minecraft:furnace", r".*facing[^a-z]+(east|south|west)")]


add("the wrench turns a furnace", 2, ["wrench"], held("wrench"), turned(0))
add("the wrench turns block after block and is in the wrench tag", 4, ["wrench"], SURVIVAL, held("wrench"),
    command("execute if items entity @p weapon.mainhand #c:tools/wrench", "Test passed"), turned(0), turned(2),
    have("wrench", "==1"))


def tank(x, mb, fluid=W):
    return put(x, 0, 0, "carpenter", fluids=water(mb, fluid))


def amount(x, mb, fluid=W):
    return sees(x, 0, 0, rf'{fluid}"?[^}}]*\b{mb}\b')


filled = [held("pipette"), tank(0, 10000), use(F + "pipette", 0, 0, 0), wait(5), amount(0, 9000), inventory("water")]
add("the pipette takes 1000 mB, refuses a second fluid and gives it back", 2, ["pipette"], SURVIVAL, filled,
    tank(2, 1000, SEED), use(F + "pipette", 2, 0, 0), wait(5), amount(2, 1000, SEED), use(F + "pipette", 0, 0, 0), wait(5),
    amount(0, 10000))
add("the pipette leaves a water block in the world", 2, ["pipette"], SURVIVAL, put(0, 0, 0, "minecraft:water"),
    scoop(F + "pipette", 0), shows(0, 0, 0, "minecraft:water"),
    tank(3, 10000), use(F + "pipette", 3, 0, 0), wait(5), amount(3, 9000), only="fluid block")
add("the pipette names what it holds", 4, ["pipette"], SURVIVAL, filled)
add("the pipette keeps its fluid and does not stack", 5, ["pipette"], SURVIVAL, filled, {"reload_chunk": True}, wait(5),
    inventory("water"), CLEAR, give("pipette", 2), slot(1, "pipette"))

# survivalist tools and kits
add("survivalist pickaxe mines obsidian", 2, ["bronze_pickaxe"], SURVIVAL, put(0, 0, 0, "minecraft:obsidian"),
    held("bronze_pickaxe"), {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30), have("minecraft:obsidian", ">=1"))
add("survivalist shovel digs snow", 2, ["bronze_shovel"], SURVIVAL, put(0, 0, 0, "minecraft:snow_block"),
    held("bronze_shovel"), {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30), have("minecraft:snowball", ">=4"))
for tool, block in (("bronze_pickaxe", "minecraft:stone"), ("bronze_shovel", "minecraft:clay")):
    add(f"{tool} wears 1 a block and breaks at 200", 3, [tool], SURVIVAL, put(0, 0, 0, block), held(tool),
        {"break": [0, 0, 0]}, wait(5), inventory(r'"damage":\s*1\b'), CLEAR, put(0, 0, 0, block),
        held(f"{F}{tool}[damage=199]"), {"break": [0, 0, 0]}, wait(10), have(tool, "==0"))
    add(f"a worn out {tool} leaves its remnant", 4, [tool], SURVIVAL, put(0, 0, 0, block),
        held(f"{F}{tool}[damage=199]"), {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30), have("broken_" + tool, "==1"))
for tool in ("pickaxe", "shovel"):
    add(f"the {tool} kit unpacks its tool", 2, [f"kit_{tool}"], SURVIVAL, held(f"kit_{tool}"), USED, wait(30),
        have(f"kit_{tool}", "==0"), have(f"bronze_{tool}", "==1"))
    add(f"{tool} kits stack to 24", 5, [f"kit_{tool}"], give(f"kit_{tool}", 30), wait(5), slot(0, f"kit_{tool}", "==24"))

add("spectacles are worn on the head and give no armour", 2, ["spectacles"], SURVIVAL, held("spectacles"), USED, wait(10),
    command("execute if items entity @p armor.head forustry:spectacles", "Test passed"),
    {"attribute": "minecraft:armor", "target": "@s", "save": "armor"}, check("$armor == 0"))


# soldering: the board goes in slot 300, a tube per socket in 302.., the finished board comes out in 301
def solder(board, tubes):
    steps = [SURVIVAL, held("soldering_iron"), give(f"circuit_board_{board}")]
    kinds = list(dict.fromkeys(tubes))
    steps += [give(f"electron_tube_{t}", tubes.count(t)) for t in kinds]
    # ">": the screen opens in the electrical engine's layout, the next one is the machines'
    steps += [USED, wait(5), {"click_at": [136, 19], "size": [176, 205]}, wait(5), click(1), click(300)]
    into = 302
    for n, t in enumerate(kinds):
        steps.append(click(2 + n))
        for _ in range(tubes.count(t)):
            steps.append(click(into, right=True))
            into += 1
    return steps + [wait(10), slot(301, f"circuit_board_{board}"), slot(300, f"circuit_board_{board}", "==0")]


for tube in ("emerald", "blaze", "gold"):
    add(f"soldering a {tube} tube upgrade", 3, ["soldering_iron", f"electron_tube_{tube}"], solder("basic", [tube]))
for board, (_, sockets) in BOARDS.items():
    add(f"a soldered {board} board keeps its circuits", 5, [f"circuit_board_{board}"],
        solder(board, ["emerald", "blaze", "gold", "emerald"][:sockets]), click(301, shift=True),
        {"key": "escape", "seconds": 0.1}, {"reload_chunk": True}, wait(5), inventory("custom_data"))
add("the soldering iron opens its board slots", 2, ["soldering_iron"], SURVIVAL, held("soldering_iron"),
    give("circuit_board_basic"), USED, wait(5), click(1), click(300), slot(300, "circuit_board_basic"))
add("the soldering iron keeps its board", 5, ["soldering_iron"], SURVIVAL, held("soldering_iron"),
    give("circuit_board_basic"), USED, wait(5), click(1), click(300), {"key": "escape", "seconds": 0.1}, wait(5), USED,
    wait(5), slot(300, "circuit_board_basic"))
add("the infuser opens its slots", 2, ["infuser"], SURVIVAL, held("infuser"), give("beverage_mead"), USED, wait(5),
    click(1), click(300), slot(300, "beverage_mead"), only="GUI")

# the two item screens' slots and pictures
for menu, picture in (("soldering_iron", "solder"), ("infuser", "infuser")):
    g.write(g.DATA / f"horizon/menu/{menu}.json", {"slots": 6, "data_slots": 0})
    g.art(picture, picture, kind="gui")

# What shift adds to a tube's tooltip: its circuits, or nothing where no layout takes the tube
HOVER = [{"ctl": ["open-inventory"]}, wait(5), {"ctl": ["scroll-at", "141", "187", "1"]}, wait(5)]
SHIFT = [{"key": "shift", "action": "down"}, wait(5)], [{"key": "shift", "action": "up"}, wait(5)]


def tooltip(tube):
    name, before = f"electron_tube_{tube}", f"{tube}_plain"
    if tube == "ender":  # its own line, which another item of its name has not
        plain = {"command": f'item replace entity @s hotbar.0 with minecraft:stick[item_name="{ALL[name]["name"]}"]'}
        return [CLEAR, plain, wait(5), HOVER, {"photo": before}, {"ctl": ["close"]}, CLEAR, held(name), wait(5), HOVER,
                changed(tube, before), {"ctl": ["close"]}]
    return [CLEAR, held(name), wait(5), HOVER, {"photo": before}, SHIFT[0], changed(tube, before), SHIFT[1], {"ctl": ["close"]}]


def changed(name, before):
    return {"expect_photo": {"name": name, "diff_from": before, "region": [0.36, 0.6, 0.7, 0.95], "min_changed": 400}}


TUBES = [n[len("electron_tube_"):] for n in OWN if n.startswith("electron_tube_")]
for n, some in enumerate(chunks(TUBES, 5)):
    add(f"a tube's tooltip lists its circuits, {n + 1}", 4, [f"electron_tube_{t}" for t in some], SURVIVAL,
        [tooltip(t) for t in some], only="tooltip")

# crates
add("an empty crate stacks and does nothing", 1, ["crate"], give("crate", 64), wait(5), slot(0, "crate", "==64"))
add("right-click with an empty crate", 2, ["crate"], SURVIVAL, held("crate"), USED, wait(10), have("crate", "==1"))
ring4 = g9([" # ", "# #", " # "], {"#": LOG})
add("carpenter makes 24 crates of 4 logs", 3, ["crate"], carpenter(0, 0, ring4, [(LOG, 4)], W), work(100, (0, 0)),
    holds(0, 0, 0, F + "crate", "==24"))


for n, some in enumerate(chunks(CRATED, 27)):
    add(f"crates are crated items that stack, {n + 1}", 1, some, [give(name, 64) for name in some], wait(5),
        [slot(i, name, "==64") for i, name in enumerate(some)])
for n, some in enumerate(chunks(CRATED, 16)):
    add(f"crates drop their 9 items, {n + 1}", 2, some, SURVIVAL,
        [[CLEAR, held(name), {"command": "tick freeze"}, USED,  # the items could be picked up before they are looked at
          command("execute at @p as @e[type=item,distance=..8] run data get entity @s PickupDelay", r"data: (40|3\d)s"),
          {"command": "tick unfreeze"}, wait(30), {"command": "tp @e[type=item,distance=..8] @p"}, wait(30), have(INNER[name], "==9"), have(name, "==0")]
         for name in some], area=[14, 14])  # room for what is thrown to land
for n, some in enumerate(chunks(CRATED, 8)):
    places = [(2 * i, z) for i in range(len(some)) for z in (0, 2)]
    add(f"carpenter packs and unpacks crates, {n + 1}", 3, some + ["crate"],
        [[carpenter(2 * i, 0, [INNER[name]] * 9, [(INNER[name], 9)], W, box=F + "crate"),
          carpenter(2 * i, 2, [F + name], [(F + name, 1)])] for i, name in enumerate(some)],
        work(25, *places),
        [[holds(2 * i, 0, 0, F + name, "==1"), holds(2 * i, 0, 2, INNER[name], "==9")] for i, name in enumerate(some)],
        area=[16, 4])

# ---- contracts
for name in OWN:
    entry = ALL[name]
    sprite_ref, stack = sprites[name]
    facts = {"type": "item", "id": name, "java": entry.get("java"), "sprite": sprite_ref,  # "name" is the outline's
             "max_stack": stack}
    if entry.get("durability"):
        facts["durability"] = entry["durability"]
    if name in USE:
        facts["use"] = USE[name]
    g.contract(name, SCENARIOS.get(name, []), **facts)

print(f"{len(OWN)} items, {sum(map(len, SCENARIOS.values()))} scenarios")
