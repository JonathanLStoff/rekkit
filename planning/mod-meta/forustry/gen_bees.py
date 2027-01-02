"""Forustry's bees: the four bee items, apiary, bee house, hives, alveary, candle, chest, analyzer, escritoire.
Run with `python mods/forustry/gen_bees.py`."""

import json
import re

import gen_lib as g
from gen_lib import ASSETS, DATA, DISPLAY, MOD, ROOT, TURN, art, blockstate, cube, held, recipe, unfolded, write
from gen_steps import POWER, became, holds, items, merge, put, saved, sees, shows, test, use, wait, water

FEATURES = json.loads((ROOT / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))
ATTRS = {e["id"]: e["attributes"] for kind in ("blocks", "items") for e in FEATURES[kind]}
SPECIES = re.findall(r'secret: false,(?:(?!secret:).)*?\.\.[sb]\(\s*"(\w+)",\s*"([^"]+)".*?\[(\d+), (\d+)\]',
                     (ROOT / "mods/forustry/src/bees/species.rs").read_text(encoding="utf-8").split("pub static SPECIES")[1], re.S)
assert [s[1] for s in SPECIES] == ["Forest", "Meadows", "Modest", "Tropical", "Wintry", "Marshy"], SPECIES
CASTES = {"queen": "Queen", "princess": "Princess", "drone": "Drone", "larvae": "Larvae"}
HIVES = {"forest": ("Forest Hive", 1, "speciesForest"), "meadows": ("Meadows Hive", 2, "speciesMeadows"),
         "desert": ("Modest Hive", 3, "speciesModest"), "jungle": ("Tropical Hive", 4, "speciesTropical"),
         "end": ("Ender Hive", 5, "speciesEnded"), "snow": ("Wintry Hive", 6, "speciesWintry"),
         "swamp": ("Marshy Hive", 7, "speciesMarshy"), "swarm": ("Swarm Hive", 8, None)}
FACING = {"facing": {"type": "enum", "values": list(TURN)}}
NORTH = {"facing": "north"}
CLOSE = {"ctl": ["close"]}
FROM_SOUTH = {"south": {}, "west": {"y": 90}, "north": {"y": 180}, "east": {"y": 270}}


def of(name):
    return name if ":" in name else f"{MOD}:{name}"


def proves(name, numbers, *steps, label=None):
    """A scenario for these attributes (their places in the outline); the level is the first one's."""
    covers = [ATTRS[name][n][4:] for n in numbers]
    level = int(ATTRS[name][numbers[0]][1])
    return test(label or f"{name} {'+'.join(map(str, numbers))}", level, covers, *steps)


# --- bees as items ----------------------------------------------------------------------------------------------

def bee_text(species="speciesMeadows", **more):
    return json.dumps({"genome": [species], **more}, separators=(",", ":"))


def stacks(slots):
    """{slot: "id" | ("id", count) | ("id", count, components in SNBT)} as `Items`."""
    out = []
    for n, s in sorted(slots.items()):
        item, count, extra = (s, 1, None) if isinstance(s, str) else (*s, None)[:3]
        more = f",components:{extra}" if extra else ""
        out.append(f'{{Slot:{n}b,id:"{of(item)}",count:{count}{more}}}')
    return "[" + ",".join(out) + "]"


def bee(caste, species="speciesMeadows", count=1, **more):
    return (f"bee_{caste}_ge", count, '{"minecraft:custom_data":{bee:\'' + bee_text(species, **more) + "'}}")


def queen(**more):
    return bee("queen", mate=["speciesMeadows"], **more)


# The test world is cold: bees of a mild climate would not work in it.
MILD = {"ctl": ["command", "execute positioned {x} {y} {z} run fillbiome ~-8 ~-8 ~-8 ~8 ~8 ~8 minecraft:plains"], "at": [0, 0, 0]}
OUTDOORS = [MILD, {"command": "time set noon"}, {"command": "weather clear"}, put(2, 0, 0, "minecraft:grass_block"),
            put(2, 1, 0, "minecraft:poppy")]


def screen(name, slots, **nbt):
    return [put(0, 0, 0, name, Items=stacks(slots), **nbt), {"interact": [0, 0, 0]}, wait(5),
            *[{"expect_slot": [300 + n, of(s if isinstance(s, str) else s[0]), ">=1"]} for n, s in sorted(slots.items())], CLOSE]


def reloaded(name, slots, *seen, **nbt):
    seen = list(seen)
    return [put(0, 0, 0, name, Items=stacks(slots), **nbt), wait(5), seen, {"reload_chunk": True}, wait(5), seen]


def dark(y):
    """Stone round the place [0, y, 0]: no light there but a block's own."""
    return [put(x, y, z, "minecraft:stone") for x, z in ((-1, 0), (1, 0), (0, -1), (0, 1))] + [put(0, y + 1, 0, "minecraft:stone")]


def placed(name):
    return [put(0, 0, 0, "minecraft:stone"), use(of(name), 0, 0, 0), wait(5),
            {"expect_blocks": [-1, 0, -1, 1, 1, 1, of(name), "==1"]}]


def hopper_in(name, at, good, bad, **nbt):
    """A hopper above the block at `at` gives what it takes and keeps what it does not."""
    x, y, z = at
    return [put(x, y, z, name, **nbt), put(x, y + 1, z, "minecraft:hopper", Items=stacks({0: bad, 1: good})), wait(40),
            holds(x, y, z, of(good), ">=1"), holds(x, y + 1, z, of(bad), ">=1")]


# --- items -------------------------------------------------------------------------------------------------------

def bee_tooltips():
    """Each bee's tooltip has its stock and its genome's line, which a stick of the same name has not."""
    hover = [{"ctl": ["open-inventory"]}, wait(5), {"ctl": ["scroll-at", "141", "187", "1"]}, wait(5)]
    steps = [{"command": "gamemode survival @a"}]
    for caste, title in CASTES.items():
        named = f'item_name="Meadows {title}"'
        for seen, item in (({"photo": f"{caste}_name"}, f"minecraft:stick[{named}]"),
                           ({"expect_photo": {"name": caste, "diff_from": f"{caste}_name", "region": [0.36, 0.6, 0.7, 0.95],
                                              "min_changed": 400}},
                            f"{MOD}:bee_{caste}_ge[{named},custom_data={{bee:'{bee_text()}'}}]")):
            steps += [{"command": "clear @a"}, {"command": f"item replace entity @s hotbar.0 with {item}"}, wait(5), hover, seen, CLOSE]
    names = [f"bee_{caste}_ge" for caste in CASTES]
    made = test("a bee's tooltip shows its species and stock", 4, ["tooltip shows pristine or ignoble, and the species name"], *steps)
    return {**made, "for": names}


def bee_items():
    for caste, title in CASTES.items():
        name = f"bee_{caste}_ge"
        layers = [f"{caste}.outline", "larvae.body" if caste == "larvae" else "body1", f"{caste}.body2"]
        refs = [art(f"bees/default/{layer}", f"bees/default/{layer}", kind="item") for layer in layers]
        write(DATA / f"horizon/item/{name}.json", {
            "template": "minecraft:iron_ingot", "max_stack_size": 64 if caste == "drone" else 1, "rarity": "common",
            "components": {"minecraft:enchantment_glint_override": True}})
        write(ASSETS / f"models/item/{name}.json", {
            "parent": "minecraft:item/generated",
            "textures": {f"layer{n}": f"{MOD}:item/bees/default/{layer}" for n, layer in enumerate(layers)}})
        colour = lambda index: {"type": "minecraft:custom_model_data", "index": index, "default": 16777215}
        write(ASSETS / f"items/{name}.json", {"model": {
            "type": "minecraft:model", "model": f"{MOD}:item/{name}",
            "tints": [colour(0), {"type": "minecraft:constant", "value": 16777215}, colour(1)]}})
        g.named("item", name, title)
        kept = [proves(name, [0], reloaded("minecraft:chest", {0: bee(caste)}, holds(0, 0, 0, of(name), "==1"),
                                           sees(0, 0, 0, "speciesMeadows")), label=f"{name} holds its bee")]
        if caste == "queen":
            kept.append(bee_tooltips())
        g.contract(name, kept, type="item", sprite=refs[0], max_stack=64 if caste == "drone" else 1)

    tab = []
    for caste, title in CASTES.items():
        for uid, species, outline, body in SPECIES:
            tab.append({"id": of(f"bee_{caste}_ge"), "components": {
                "minecraft:custom_data": {"bee": bee_text(uid)},
                "minecraft:custom_model_data": {"colors": [int(outline), int(body)]},
                "minecraft:item_name": f"{species} {title}"}})
    tab += [of("apiary"), of("bee_house"), *[of(f"beehive_{h}") for h in HIVES]]
    write(DATA / "horizon/creative_tab/forestry_bees.json",
          {"title": f"itemGroup.{MOD}.forestry_bees", "icon": of("apiary"), "items": tab})
    g.merge(ASSETS / "lang/en_us.json", lambda lang: lang.update({f"itemGroup.{MOD}.forestry_bees": "Apiculture"}))


STINGS = {
    "aggressive": "%1$s was stung to death by bees",
    "end": "%1$s was stung to death by the bees of the End",
    "heroic": "%1$s fell to heroic bees",
    "radioactive": "%1$s was irradiated by bees",
}


def damage_types():
    for sting in STINGS:
        g.write(g.DATA / f"damage_type/bee_{sting}.json",
                {"exhaustion": 0.0, "message_id": f"{MOD}.bee_{sting}", "scaling": "never"})
    g.tag("minecraft/tags/damage_type/bypasses_armor", *[f"bee_{sting}" for sting in STINGS])
    g.merge(ASSETS / "lang/en_us.json", lambda lang: lang.update(
        {f"death.attack.{MOD}.bee_{sting}{by}": text + more for sting, text in STINGS.items()
         for by, more in (("", ""), (".player", " while fighting %2$s"))}))


# --- blocks ------------------------------------------------------------------------------------------------------

def block(name, title, hardness, *, tool=None, sounds="minecraft:stone", template="minecraft:stone", box=None, solid=True, **more):
    g.block(name, title, hardness, tool=tool, sounds=sounds, template=template, **more)
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["requires_tool"] = False
    if box:  # the outline, in pixels, where the model's differs from the original's
        data["shapes"] = {"default": [[v / 16 for v in box]]}
    if not solid:
        data["collision_shapes"] = {"default": []}
    write(path, data)


def menu(name, count):
    write(DATA / f"horizon/menu/{name}.json", {"slots": count, "data_slots": 24})


def gui(name, sheet, title, size, slots, gauges=()):
    # As many as the block holds, which can be more than its screen shows.
    menu(name, {"apiarist_chest": 125, "bee_house": 12}.get(name, len(slots)))
    art(sheet, sheet, kind="gui")
    return {"size": size, "title": title, "slots": slots, "gauges": list(gauges)}


def housings():
    products = [[116, 52], [137, 39], [137, 65], [116, 78], [95, 65], [95, 39], [116, 26]]
    meter = {"at": [20, 37], "from": [176, 0], "size": [4, 46], "grow": "up", "shows": "progress", "full": 100}
    for name, sprite, title, sheet, slots in (
            ("apiary", "apiary", "Apiary", "apiary", [[29, 39], [29, 65], *products, [66, 23], [66, 52], [66, 81]]),
            ("bee_house", "beehouse", "Bee House", "alveary", [[29, 39], [29, 65], *products])):
        block(name, title, 1.5, tool="axe", sounds="minecraft:oak_planks", states=FACING, default=NORTH)
        ref = {n: art(f"{sprite}.{n}", f"{name}_{n}") for n in (0, 1, 2, 4)}
        cube(name, {"down": f"{name}_0", "up": f"{name}_1", "north": f"{name}_2", "south": f"{name}_2",
                    "west": f"{name}_4", "east": f"{name}_4"})
        blockstate(name, {f"facing={f}": (name, TURN[f]) for f in TURN})
        held(name, f"block/{name}")

        common = [proves(name, [0], placed(name)),
                  proves(name, [1], OUTDOORS, put(0, 0, 0, name, Items=stacks({0: bee("princess"), 1: bee("drone")})),
                         wait(700), holds(0, 0, 0, of("bee_queen_ge"), "==1"), label=f"{name} breeds a queen"),
                  proves(name, [3], screen(name, {n: s for n, s in {0: queen(), 1: bee("drone"), 2: "honey_comb",
                                                                    9: "frame_untreated"}.items() if n < len(slots)})),
                  proves(name, [4], reloaded(name, {1: bee("drone"), 2: "honey_comb"}, holds(0, 0, 0, of("bee_drone_ge"), "==1"),
                                             holds(0, 0, 0, of("honey_comb"), "==1"))),
                  proves(name, [5], hopper_in(name, (0, 0, 0), bee("princess")[0], "minecraft:stick"),
                         label=f"{name} takes a princess from a side"),
                  proves(name, [5], put(0, 1, 0, name, Items=stacks({1: bee("drone"), 2: "honey_comb"})),
                         put(0, 0, 0, "minecraft:hopper"), wait(40), holds(0, 0, 0, of("honey_comb"), "==1"),
                         holds(0, 1, 0, of("bee_drone_ge"), "==1"), label=f"{name} gives only its products")]
        if name == "apiary":
            common += [
                proves(name, [2], OUTDOORS, put(0, 0, 0, name, Items=stacks({0: queen(health=1)})), wait(700),
                       holds(0, 0, 0, of("bee_queen_ge"), "==0"), holds(0, 0, 0, of("bee_princess_ge"), "==1"),
                       holds(0, 0, 0, of("bee_drone_ge"), ">=1"), label="apiary's queen dies and leaves children"),
                proves(name, [6], OUTDOORS, put(0, 0, 0, name, Items=stacks(
                    {0: queen(), 9: ("frame_untreated", 1, '{"minecraft:damage":79}')})), wait(1200),
                    holds(0, 0, 0, of("frame_untreated"), "==0"), label="apiary wears a frame out"),
                proves(name, [5], put(0, 0, 0, name), put(0, 1, 0, "minecraft:hopper", Items=stacks(
                    {n: "frame_untreated" for n in range(4)})), wait(60), holds(0, 0, 0, of("frame_untreated"), "==3"),
                    holds(0, 1, 0, of("frame_untreated"), "==1"), label="apiary takes one frame a frame slot")]
        g.contract(name, common, shape="full", facing="horizontal",
                   faces={"bottom": ref[0], "top": ref[1], "front": ref[2], "back": ref[2], "left": ref[4], "right": ref[4]},
                   gui=gui(name, sheet, title, [176, 190], slots, [meter]))


def withered():
    """A hurt wither breaks the dirt beside it, and none of the seven hives around it."""
    names = [f"beehive_{key}" for key, (_, _, species) in HIVES.items() if species]
    ring = [(x, z) for x in (-1, 0, 1) for z in (-1, 0, 1) if x or z]
    kill = [{"command": f"kill @e[type={kind},distance=..16]"} for kind in ("wither", "item")]
    made = test("a wither breaks no hive", 3, ["mobs cannot destroy it (canEntityDestroy false)"],
                [put(x, 0, z, n) for (x, z), n in zip(ring, [*names, "minecraft:dirt"])],
                {"summon": "minecraft:wither", "at": [0, 0, 0]}, wait(5),
                {"command": "damage @e[type=wither,limit=1,sort=nearest] 1 minecraft:generic"}, wait(40), kill,
                became(1, 0, 1, "minecraft:air"), [shows(x, 0, z, of(n)) for (x, z), n in zip(ring, names)])
    return {**made, "for": names}


def hives():
    g.tag("minecraft/tags/block/wither_immune", *[f"beehive_{key}" for key in HIVES])
    g.tag("minecraft/tags/block/dragon_immune", *[f"beehive_{key}" for key in HIVES])
    for key, (title, meta, species) in HIVES.items():
        name = f"beehive_{key}"
        block(name, title, 1.0, drops=False, light=12)
        top = art(f"beehives/beehive.{meta}.top", f"{name}_top")
        side = art(f"beehives/beehive.{meta}.side", f"{name}_side")
        cube(name, {"down": f"{name}_top", "up": f"{name}_top", "side": f"{name}_side"})
        blockstate(name, {"": (name, {})})
        held(name, f"block/{name}")
        clear = [{"command": "kill @e[type=item]"}, put(0, 0, 0, name), {"command": "gamemode survival @a"}]
        creative = {"command": "gamemode creative @a"}
        if species:
            lit = {"ctl": ["command", "execute positioned {x} {y} {z} if predicate {type:\"minecraft:location_check\","
                           "predicate:{light:{light:{min:10}}}}"], "at": [0, 1, 0], "expect": "Test passed"}
            facts = [
                proves(name, [1], clear, {"hold": of("scoop")}, {"break": [0, 0, 0]}, wait(10),
                       {"expect_entity": ["minecraft:item", ">=1"], "radius": 5}, creative),
                proves(name, [2], dark(1), put(0, 0, 0, name), wait(20), lit, put(0, 1, 0, "minecraft:air"), clear,
                       {"command": "clear @a"}, {"break": [0, 0, 0]}, wait(10),
                       {"expect_entity": ["minecraft:item", "==0"], "radius": 5}, creative),
                proves(name, [3], clear, {"command": "clear @a"}, {"hold": of("scoop")},  # a full inventory leaves the drops lying
                       {"command": "give @a minecraft:cobblestone 2240"}, {"command": "kill @e[type=item]"}, {"break": [0, 0, 0]}, wait(5),
                       {"ctl": ["command", "data get entity @e[type=item,limit=1,nbt={Item:{id:\"forustry:bee_princess_ge\"}}] Item"],
                        "expect": species}, {"command": "clear @a"}, creative)]
            if key == "forest":
                facts.append(withered())
        else:
            two = {0: bee("princess"), 1: bee("drone")}
            both = [holds(0, 0, 0, of("bee_princess_ge"), "==1"), holds(0, 0, 0, of("bee_drone_ge"), "==1")]
            facts = [proves(name, [0], placed(name)),
                     proves(name, [1], put(0, 0, 0, name, Items=stacks(two)), wait(20), both),
                     proves(name, [2], reloaded(name, two, *both))]
        g.contract(name, facts, shape="full", facing="none", faces={"top": top, "bottom": top, "side": side}, gui=None)


def model(path, textures, elements, **more):
    write(ASSETS / f"models/block/{path}.json", {
        "textures": {**textures, "particle": next(iter(textures.values()))}, "display": DISPLAY,
        "render_type": "minecraft:cutout", **more, "elements": elements})


def flipped(element):
    """What `x: 180` does to an element: the originals that are drawn upside down."""
    (x1, y1, z1), (x2, y2, z2) = element["from"], element["to"]
    around = {"up": ("down", 0), "down": ("up", 0), "north": ("south", 180), "south": ("north", 180),
              "east": ("east", 180), "west": ("west", 180)}
    faces = {}
    for side, face in element["faces"].items():
        to, turn = around[side]
        faces[to] = {**face, "rotation": (face.get("rotation", 0) + turn) % 360}
    return {**element, "from": [x1, 16 - y2, 16 - z2], "to": [x2, 16 - y1, 16 - z1], "faces": faces}


ALVEARY = [[x, y, z] for y in range(3) for z in range(3) for x in range(3)]
ENTRANCES = [[1, 2, 0], [0, 2, 1], [1, 2, 1], [2, 2, 1], [1, 2, 2]]
FORMED = [shows(*at, of("alveary_entrance")) for at in ENTRANCES]
WALLED = shows(0, 2, 0, of("alveary_plain"), ".*wall[^a-z]+right")


def alveary(parts=None, **nbt):
    """The cube of 27 with its slabs; `parts` {(x, y, z): name} stand in for plain ones, placed with `nbt`."""
    parts = parts or {}
    return [[put(x, y, z, parts.get((x, y, z), "alveary_plain"), **(nbt if (x, y, z) in parts else {})) for x, y, z in ALVEARY],
            [put(x, 3, z, "minecraft:oak_slab") for z in range(3) for x in range(3)], wait(10)]


def lawn(block):
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run fill ~-56 ~40 ~-56 ~56 ~40 ~56 {block}"], "at": [0, 0, 0]}


WEST = (0, 0, 1)


def facing(at):
    """The player stands where the part at `at` can be clicked."""
    return [put(-2, -1, 1, "minecraft:stone"), {"tp": [-2, 0, 1]}] if at == WEST else []


def own_screen(name, slots, *does):
    """A part in a formed alveary opens its own screen."""
    seen = [{"expect_slot": [300 + n, of(s if isinstance(s, str) else s[0]), ">=1"]} for n, s in sorted(slots.items())]
    return [alveary({WEST: name}, Items=stacks(slots)), facing(WEST), {"interact": list(WEST)}, wait(5), list(does) or seen, CLOSE]


def queen_in(at=(1, 0, 0), **more):
    """The player puts a mated queen in the alveary through the part at `at`."""
    held_queen = bee_text(**{"mate": ["speciesMeadows"], **more})
    return [{"command": "clear @a"}, {"give": "forustry:bee_queen_ge[custom_data={bee:'" + held_queen + "'}]"},
            facing(at), {"interact": list(at), "keep": True}, wait(5), {"click_slot": 0, "shift": True}, wait(5), CLOSE]


def of_alveary(parts, at=(1, 0, 0)):
    """A click on the part at `at` opens the bees' screen."""
    return [alveary(parts), queen_in(at), {"interact": list(at)}, wait(5), {"expect_slot": [300, of("bee_queen_ge"), "==1"]}, CLOSE]


def alveary_blocks():
    tex = {n: art(f"apiculture/alveary.{n}", f"alveary_{n.replace('.', '_')}") for n in
           ("plain", "entrance", "bottom", "left", "right", "swarmer.off", "swarmer.on", "heater.off", "heater.on",
            "fan.off", "fan.on", "valve", "stabiliser", "sieve")}

    def capped(path, side):
        cube(path, {"down": "alveary_bottom", "up": "alveary_bottom", "side": side})

    def every(path, sprite):
        cube(path, {"all": sprite})

    def made(name, facts, faces, gui_facts=None):
        g.contract(name, facts, shape="full", facing="none", faces=faces, gui=gui_facts)

    def declare(name, title, **more):
        block(name, title, 1.0, tool="pickaxe", **more)
        if more.get("item", True):
            held(name, f"block/{name}")

    def cap(sprite):
        return {"top": tex["bottom"], "bottom": tex["bottom"], "side": tex[sprite]}

    name = "alveary_plain"
    menu(name, 9)
    declare(name, "Alveary", states={"wall": {"type": "enum", "values": ["none", "left", "right"]}}, default={"wall": "none"})
    capped(name, "alveary_plain")
    for wall, other in (("left", "right"), ("right", "left")):
        cube(f"{name}_{wall}", {"down": f"alveary_{wall}", "up": f"alveary_{wall}", "north": f"alveary_{wall}",
                                "south": f"alveary_{wall}", "west": f"alveary_{other}", "east": f"alveary_{other}"})
    blockstate(name, {"wall=none": (name, {}), "wall=left": (f"{name}_left", {}), "wall=right": (f"{name}_right", {})})
    made(name, [
        proves(name, [0, 3], alveary(), FORMED, label="alveary forms"),
        proves(name, [1], alveary({(1, 2, 1): "alveary_stabiliser"}), shows(1, 2, 0, of("alveary_plain"), ".*wall[^a-z]+none"),
               label="alveary with another part on top does not form"),
        proves(name, [2], of_alveary({}), label="a click on the casing opens the alveary's own screen"),
        proves(name, [3], alveary(), FORMED, {"reload_chunk": True}, wait(25), FORMED, WALLED, label="alveary stays formed"),
        proves(name, [4], hopper_in(name, (0, 0, 0), "minecraft:stick", "minecraft:stone")[:2], wait(30),
               holds(0, 1, 0, "minecraft:stick", ">=1"), label="alveary casing takes nothing")], cap("plain"))

    name = "alveary_entrance"
    declare(name, "Alveary Entrance", item=False, drops=of("alveary_plain"))
    capped(name, "alveary_entrance")
    blockstate(name, {"": (name, {})})
    made(name, [
        proves(name, [0], alveary(), FORMED),
        proves(name, [1], alveary(), put(3, 2, 1, "minecraft:glass"), wait(10), FORMED,
               shows(0, 2, 0, of("alveary_plain"), ".*wall[^a-z]+right"), label="entrances keep the cube formed"),
        proves(name, [3], alveary(), put(0, 0, 0, "minecraft:air"), wait(10),
               [shows(*at, of("alveary_plain"), ".*wall[^a-z]+none") for at in ENTRANCES], label="entrances go back when it breaks"),
        proves(name, [2], of_alveary({}, (1, 2, 0)), label="an entrance opens the alveary's own screen"),
        proves(name, [4], alveary(), FORMED, WALLED, label="entrances on top show their openings"),
        proves(name, [5], of_alveary({}, (1, 2, 0)), wait(40), FORMED, sees(1, 1, 1, "speciesMeadows"),
               label="an entrance is the alveary's as its casing is")], cap("entrance"))

    for part in ("swarmer", "fan", "heater", "hygroregulator", "stabiliser", "sieve"):
        name = f"alveary_{part}"
        title = {"swarmer": "Swarmer", "fan": "Alveary Fan", "heater": "Alveary Heater", "sieve": "Alveary Sieve",
                 "hygroregulator": "Alveary Hygroregulator", "stabiliser": "Alveary Stabiliser"}[part]
        switches = part in ("swarmer", "fan", "heater")
        declare(name, title, **({"states": {"active": {"type": "boolean"}}, "default": {"active": False}} if switches else {}))
        for model_name, sprite in ([(name, f"{part}_off"), (f"{name}_on", f"{part}_on")] if switches else
                                   [(name, "valve" if part == "hygroregulator" else part)]):
            (every if part in ("fan", "heater", "hygroregulator") else capped)(model_name, f"alveary_{sprite}")
        blockstate(name, {"active=false": (name, {}), "active=true": (f"{name}_on", {})} if switches else {"": (name, {})})
        forms = proves(name, [0], alveary({(0, 0, 1): name}), FORMED, label=f"{name} is a part")
        at = (0, 0, 1)
        screen_of = None
        if part == "swarmer":
            jelly = {n: ("royal_jelly", 1) for n in range(4)}
            screen_of = gui(name, "swarmer", "Swarmer", [176, 169], [[79, 52], [100, 39], [58, 39], [79, 26]])
            facts = [forms,
                     proves(name, [1], alveary({at: name}, Items=stacks(jelly)), queen_in(), wait(1100),
                            holds(*at, of("royal_jelly"), "<=3"), {"interact": [1, 0, 0]}, wait(5),
                            {"expect_slot": [300, of("bee_queen_ge"), "==1"]}, CLOSE, label="swarmer uses an inducer"),
                     proves(name, [6], alveary({at: name}, Items=stacks(jelly)), queen_in(), wait(520), {"interact": [1, 0, 0]}, wait(5),
                            {"expect_slot": [300, of("bee_queen_ge"), "==1"]}, CLOSE, holds(1, 1, 1, of("bee_princess_ge"), "==0"),
                            holds(*at, of("bee_princess_ge"), "==0"), label="the swarmer leaves the queen where she is"),
                     proves(name, [4], reloaded(name, {}, sees(0, 0, 0, r"pending[\s\S]*speciesMeadows"),
                                                state=saved({"pending": [{"genome": ["speciesMeadows"]}]})), label="swarmer keeps its swarms"),
                     # Her hive goes on open earth within 40 blocks: a lawn over the whole of it, high up.
                     proves(name, [2], lawn("minecraft:grass_block"), alveary({at: name}, state=saved({"pending": [{"genome": ["speciesMeadows"]}]})), wait(45),
                            shows(*at, of(name), ".*active[^a-z]+true"), wait(3100), sees(*at, r"pending\W*\[\W*\]"),
                            shows(*at, of(name), ".*active[^a-z]+false"), lawn("minecraft:air"), label="a swarm leaves the swarmer"),
                     proves(name, [3], own_screen(name, jelly)),
                     proves(name, [5], hopper_in(name, (0, 0, 0), "royal_jelly", "minecraft:stick"))]
            faces = cap("swarmer.off")
        elif part in ("fan", "heater"):
            engine = [put(-1, 0, 1, "engine_electric[facing=east]", energy=5000), put(-1, 1, 1, POWER)]
            facts = [forms,
                     proves(name, [4], alveary({at: name}), shows(*at, of(name), ".*active[^a-z]+false"), engine, wait(100),
                            shows(*at, of(name), ".*active[^a-z]+true"), label=f"{name} runs on RF"),
                     proves(name, [1], alveary({at: name}, energy=2000), wait(60),
                            sees(1, 1, 1, rf"temperature\W+{'-' if part == 'fan' else ''}0\.\d"), label=f"{name} changes the heat"),
                     proves(name, [2], of_alveary({at: name}, at), label=f"{name} opens the alveary's own screen"),
                     proves(name, [3], reloaded(name, {}, sees(0, 0, 0, r"energy\W+1500\b"), energy=1500)),
                     # 5 percent a tick, and nothing at a thousandth
                     proves(name, [5], alveary({at: name}, energy=500), wait(20), sees(1, 1, 1, r"temperature\W+-?0\.0*[1-9]"), wait(330),
                            sees(1, 1, 1, r"temperature\W+-?0\.0\b"), label=f"{name}'s heat fades")]
            faces = {"all": tex[f"{part}.off"]}
        elif part == "hygroregulator":
            can = {0: "minecraft:water_bucket"}
            screen_of = gui(name, "hygroregulator", "Hygroregulator", [176, 166], [[56, 38]],
                            [{"at": [104, 17], "from": [176, 0], "size": [16, 58], "grow": "up", "shows": "fluid", "full": 10000}])
            wet = sees(*at, r"minecraft:water")
            facts = [forms,
                     proves(name, [1], alveary({at: name}, Items=stacks(can)), wait(40), holds(*at, "minecraft:water_bucket", "==0"), wet),
                     proves(name, [2], alveary({at: name}, fluids=water(5000)), wait(40), sees(1, 1, 1, r"humidity\W+0\.\d"),
                            sees(1, 1, 1, r"temperature\W+-0\.\d"), label="water wets and cools the alveary"),
                     proves(name, [6], alveary({at: name}, fluids=water(50)), wait(20), sees(1, 1, 1, r"humidity\W+0\.0*[1-9]"), wait(330),
                            sees(1, 1, 1, r"humidity\W+0\.0\b"), label="the alveary dries again"),
                     proves(name, [3], own_screen(name, {0: "minecraft:bucket"})),
                     proves(name, [4], reloaded(name, {}, sees(0, 0, 0, r"minecraft:water"), fluids=water(3000))),
                     proves(name, [5], hopper_in(name, (0, 0, 0), "minecraft:water_bucket", "minecraft:stick")[:2], wait(40),
                            holds(0, 1, 0, "minecraft:stick", ">=1"), sees(0, 0, 0, r"minecraft:water"))]
            faces = {"all": tex["valve"]}
        elif part == "stabiliser":
            facts = [forms,
                     proves(name, [4], put(0, 0, 0, name), put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:stick")),
                            wait(30), holds(0, 1, 0, "minecraft:stick", "==1"), label="stabiliser has no slot"),
                     # Forest and Meadows bees make a Common one in 15 of 100 births; her brood is a princess and drones.
                     proves(name, [1, 5], MILD, {"command": "time set noon"}, alveary({at: name}), put(-2, 0, 0, "minecraft:poppy"),
                            queen_in(species="speciesForest", mate=["speciesMeadows"], health=1), wait(700),
                            holds(1, 1, 1, of("bee_princess_ge"), "==1"), sees(1, 1, 1, r"^(?![\s\S]*speciesCommon)"),
                            label="no mutation beside a stabiliser"),
                     proves(name, [2], of_alveary({at: name}, at), label="stabiliser opens the alveary's own screen"),
                     proves(name, [3], alveary({at: name}), FORMED, {"reload_chunk": True}, wait(25), FORMED,
                            WALLED, shows(*at, of(name)), label="stabiliser stays a part")]
            faces = cap("stabiliser")
        else:
            full = {0: "pollen_cluster", 4: "woven_silk"}
            screen_of = gui(name, "sieve", "Sieve", [176, 169], [[94, 52], [115, 39], [73, 39], [94, 26], [43, 39]])
            facts = [forms,
                     proves(name, [2, 6], own_screen(name, full, {"click_slot": 300, "shift": True}, wait(5),
                                                     {"expect_slot": [304, of("woven_silk"), "==0"]}),
                            label="taking pollen uses the silk"),
                     proves(name, [3], own_screen(name, full)),
                     proves(name, [4], reloaded(name, full, holds(0, 0, 0, of("pollen_cluster"), "==1"),
                                                holds(0, 0, 0, of("woven_silk"), "==1"))),
                     proves(name, [5], hopper_in(name, (0, 0, 0), "woven_silk", "minecraft:stick"))]
            faces = cap("sieve")
        made(name, facts, faces, screen_of)


def candles():
    lit_of = {s: (art(f"candleStump{s}", f"candle_stump_{s.lower()}"), art(f"candleTip{s}", f"candle_tip_{s.lower()}"))
              for s in ("Unlit", "Lit")}
    stump = art("stump", "candle_stump")

    def post(low, high, texture):
        faces = {s: {"texture": texture, "uv": [7, 16 - high, 9, 16 - low]} for s in ("north", "south", "west", "east")}
        faces["down"] = {"texture": texture, "uv": [7, 14, 9, 16]}
        faces["up"] = {"texture": texture, "uv": [7, 16 - high, 9, 18 - high]}
        return {"from": [7, low, 7], "to": [9, high, 9], "faces": faces}

    def dyed(part):
        return {**part, "faces": {side: {**face, "tintindex": 0} for side, face in part["faces"].items()}}

    for suffix, state in (("", "unlit"), ("_lit", "lit")):
        model(f"candle{suffix}", {"stump": f"{MOD}:block/candle_stump_{state}", "tip": f"{MOD}:block/candle_tip_{state}"},
              [dyed(post(0, 8, "#stump")), post(8, 10, "#tip")])
    model("candle_stump", {"stump": f"{MOD}:block/candle_stump"}, [post(0, 10, "#stump")])
    thin = {"template": "minecraft:glass", "sounds": "minecraft:oak_planks",
            "box": (6.4, 0, 6.4, 9.6, 9.6, 9.6), "solid": False}  # BlockTorch: no collision
    block("candle", "Candle", 0, states={"lit": {"type": "boolean"}, **{c: {"type": "enum", "values": list("01234567")} for c in ("red", "green", "blue")}},
          default={"lit": False, "red": 7, "green": 7, "blue": 7}, light=0, dynamic_light=True, **thin)  # the hook answers 14 when lit
    block("candle_stump", "Candle Stump", 0, **thin)
    blockstate("candle", {"lit=false": ("candle", {}), "lit=true": ("candle_lit", {})})
    blockstate("candle_stump", {"": ("candle_stump", {})})
    for name in ("candle", "candle_stump"):
        held(name, f"block/{name}")
    shape = [6.4, 0, 6.4, 9.6, 9.6, 9.6]
    light = lambda least, expect: {"ctl": ["command", "execute positioned {x} {y} {z} if predicate {type:\"minecraft:location_check\","
                                   f"predicate:{{light:{{light:{{min:{least}}}}}}}}}"], "at": [0, 0, 0], "expect": expect}
    on, off = (shows(0, 0, 0, of("candle"), f".*lit[^a-z]+{v}") for v in ("true", "false"))
    g.contract("candle", [
        proves("candle", [0], placed("candle"), put(1, 0, 0, "candle[lit=true]"), shows(1, 0, 0, of("candle"))),
        proves("candle", [2], dark(0), put(0, 0, 0, "candle[lit=true]"), wait(20),
               light(13, "Test passed"), put(0, 0, 0, "candle[lit=false]"), wait(20), light(1, "Test failed")),
        proves("candle", [3], put(0, 0, 0, "candle[lit=false]"), off, use("minecraft:flint_and_steel", 0, 0, 0), wait(5), on,
               label="flint and steel lights a candle"),
        proves("candle", [3], {"command": "gamemode creative @a"}, put(0, 0, 0, "candle[lit=true]"), use("minecraft:blue_dye", 0, 0, 0), wait(5),
               sees(0, 0, 0, r"colour\W+1316095\b"), on, put(1, 0, 0, "candle"), use("minecraft:blue_dye", 1, 0, 0), wait(5),
               sees(1, 0, 0, r"colour\W+(9013759|5132031)\b"), label="dye colours a candle"),
        proves("candle", [4], put(0, 0, 0, "candle[lit=true]"), wait(5), {"reload_chunk": True}, wait(5), on)],
        shape=shape, facing="none", faces={"side": lit_of["Unlit"][0], "top": lit_of["Unlit"][1]}, gui=None)
    g.contract("candle_stump", [
        proves("candle_stump", [0], placed("candle_stump")),
        proves("candle_stump", [1], put(0, 0, 0, "candle_stump"), use("minecraft:flint_and_steel", 0, 0, 0), wait(5),
               shows(0, 0, 0, of("candle"), r"\b.*lit[^a-z]+true"))],
        shape=shape, facing="none", faces={"all": stump}, gui=None)


def standing(name, title, template="minecraft:glass", sounds="minecraft:oak_planks", box=None):
    """A block drawn by the original as a model that faces the player."""
    block(name, title, 1.5, tool="axe", sounds=sounds, template=template, states=FACING, default=NORTH, box=box)
    blockstate(name, {f"facing={f}": (name, FROM_SOUTH[f]) for f in TURN})
    held(name, f"block/{name}")


def turns(name, number):
    return proves(name, [number], put(0, 0, 0, f"{name}[facing=east]"), {"reload_chunk": True}, wait(5),
                  shows(0, 0, 0, of(name), ".*facing[^a-z]+east"), label=f"{name} keeps its facing")


def chest():
    name = "apiarist_chest"
    standing(name, "Apiarist's Chest", box=(1, 0, 1, 15, 14, 15))
    ref = art("apiaristchest", name)
    parts = [unfolded((1, 6, 1), (14, 10, 14), (0, 19), "t", (64, 64)), unfolded((1, 2, 1), (14, 5, 14), (0, 0), "t", (64, 64)),
             unfolded((7, 5, 0), (2, 4, 1), (0, 0), "t", (64, 64))]
    model(name, {"t": f"{MOD}:block/{name}"}, [flipped(p) for p in parts])
    slots = [[100 + y * 18, 21 + x * 18] for y in range(5) for x in range(5)]
    kept = {0: bee("drone"), 30: "minecraft:stick"}
    g.contract(name, [
        proves(name, [0], placed(name)),
        proves(name, [3], screen(name, {0: bee("drone"), 24: "minecraft:stick"})),
        proves(name, [4], reloaded(name, kept, holds(0, 0, 0, of("bee_drone_ge"), "==1"), holds(0, 0, 0, "minecraft:stick", "==1"))),
        proves(name, [5], put(0, 0, 0, name),
               put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:stick")), wait(30), holds(0, 0, 0, "minecraft:stick", "==1"),
               put(2, 1, 0, name, Items=items("minecraft:stick")), put(2, 0, 0, "minecraft:hopper"), wait(30),
               holds(2, 0, 0, "minecraft:stick", "==1"), label="apiarist chest works with hoppers")],
        shape=[1, 0, 1, 15, 14, 15], facing="horizontal", faces={"all": ref},
        gui=gui(name, "apiaristinventory", "Apiarist's Chest", [196, 202], slots))


def analyzer():
    name = "analyzer"
    standing(name, "Analyzer", sounds="minecraft:iron_block")
    refs = {p: art(f"analyzer_{p}", f"analyzer_{p}") for p in ("pedestal", "tower1", "tower2")}
    pedestal = unfolded((0, 0, 0), (16, 1, 16), (0, 0), "pedestal")
    faces = pedestal["faces"]
    cover = {**pedestal, "from": [0, 15, 0], "to": [16, 16, 16], "faces": {**faces, "up": faces["down"], "down": faces["up"]}}
    model(name, {p: f"{MOD}:block/analyzer_{p}" for p in refs}, [
        pedestal, cover, unfolded((0, 1, 1), (2, 14, 14), (0, 0), "tower1"), unfolded((14, 1, 1), (2, 14, 14), (0, 0), "tower2")])
    slots = [[73, 59], [143, 24], *[[8 + k * 18, 28 + i * 18] for i in range(3) for k in range(2)],
             *[[134 + k * 18, 48 + i * 18] for i in range(2) for k in range(2)]]
    honey = water(10000, of("fluid_honey"))
    raw, done = bee("drone"), bee("drone", analyzed=True)
    # 125 steps of 5 ticks each (TilePowered)
    powered = [[merge(0, 0, 0, energy=5000), wait(10)] for _ in range(70)]
    g.contract(name, [
        proves(name, [0], placed(name)),
        proves(name, [1], put(0, 1, 0, name, Items=stacks({2: done})), put(0, 0, 0, "minecraft:hopper"), wait(40),
               holds(0, 0, 0, of("bee_drone_ge"), "==1"), label="analyzer passes an analysed bee on"),
        proves(name, [2], put(0, 0, 0, name, Items=stacks({2: raw}), fluids=honey, energy=5000), powered,
               holds(0, 0, 0, of("bee_drone_ge"), "==1"), sees(0, 0, 0, "analyzed"), sees(0, 0, 0, r"Amount\W+9900\b"),
               label="analyzer analyses a bee"),
        proves(name, [3], put(0, 0, 0, name, Items=stacks({2: raw}), energy=5000), powered,
               holds(0, 0, 0, of("bee_drone_ge"), "==1"), sees(0, 0, 0, r"^(?![\s\S]*analyzed)"), label="analyzer waits for honey"),
        proves(name, [4], put(0, 0, 0, name, Items=stacks({1: "can_honey"})), wait(40), sees(0, 0, 0, of("fluid_honey"))),
        proves(name, [5], reloaded(name, {0: done}, holds(0, 0, 0, of("bee_drone_ge"), "==1"), sees(0, 0, 0, of("fluid_honey")),
                                   fluids=honey)),
        proves(name, [8], screen(name, {1: "can_honey", 8: "minecraft:stick"}, fluids=honey)),
        turns(name, 9)],
        shape="full", facing="horizontal", faces={"top": refs["pedestal"], "bottom": refs["pedestal"],
                                                  "left": refs["tower1"], "right": refs["tower2"]},
        gui=gui(name, "alyzer", "Analyzer", [176, 176], slots, [
            {"at": [64, 30], "from": [176, 60], "size": [4, 46], "grow": "up", "shows": "progress", "full": 125},
            {"at": [95, 24], "from": [176, 0], "size": [16, 58], "grow": "up", "shows": "fluid", "full": 10000}]))


def escritoire():
    name = "escritoire"
    standing(name, "Escritoire", box=(0, 0, 0, 16, 16, 16))
    ref = art("escritoire", name)
    # ModelEscritoire's boxes: (low corner, size, texture offset), about the point it is drawn upside down round.
    boxes = [((-8, 3, -7.8), (16, 2, 15), (0, 0)), ((-7.5, -2, 4.5), (15, 5, 3), (0, 18)),
             *[((x, 4, z), (2, 6, 2), (38, 18)) for x in (-7, 5) for z in (-7, 5)],
             *[((x, 10, z), (1, 4, 1), (0, 26)) for x in (-6.5, 5.5) for z in (-6.5, 5.5)]]
    parts = [flipped(unfolded((8 + x, 2 + y, 8 + z), size, at, "t")) for (x, y, z), size, at in boxes]
    model(name, {"t": f"{MOD}:block/{name}"}, parts)
    slots = [[97, 67], *[[177 + j * 18, 85 + i * 18] for i in range(3) for j in range(2)], *[[17, 49 + i * 18] for i in range(5)]]
    specimen = {0: bee("drone", analyzed=True)}
    started = sees(0, 0, 0, "(?i)bounty")
    g.contract(name, [
        proves(name, [0], placed(name)),
        proves(name, [1], put(0, 0, 0, name, Items=stacks(specimen)), wait(10), started, label="escritoire starts a game"),
        proves(name, [2], put(0, 0, 0, name, Items=stacks({**specimen, **{n: ("honey_drop", 8) for n in range(7, 12)}})),
               {"interact": [0, 0, 0]}, wait(5), {"click_at": [25, 28], "size": [228, 235]}, wait(5), CLOSE,
               sees(0, 0, 0, r"(?i)bounty\w*\W+15\b"), label="a probe costs a bounty level"),
        proves(name, [6], reloaded(name, specimen, started)),
        proves(name, [9], screen(name, {0: bee("drone"), 1: "honey_comb"})),
        turns(name, 10)],
        shape="full", facing="horizontal", faces={"all": ref},
        gui=gui(name, "escritoire", "Escritoire", [228, 235], slots))


def recipes():
    combs = [of(n) for n in ("honey_comb", "cocoa_comb", "simmering_comb", "stringy_comb", "frozen_comb", "dripping_comb",
                             "silky_comb", "parched_comb", "mysterious_comb", "irradiated_comb", "powdery_comb",
                             "reddened_comb", "darkened_comb", "omega_comb", "wheaten_comb", "mossy_comb", "mellow_comb")]
    g.tag(f"{MOD}/tags/item/bee_combs", *combs)
    casing, comb, slab, plank = of("impregnated_casing"), "#forustry:bee_combs", "#minecraft:wooden_slabs", "#minecraft:planks"
    iron, gold_tube, part = "#c:ingots/iron", of("electron_tube_gold"), of("alveary_plain")
    recipe("apiary", ["XXX", "#C#", "###"], {"X": slab, "#": plank, "C": casing})
    recipe("bee_house", ["XXX", "#C#", "###"], {"X": slab, "#": plank, "C": comb})
    recipe("apiarist_chest", [" # ", "XYX", "XXX"], {"#": "#c:glass_blocks", "X": comb, "Y": "#c:chests/wooden"})
    recipe("alveary_plain", ["###", "#X#", "###"], {"#": of("scented_paneling"), "X": casing})
    recipe("alveary_swarmer", ["#G#", " X ", "#G#"], {"#": of("electron_tube_diamond"), "X": part, "G": "#c:ingots/gold"})
    recipe("alveary_fan", ["I I", " X ", "I#I"], {"#": gold_tube, "X": part, "I": iron})
    recipe("alveary_heater", ["#I#", " X ", "YYY"], {"#": gold_tube, "X": part, "I": iron, "Y": "minecraft:stone"})
    recipe("alveary_hygroregulator", ["GIG", "GXG", "GIG"], {"X": part, "I": iron, "G": "#c:glass_blocks"})
    recipe("alveary_stabiliser", ["G G", "GXG", "G G"], {"X": part, "G": "#c:gems/quartz"})
    recipe("alveary_sieve", ["III", " X ", "WWW"], {"X": part, "I": iron, "W": of("woven_silk")})
    for name, alyzer in (("analyzer", "beealyzer"), ("analyzer_from_treealyzer", "treealyzer")):
        recipe(name, ["XTX", " Y ", "X X"], {"Y": of("sturdy_casing"), "T": of(alyzer), "X": "#c:ingots/bronze"}, result="analyzer")


def wild_hives():
    """New chunks: the feature type is the hooks' (bees_hives.rs); it does its own placing."""
    data = g.DATA
    g.write(data / "worldgen/feature/hives.json", {"type": "forustry:hives"})
    g.write(data / "worldgen/placed_feature/hives.json", {"feature": "forustry:hives", "placement": []})
    for name, biomes in (("hives", "is_overworld"), ("hives_end", "is_end")):
        g.write(data / f"neoforge/biome_modifier/{name}.json", {
            "type": "neoforge:add_features", "biomes": f"#minecraft:{biomes}", "features": ["forustry:hives"],
            "step": "top_layer_modification"})


bee_items()
housings()
wild_hives()
damage_types()
g.art("beealyzer2", "beealyzer2", kind="gui")
hives()
alveary_blocks()
candles()
chest()
analyzer()
escritoire()
recipes()
