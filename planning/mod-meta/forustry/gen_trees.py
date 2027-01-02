"""Forustry's trees and butterflies: leaves, saplings, pods, the germling and butterfly items, their two chests.
Run with `python mods/forustry/gen_trees.py`."""

import json
import re

import gen_lib as g
from gen_lib import ASSETS, DATA, DISPLAY, MOD, ROOT, SIDES, TURN, art, held, recipe, unfolded, write
from gen_steps import holds, put, saved, sees, shows, test, use, wait
from scenarios.logs import SCENARIOS as LOG_SCENARIOS

FEATURES = json.loads((ROOT / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))
ATTRS = {e["id"]: e["attributes"] for kind in ("blocks", "items") for e in FEATURES[kind]}
SRC = ROOT / "mods/forustry/src"
# (foliage, uid, name, colour, pollinated colour)
TREES = re.findall(r'(?:foliage: Foliage::(\w+),(?:(?!\bt\().)*?)?\bt\("(tree\w+)", "([^"]+)".*?\[(\d+), (\d+)\]',
                   (SRC / "trees/species.rs").read_text(encoding="utf-8").split("pub static SPECIES")[1], re.S)
# (uid, name, serum colour, rarity)
FLIES = re.findall(r'\bs\("(\w+)", "([^"]+)", "[^"]*", "[^"]*", (\d+), ([\d.]+)\)',
                   (SRC / "butterflies/species.rs").read_text(encoding="utf-8").split("pub static SPECIES")[1])
assert len(TREES) == 35 and len(FLIES) == 34, (len(TREES), len(FLIES))


def state(uid):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", uid[4:]).lower()


STATES = [state(t[1]) for t in TREES]
FOLIAGE = {}
for t in TREES:
    FOLIAGE.setdefault((t[0] or "Deciduous").lower(), []).append(state(t[1]))
VANILLA = {"oak": "oak", "dark_oak": "dark_oak", "birch": "birch", "spruce": "spruce", "jungle": "jungle",
           "acacia_vanilla": "acacia"}
OVERLAYS = {"pomes": ["apple"], "nuts": ["chestnut", "walnut"], "berries": ["cherry"], "citrus": ["lemon"], "plums": ["plum"]}
FRUITS = [f"{kind}{step}" for kinds in OVERLAYS.values() for kind in kinds
          for step in ([1] if kind == "apple" else range(1, 5))]
FROM_SOUTH = {"south": {}, "west": {"y": 90}, "north": {"y": 180}, "east": {"y": 270}}


def of(name):
    return name if ":" in name else f"{MOD}:{name}"


def select(cases, fallback):
    return {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": 0,
            "cases": cases, "fallback": fallback}


def tint(default):
    return {"type": "minecraft:custom_model_data", "index": 0, "default": default}


def enum(*values):
    return {"type": "enum", "values": list(values)}


def block(name, title, hardness, sounds, **more):
    g.block(name, title, hardness, sounds=sounds, template="minecraft:glass", drops=False, **more)


def patch(name, **more):
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data.update(more)
    write(path, data)


def plain_item(name, title, model, max_stack):
    write(DATA / f"horizon/item/{name}.json",
          {"template": "minecraft:iron_ingot", "max_stack_size": max_stack, "rarity": "common"})
    write(ASSETS / f"items/{name}.json", {"model": model})
    g.named("item", name, title)


def flat(path, *layers, tints=()):
    """A generated item model of these textures, and the reference to it."""
    write(ASSETS / f"models/item/{path}.json", {
        "parent": "minecraft:item/generated", "textures": {f"layer{n}": t for n, t in enumerate(layers)}})
    return {"type": "minecraft:model", "model": f"{MOD}:item/{path}", **({"tints": list(tints)} if tints else {})}


# --- blocks ---------------------------------------------------------------------------------------------------------

def shell(path, texture, index, out=0):
    faces = {s: {"texture": "#all", "uv": [0, 0, 16, 16], "tintindex": index, "cullface": s} for s in SIDES}
    write(ASSETS / f"models/block/{path}.json", {
        "textures": {"all": texture, "particle": texture}, "display": DISPLAY, "render_type": "minecraft:cutout",
        "elements": [{"from": [-out] * 3, "to": [16 + out] * 3, "faces": faces}]})


def leaves():
    block("leaves", "Leaves", 0.2, "minecraft:grass_block", random_ticks=True, occludes=False,
          states={"species": enum(*STATES), "look": enum("usual", "mated", "dead", "nursing"),
                  "fruit": enum("none", *FRUITS)}, default={"species": "oak", "look": "usual", "fruit": "none"})
    for path in ("block/leaves", "block/mineable/hoe", "item/leaves"):
        g.tag(f"minecraft/tags/{path}", "leaves")
    parts, cases, refs = [], [], {}
    for kind, species in FOLIAGE.items():
        for suffix, sprite, looks in (("", "fancy", "usual|dead|nursing"), ("_changed", "changed", "mated")):
            refs[kind] = refs.get(kind) or art(f"leaves/{kind}.{sprite}", f"leaves/{kind}{suffix}")
            art(f"leaves/{kind}.{sprite}", f"leaves/{kind}{suffix}")
            shell(f"leaves/{kind}{suffix}", f"{MOD}:block/leaves/{kind}{suffix}", 0)
            parts.append({"when": {"species": "|".join(species), "look": looks},
                          "apply": {"model": f"{MOD}:block/leaves/{kind}{suffix}"}})
        cases.append({"when": species, "model": {"type": "minecraft:model", "model": f"{MOD}:block/leaves/{kind}",
                                                  "tints": [tint(4764952)]}})
    for overlay, kinds in OVERLAYS.items():
        art(f"leaves/fruits.{overlay}", f"leaves/fruit_{overlay}")
        shell(f"leaves/fruit_{overlay}", f"{MOD}:block/leaves/fruit_{overlay}", 1, 0.02)
        parts.append({"when": {"fruit": "|".join(f for f in FRUITS if f[:-1] in kinds)},
                      "apply": {"model": f"{MOD}:block/leaves/fruit_{overlay}"}})
    write(ASSETS / "blockstates/leaves.json", {"multipart": parts})
    write(ASSETS / "items/leaves.json", {"model": select(cases, next(
        c["model"] for c in cases if "oak" in c["when"]))})
    return refs["deciduous"]


def sapling_block():
    block("sapling_ge", "Sapling", 0, "minecraft:grass_block", item=False, random_ticks=True, occludes=False,
          states={"species": enum(*STATES)}, default={"species": "oak"})
    patch("sapling_ge", shapes={"default": [[0.1, 0, 0.1, 0.9, 0.8, 0.9]]}, collision_shapes={"default": []})
    refs, sprites, variants = {}, {}, {}
    for t in TREES:
        uid, name = t[1], state(t[1])
        if name in VANILLA:
            sprites[name] = f"minecraft:block/{VANILLA[name]}_sapling"
        else:
            refs[name] = art(f"germlings/sapling.{uid}", f"germlings/{name}")
            sprites[name] = f"{MOD}:block/germlings/{name}"
        write(ASSETS / f"models/block/sapling/{name}.json", {
            "parent": "minecraft:block/cross", "render_type": "minecraft:cutout", "textures": {"cross": sprites[name]}})
        variants[f"species={name}"] = {"model": f"{MOD}:block/sapling/{name}"}
    write(ASSETS / "blockstates/sapling_ge.json", {"variants": variants})
    return refs["lime"], sprites


def cocoa(w, low, near):
    """Vanilla's cocoa_stage models, our own copy: the fruit and its stem, the trunk to the south."""
    ends = {"texture": "#cocoa", "uv": [0, 0, w, w]}
    side = {"texture": "#cocoa", "uv": [15 - w, 4, 15, 16 - low]}
    stem = {"texture": "#cocoa", "uv": [12, 0, 16, 4]}
    return [{"from": [8 - w / 2, low, near], "to": [8 + w / 2, 12, 15],
             "faces": {s: ends if s in ("up", "down") else side for s in SIDES}},
            {"from": [8, 12, 12], "to": [8, 16, 16], "faces": {"west": stem, "east": stem}}]


def pod():
    block("fruit_pod", "Pod", 0.2, "minecraft:oak_planks", item=False, random_ticks=True, occludes=False,
          states={"kind": enum("dates", "papaya"), "age": enum("0", "1", "2"), "facing": enum(*TURN)},
          default={"kind": "dates", "age": 0, "facing": "north"})
    shapes, variants, refs = {}, {}, []
    # Vanilla cocoa's boxes with the trunk to the south: half width, floor, near side.
    for age, (half, low, near) in enumerate(((2, 7, 11), (3, 5, 9), (4, 3, 7))):
        a, b = (8 - half) / 16, (8 + half) / 16
        y, z, far = low / 16, near / 16, 15 / 16
        boxes = {"south": [a, y, z, b, 0.75, far], "north": [a, y, 1 - far, b, 0.75, 1 - z],
                 "west": [1 - far, y, a, 1 - z, 0.75, b], "east": [z, y, a, far, 0.75, b]}
        for facing, box in boxes.items():
            shapes[f"{age},{facing}"] = [box]
        for kind in ("dates", "papaya"):
            refs.append(art(f"pods/{kind}.{age}", f"pods/{kind}_{age}"))
            sprite = f"{MOD}:block/pods/{kind}_{age}"
            write(ASSETS / f"models/block/fruit_pod/{kind}_{age}.json", {
                "display": DISPLAY, "render_type": "minecraft:cutout", "textures": {"cocoa": sprite, "particle": sprite},
                "elements": cocoa(2 * half, low, near)})
            for facing, turn in FROM_SOUTH.items():
                variants[f"age={age},facing={facing},kind={kind}"] = {"model": f"{MOD}:block/fruit_pod/{kind}_{age}", **turn}
    patch("fruit_pod", shapes={"properties": ["age", "facing"], "default": shapes["0,north"], "values": shapes})
    write(ASSETS / "blockstates/fruit_pod.json", {"variants": variants})
    return refs[0]


def chest(name, title, texture):
    g.block(name, title, 1.5, tool="axe", sounds="minecraft:oak_planks", template="minecraft:glass",
            states={"facing": enum(*TURN)}, default={"facing": "north"}, occludes=False)
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["requires_tool"] = False
    write(path, data)
    write(ASSETS / f"blockstates/{name}.json",
          {"variants": {f"facing={f}": {"model": f"{MOD}:block/{name}", **FROM_SOUTH[f]} for f in TURN}})
    held(name, f"block/{name}")
    ref = art(texture, name)
    parts = [unfolded((1, 6, 1), (14, 10, 14), (0, 19), "t", (64, 64)), unfolded((1, 2, 1), (14, 5, 14), (0, 0), "t", (64, 64)),
             unfolded((7, 5, 0), (2, 4, 1), (0, 0), "t", (64, 64))]
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"t": f"{MOD}:block/{name}", "particle": f"{MOD}:block/{name}"}, "display": DISPLAY,
        "render_type": "minecraft:cutout", "elements": [flipped(p) for p in parts]})
    write(DATA / f"horizon/menu/{name}.json", {"slots": 125, "data_slots": 24})
    art("apiaristinventory", "apiaristinventory", kind="gui")
    slots = [[100 + y * 18, 21 + x * 18] for y in range(5) for x in range(5)]
    return ref, {"size": [196, 202], "title": title, "slots": slots, "gauges": []}


def flipped(element):
    """What `x: 180` does to an element (gen_bees.py's, which writes its files when imported)."""
    (x1, y1, z1), (x2, y2, z2) = element["from"], element["to"]
    around = {"up": ("down", 0), "down": ("up", 0), "north": ("south", 180), "south": ("north", 180),
              "east": ("east", 180), "west": ("west", 180)}
    faces = {}
    for side, face in element["faces"].items():
        to, turn = around[side]
        faces[to] = {**face, "rotation": (face.get("rotation", 0) + turn) % 360}
    return {**element, "from": [x1, 16 - y2, 16 - z2], "to": [x2, 16 - y1, 16 - z1], "faces": faces}


# --- scenarios ------------------------------------------------------------------------------------------------------

def proves(name, number, *steps, label=None, area=None):
    attribute = ATTRS[name][number]
    return test(label or f"{name} {number}", int(attribute[1]), attribute[4:], *steps, area=area)


def tree(uid="treeOak", *genes):
    return {"genome": [uid, *genes]}


def leaf(x=0, y=0, z=0, uid="treeCherry", genes=(), states="", **more):
    states = f"species={state(uid)}" + (f",{states}" if states else "")
    return put(x, y, z, f"leaves[{states}]", state=saved({"tree": tree(uid, *genes), **more}))


def sapling(x, y, z, uid="treeOak", ticks=0):
    return put(x, y, z, f"sapling_ge[species={state(uid)}]", state=saved({"tree": tree(uid), "ticks": ticks}))


def pod_at(age=0):
    return [put(0, 0, 1, "minecraft:jungle_log"),
            put(0, 0, 0, f"fruit_pod[kind=dates,facing=south,age={age}]", state=saved({"fruit": "fruitDates", "sappiness": 1.0}))]


def germ(item, uid="treeOak"):
    return f"{of(item)}[custom_data={{tree:'{json.dumps(tree(uid), separators=(',', ':'))}'}}]"


FLY = "lepiMonarch"


def fly(item):
    return f"{of(item)}[custom_data={{butterfly:'{json.dumps({'genome': [FLY]}, separators=(',', ':'))}'}}]"


def fly_slots(item, slot=0):
    text = json.dumps({"genome": [FLY]}, separators=(",", ":"))
    return f'[{{Slot:{slot}b,id:"{of(item)}",count:1,components:{{"minecraft:custom_data":{{butterfly:\'{text}\'}}}}}}]'


def command(text):
    return {"command": text}


FAST, SLOW = command("gamerule minecraft:random_tick_speed 3000"), command("gamerule minecraft:random_tick_speed 3")
SURVIVAL, CREATIVE = command("gamemode survival @a"), command("gamemode creative @a")
CLEAN = command("kill @e[type=item]")
NOON = command("time set noon")


def dropped(item):
    near = f'execute positioned {{x}} {{y}} {{z}} if entity @e[type=minecraft:item,distance=..6,nbt={{Item:{{id:"{of(item)}"}}}}]'
    return {"ctl": ["command", near], "at": [0, 0, 0], "expect": "Test passed"}


def gone(x, y, z, block):
    return {"expect_blocks": [x, y, z, x, y, z, of(block), "==0"]}


def there(x, y, z, block):
    return {"expect_blocks": [x, y, z, x, y, z, of(block), "==1"]}


def reloaded(at, *seen):
    return [wait(5), list(seen), {"reload_chunk": True}, wait(5), list(seen)]


def broken(tool, item, *before):
    """The block two off is broken: a drop nearer lands in the player."""
    return [CLEAN, list(before), SURVIVAL, {"hold": tool}, {"break": [0, 0, 2]}, wait(10), dropped(item), CREATIVE, CLEAN]


def leaf_scenarios():
    n = "leaves"
    log = put(2, 0, 0, "minecraft:oak_log")
    sappy = ("", "", "", "", "", "", "sappinessHighest")
    return [
        proves(n, 0, log, leaf(1, 0, 0, loose=True), leaf(-2, 0, 0, loose=True), FAST, wait(60), SLOW,
               gone(-2, 0, 0, n), there(1, 0, 0, n), CLEAN),
        proves(n, 1, leaf(genes=sappy, ripe=0), FAST, wait(300), SLOW, shows(0, 0, 0, of(n), r".*fruit[^a-z]+cherry")),
        proves(n, 2, leaf(uid="treeOak"), use(germ("pollen_fertile", "treeLime"), 0, 0, 0), wait(5),
               shows(0, 0, 0, of(n), r".*look[^a-z]+mated")),
        proves(n, 3, put(0, 0, 0, "minecraft:netherrack"), put(0, 1, 0, "minecraft:fire"), leaf(1, 1, 0), wait(900),
               gone(1, 1, 0, n), put(0, 0, 0, "minecraft:stone"), put(0, 1, 0, "minecraft:air")),
        proves(n, 4, broken("forustry:grafter", "sapling", leaf(0, 0, 2))),
        proves(n, 5, broken("minecraft:shears", n, leaf(0, 0, 2))),
        proves(n, 5, CLEAN, leaf(caterpillar={"genome": [FLY]}), use("forustry:scoop", 0, 0, 0), wait(10),
               dropped("butterfly_ge"), CLEAN, label="leaves give a scoop the caterpillar"),
        proves(n, 4, CLEAN, [leaf(x, y, z, ripe=3) for x in (-1, 0, 1) for y in (0, 1, 2) for z in (-1, 0, 1) if (x, y, z) != (0, 1, 0)],
               {"summon": "minecraft:tnt", "at": [0, 1, 0], "nbt": "{fuse:1}"}, wait(20), gone(0, 0, 0, n),
               {"expect_entity": ["minecraft:item", ">=1"], "radius": 32}, CLEAN, label="leaves drop in a blast"),
        proves(n, 6, leaf(states="fruit=cherry1", ripe=1), use("minecraft:bone_meal", 0, 0, 0), wait(5),
               shows(0, 0, 0, of(n), r".*fruit[^a-z0-9]+cherry4")),
        proves(n, 7, leaf(ripe=3, damage=1, caterpillar={"genome": [FLY]}),
               reloaded(0, sees(0, 0, 0, "treeCherry"), sees(0, 0, 0, r"damage\W+1"), sees(0, 0, 0, FLY))),
        proves(n, 8, leaf(uid="treeOak"), use(germ("pollen_fertile", "treeLime"), 0, 0, 0), wait(5),
               sees(0, 0, 0, r"mate\W.*treeLime")),
    ]


def sapling_scenarios():
    n = "sapling_ge"
    ground = put(0, 0, 0, "minecraft:grass_block")
    big = [9, 9, 14]
    return [
        proves(n, 0, CLEAN, ground, sapling(0, 1, 0), wait(5), there(0, 1, 0, n), put(0, 0, 0, "minecraft:air"), wait(10),
               gone(0, 1, 0, n), dropped("sapling"), CLEAN),
        proves(n, 1, NOON, ground, sapling(0, 1, 0, ticks=1000), FAST, wait(300), SLOW,
               there(0, 1, 0, "minecraft:oak_log"), area=big),
        proves(n, 2, NOON, ground, sapling(0, 1, 0), [use("minecraft:bone_meal", 0, 1, 0)] * 16,
               there(0, 1, 0, "minecraft:oak_log"), area=big),
        proves(n, 2, NOON, ground, put(0, 3, 0, "minecraft:stone"), sapling(0, 1, 0, ticks=1000), SURVIVAL,
               use("minecraft:bone_meal", 0, 1, 0), wait(5), {"expect_item": ["minecraft:bone_meal", "==1"]},
               there(0, 1, 0, n), CREATIVE, label="sapling_ge without room leaves the bone meal"),
        proves(n, 3, CLEAN, put(0, 0, 2, "minecraft:grass_block"), sapling(0, 1, 2), SURVIVAL, {"break": [0, 1, 2]}, wait(10), dropped("sapling"),
               CREATIVE, CLEAN),
        proves(n, 4, ground, sapling(0, 1, 0, ticks=7), reloaded(0, sees(0, 1, 0, "treeOak"), sees(0, 1, 0, r"ticks\W+\d"))),
    ]


def pod_scenarios():
    n = "fruit_pod"
    return [
        proves(n, 0, CLEAN, pod_at(2), wait(5), there(0, 0, 0, n), put(0, 0, 1, "minecraft:air"), wait(10), gone(0, 0, 0, n),
               {"expect_entity": ["minecraft:item", ">=1"], "radius": 8}, CLEAN),
        proves(n, 1, pod_at(0), FAST, wait(100), SLOW, shows(0, 0, 0, of(n), r".*age[^0-9]+2")),
        proves(n, 2, CLEAN, pod_at(2), SURVIVAL, {"break": [0, 0, 0]}, wait(10),
               {"expect_entity": ["minecraft:item", ">=1"], "radius": 8}, CREATIVE, CLEAN),
        proves(n, 3, pod_at(0), use("minecraft:bone_meal", 0, 0, 0), wait(5), shows(0, 0, 0, of(n), r".*age[^0-9]+1")),
        proves(n, 4, pod_at(1), reloaded(0, sees(0, 0, 0, "fruitDates"), sees(0, 0, 0, "sappiness"))),
    ]


def germling_scenarios():
    ground = put(0, 0, 0, "minecraft:grass_block")
    used = lambda item, count: {"expect_item": [of(item), count]}
    return {
        "sapling": [
            proves("sapling", 0, ground, SURVIVAL, use(germ("sapling"), 0, 0, 0), wait(5), there(0, 1, 0, "sapling_ge"),
                   used("sapling", "==0"), CREATIVE),
            proves("sapling", 1, put(0, 0, 0, "minecraft:stone"), use(germ("sapling"), 0, 0, 0), wait(5),
                   gone(0, 1, 0, "sapling_ge"), ground, put(0, 1, 0, "minecraft:stone"), use(germ("sapling"), 0, 0, 0),
                   wait(5), {"expect_blocks": [-1, 0, -1, 1, 2, 1, of("sapling_ge"), "==0"]})],
        "pollen_fertile": [
            proves("pollen_fertile", 0, leaf(uid="treeOak"), SURVIVAL, use(germ("pollen_fertile", "treeLime"), 0, 0, 0),
                   wait(5), sees(0, 0, 0, r"mate\W.*treeLime"), used("pollen_fertile", "==0"), CREATIVE),
            proves("pollen_fertile", 1, leaf(uid="treeOak", plain=True), SURVIVAL,
                   use(germ("pollen_fertile", "treeLime"), 0, 0, 0), wait(5), used("pollen_fertile", "==1"), CREATIVE)]}


def single(item):
    """A second one does not join the first in its slot."""
    return [put(0, 0, 0, "minecraft:chest", Items=fly_slots(item)),
            put(0, 1, 0, "minecraft:hopper", Items=fly_slots(item)), wait(30), sees(0, 0, 0, r"Slot: 1b")]


def stored(item):
    return [put(0, 0, 0, "minecraft:chest", Items=fly_slots(item)), reloaded(0, sees(0, 0, 0, FLY))]


def no_use(item):
    return [put(0, 0, 0, "minecraft:stone"), SURVIVAL, use(fly(item), 0, 0, 0), wait(5),
            {"expect_item": [of(item), "==1"]}, there(0, 0, 0, "minecraft:stone"), CREATIVE]


def fly_scenarios():
    kill = command("kill @e[type=forustry:butterfly]")
    plains = {"ctl": ["command", "execute positioned {x} {y} {z} run fillbiome ~-8 ~-8 ~-8 ~8 ~8 ~8 minecraft:plains"],
              "at": [0, 0, 0]}
    drop = {"summon": "minecraft:item", "at": [0, 1, 1], "nbt": '{Item:{id:"forustry:butterfly_ge",count:1,components:'
            '{"minecraft:custom_data":{butterfly:\'{"genome":["' + FLY + '"]}\'}}}}'}
    return {
        "butterfly_ge": [
            proves("butterfly_ge", 0, single("butterfly_ge")),
            proves("butterfly_ge", 1, kill, CLEAN, plains, NOON, command("weather clear"), drop, wait(300),
                   {"expect_entity": ["forustry:butterfly", ">=1"], "radius": 64}, kill, CLEAN),
            proves("butterfly_ge", 2, no_use("butterfly_ge")),
            proves("butterfly_ge", 3, stored("butterfly_ge")),
            proves("butterfly_ge", 4, {"give": fly("butterfly_ge")}, {"expect_item": [of("butterfly_ge"), "==1"]})],
        "serum_ge": [proves("serum_ge", 0, single("serum_ge")), proves("serum_ge", 1, no_use("serum_ge")),
                     proves("serum_ge", 2, stored("serum_ge")),
                     proves("serum_ge", 1, put(0, 0, 0, "minecraft:chest"),
                            put(0, 1, 0, "minecraft:crafter[orientation=down_north]",
                                Items=fly_slots("butterfly_ge")[:-1] + "," + fly_slots("serum_ge", 1)[1:]),
                            put(0, 2, 0, "minecraft:redstone_block"), wait(20), sees(0, 0, 0, r"mate\W.*lepiMonarch"),
                            label="serum_ge mates a butterfly in a crafting grid")],
        "caterpillar_ge": [
            proves("caterpillar_ge", 0, single("caterpillar_ge")),
            proves("caterpillar_ge", 1, leaf(uid="treeOak"), SURVIVAL, use(fly("caterpillar_ge"), 0, 0, 0), wait(5),
                   shows(0, 0, 0, of("leaves"), r".*look[^a-z]+nursing"), {"expect_item": [of("caterpillar_ge"), "==0"]}, CREATIVE),
            proves("caterpillar_ge", 2, no_use("caterpillar_ge")),
            proves("caterpillar_ge", 3, stored("caterpillar_ge"))]}


def chest_scenarios(name, kept, item):
    close = {"ctl": ["close"]}
    nbt = {"Items": kept}
    return [
        proves(name, 0, put(0, 0, 0, "minecraft:stone"), use(of(name), 0, 0, 0), wait(5),
               {"expect_blocks": [-1, 0, -1, 1, 1, 1, of(name), "==1"]}),
        proves(name, 1, put(0, 0, 0, name, **nbt), {"interact": [0, 0, 0]}, wait(5),
               {"expect_slot": [300, of(item), ">=1"]}, close),
        proves(name, 2, put(0, 0, 0, name, **nbt), reloaded(0, holds(0, 0, 0, of(item), "==1"))),
        test(f"{name} takes from a hopper", 3, ATTRS[name][1][4:], put(0, 0, 0, name),
             put(0, 1, 0, "minecraft:hopper", Items=kept), wait(30), holds(0, 0, 0, of(item), "==1"))]


# --- items, tabs, recipes, contracts --------------------------------------------------------------------------------

leaf_ref = leaves()
sapling_ref, sprites = sapling_block()
pod_ref = pod()

germling = {name: flat(f"sapling/{name}", sprite) for name, sprite in sprites.items()}
plain_item("sapling", "Sapling", select([{"when": n, "model": m} for n, m in germling.items()], germling["oak"]), 64)
pollen_ref = art("germlings/pollen.0", "germlings/pollen_0")
art("germlings/pollen.1", "germlings/pollen_1")
plain_item("pollen_fertile", "Crystalline Pollen Cluster", flat(
    "pollen_fertile", f"{MOD}:block/germlings/pollen_0", f"{MOD}:block/germlings/pollen_1",
    tints=[tint(4764952), tint(4764952)]), 64)

jar = art("liquids/jar.contents", "liquids/jar_contents", kind="item")
art("liquids/jar.bottle", "liquids/jar_bottle", kind="item")
for name, title in (("butterfly_ge", "Butterfly"), ("serum_ge", "Serum")):
    plain_item(name, title, flat(name, f"{MOD}:item/liquids/jar_contents", f"{MOD}:item/liquids/jar_bottle",
                                 tints=[tint(16777215)]), 1)
body = art("caterpillar.body", "caterpillar_body", kind="item")
art("caterpillar.body2", "caterpillar_body2", kind="item")
plain_item("caterpillar_ge", "Caterpillar", flat(
    "caterpillar_ge", f"{MOD}:item/caterpillar_body", f"{MOD}:item/caterpillar_body2", tints=[tint(16777215)]), 1)

arb = chest("arboriculture_chest", "Arborist's Chest", "arbchest")
lep = chest("lepidopterist_chest", "Lepidopterist's Chest", "lepichest")
g.tag(f"{MOD}/tags/item/saplings", "#minecraft:saplings", of("sapling"))
for name, what in (("arboriculture_chest", "#forustry:saplings"), ("lepidopterist_chest", of("butterfly_ge"))):
    recipe(name, [" # ", "XYX", "XXX"], {"#": "#c:glass_blocks", "X": what, "Y": "#c:chests/wooden"})
write(DATA / "recipe/mating.json", {"type": of("mating")})
write(DATA / "horizon/entity_type/butterfly.json", {
    "template": "minecraft:silverfish", "width": 0.5, "height": 0.4,
    "allowed_in_peaceful": True,  # EntityButterfly is a creature; the template is a monster
    "attributes": {"minecraft:max_health": 20.0, "minecraft:safe_fall_distance": 1024.0,
                   "minecraft:fall_damage_multiplier": 0.0, "minecraft:attack_damage": 0.0}})


def stack(item, kind, uid, model, title):
    return {"id": of(item), "components": {
        "minecraft:custom_data": {kind: json.dumps({"genome": [uid]}, separators=(",", ":"))},
        "minecraft:custom_model_data": model, "minecraft:item_name": title}}


tabs = {
    "forestry_trees": ("Arboriculture", "sapling", [
        stack(item, "tree", t[1], {"strings": [state(t[1])], **({"colors": [int(t[3])]} if what == "Pollen" else {})},
              f"{t[2]} {what}")
        for item, what in (("sapling", "Sapling"), ("pollen_fertile", "Pollen")) for t in TREES]
        + [of("arboriculture_chest")]),
    "forestry_butterflies": ("Lepidopterology", "butterfly_ge", [
        stack(item, "butterfly", uid, {"colors": [int(colour)]}, f"{name}{what}")
        for item, what in (("butterfly_ge", ""), ("serum_ge", " Serum"), ("caterpillar_ge", " Caterpillar"))
        for uid, name, colour, rarity in FLIES if float(rarity) >= 0.8]
        + [of("lepidopterist_chest")])}
for key, (title, icon, listed) in tabs.items():
    write(DATA / f"horizon/creative_tab/{key}.json", {"title": f"itemGroup.{MOD}.{key}", "icon": of(icon), "items": listed})
    g.merge(ASSETS / "lang/en_us.json", lambda lang: lang.update({f"itemGroup.{MOD}.{key}": title}))

full = {"shape": "full", "facing": "none"}
g.contract("leaves", leaf_scenarios(), **full, faces={"all": leaf_ref})
g.contract("sapling_ge", sapling_scenarios(), shape=[1.6, 0, 1.6, 14.4, 12.8, 14.4], facing="none", faces={"cross": sapling_ref})
g.contract("fruit_pod", pod_scenarios(), shape=[6, 7, 1, 10, 12, 5], facing="horizontal", faces={"all": pod_ref})
for name, scenarios in germling_scenarios().items():
    g.contract(name, scenarios, type="item", sprite="minecraft:block/oak_sapling" if name == "sapling" else pollen_ref, max_stack=64)
flies = fly_scenarios()
for name, sprite in (("butterfly_ge", jar), ("serum_ge", jar), ("caterpillar_ge", body)):
    g.contract(name, flies[name], type="item", sprite=sprite, max_stack=1)
for name, (ref, screen), item, kept in (
        ("arboriculture_chest", arb, "sapling", '[{Slot:0b,id:"forustry:sapling",count:1}]'),
        ("lepidopterist_chest", lep, "butterfly_ge", fly_slots("butterfly_ge"))):
    g.contract(name, chest_scenarios(name, kept, item), shape=[1, 0, 1, 15, 14, 16], facing="horizontal",
               faces={"all": ref}, gui=screen)


def add_logs(data):
    """gen_woods.py owns the file and takes these from scenarios/ when it next runs."""
    # The leaf hangs apart from the log: a random tick would let it decay before the scenario reads it.
    new = [{**s, "steps": [command("gamerule minecraft:random_tick_speed 0"), *s["steps"], SLOW]} for s in LOG_SCENARIOS["larch_log"]]
    names = {s["name"] for s in new}
    data["scenarios"] = [s for s in data["scenarios"] if s["name"] not in names] + new


g.merge(g.CONTRACT / "larch_log.json", add_logs)
