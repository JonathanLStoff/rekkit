"""Backpacks, mail items, frames, bee and tree tools, apiarist armour, bee carts and the vial: art, item files, menus,
hand recipes, contracts and scenarios. What a held item or cart does is the Rust hook's.

The hook keeps, in custom_data: a backpack's "mode" = "locked" | "receive" | "resupply" (none: normal), a letter's
"state" = "stamped" | "opened" | "emptied" and "size" = "small" | "big". Menu slot 300+n is the original's slot n."""
import json
import shutil

import gen_lib as g
from gen_steps import holds, items, put, test, wait

F = "forustry:"
ALL = {e["id"]: e for e in json.loads((g.ROOT / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))["items"]}
WHITE = 16777215
# definition -> primary colour, V of the recipe
PACKS = {"miner": (3545213, "#c:ingots/iron"), "digger": (3554501, "minecraft:stone"), "forester": (3437607, "#minecraft:logs"),
         "hunter": (4268565, "minecraft:feather"), "adventurer": (8370370, "minecraft:bone"),
         "builder": (14498362, "minecraft:clay_ball")}
NATURAL = {"apiarist": 12882493, "lepidopterist": 10050353}
T1 = [f"{n}_bag" for n in PACKS]
T2 = [f"{n}_bag_t2" for n in PACKS]
NATURALS = [f"{n}_bag" for n in NATURAL]
BAGS = T1 + T2 + NATURALS
# tier -> primary colour, secondary colour, crafting ingredient
STAMPS = {1: (4885671, WHITE, "forustry:apatite"), 2: (15255572, WHITE, "minecraft:copper_ingot"),
          5: (10225415, WHITE, "#c:ingots/tin"), 10: (8114616, WHITE, "#c:ingots/gold"),
          20: (16748593, 16775133, "#c:gems/diamond"), 50: (6566359, 16775133, "#c:gems/emerald"),
          100: (14102970, 16775133, "minecraft:nether_star")}
FRAMES = {"untreated": 80, "impregnated": 240, "proven": 720}
# id -> texture, equip slot, armour points (vanilla 1.7.10 CLOTH)
ARMOR = {"apiarist_hat": ("apiaristHelmet", "head", 1), "apiarist_chest_armour": ("apiaristChest", "chest", 3),
         "apiarist_legs": ("apiaristLegs", "legs", 2), "apiarist_boots": ("apiaristBoots", "feet", 1)}
CARTS = {"minecart_beehouse": ("cart.beehouse", "bee_house"), "minecart_apiary": ("cart.apiary", "apiary")}
HIVES = [f"beehive_{n}" for n in ("swarm", "forest", "meadows", "desert", "jungle", "end", "snow", "swamp")]
sprites, facts = {}, {}


def make(name, sprite, *, max_stack=1, use=None, handheld=False, components=None, **more):
    g.item(name, ALL[name]["name"], sprite, max_stack=max_stack, **({"components": components} if components else {}))
    if handheld:
        g.write(g.ASSETS / f"models/item/{name}.json", {"parent": "minecraft:item/handheld",
                "textures": {"layer0": f"{F}item/{sprite}"}})
    facts[name] = {"max_stack": max_stack, "durability": (components or {}).get("minecraft:max_damage"), "use": use, **more}


def flat(model, *textures):
    g.write(g.ASSETS / f"models/item/{model}.json", {"parent": "minecraft:item/generated",
            "textures": {f"layer{n}": f"{F}item/{t}" for n, t in enumerate(textures)}})


def shown(model, *colours):
    return {"type": "minecraft:model", "model": f"{F}item/{model}",
            **({"tints": [{"type": "minecraft:constant", "value": c} for c in colours]} if colours else {})}


def by_data(name, cases, fallback):
    """items/<name>.json: the first of `cases` (snbt, model) that custom_data holds."""
    for data, model in reversed(cases):
        fallback = {"type": "minecraft:condition", "property": "minecraft:component", "predicate": "minecraft:custom_data",
                    "value": data, "on_true": model, "on_false": fallback}
    g.write(g.ASSETS / f"items/{name}.json", {"model": fallback})


# ---- backpacks
MODES = ("neutral", "locked", "receive", "resupply")
cloth = {t: g.art(f"backpacks/{t}.cloth", f"backpack_{t}_cloth", kind="item") for t in ("t1", "t2")}
for t in ("t1", "t2"):
    g.art(f"backpacks/{t}.outline", f"backpack_{t}_outline", kind="item")
for mode in MODES:
    g.art(f"backpacks/{mode}", f"backpack_{mode}", kind="item")
for name in BAGS:
    tier = "t2" if name.endswith("_t2") else "t1"
    kind = name.split("_")[0]
    colour = NATURAL.get(kind) or PACKS[kind][0]
    make(name, f"backpack_{tier}_cloth", use="right-click: its slots; sneak right-click: next mode, or move items to or from a chest")
    sprites[name] = cloth[tier]
    for mode in MODES:
        flat(f"backpack_{tier}_{mode}", f"backpack_{tier}_cloth", f"backpack_{tier}_outline", f"backpack_{mode}")
    flat(name, f"backpack_{tier}_cloth", f"backpack_{tier}_outline", "backpack_neutral")
    by_data(name, [(f'{{mode:"{m}"}}', shown(f"backpack_{tier}_{m}", colour, WHITE, WHITE)) for m in MODES[1:]],
            shown(name, colour, WHITE, WHITE))

# ---- letters, stamps, catalogue
STATES, SIZES = ("fresh", "stamped", "opened", "emptied"), ("", "small", "big")
for n in range(3):
    for state in STATES:
        sprites.setdefault("letters", []).append(g.art(f"mail/letter.{n}.{state}", f"letter_{n}_{state}", kind="item"))
        flat(f"letter_{n}_{state}", f"letter_{n}_{state}")
make("letters", "letter_0_fresh", max_stack=64, use="right-click with a single letter: the letter screen")
cases = [("{" + ",".join(([f'size:"{size}"'] if size else []) + ([f'state:"{state}"'] if state != "fresh" else [])) + "}",
          shown(f"letter_{n}_{state}")) for n, size in reversed(list(enumerate(SIZES))) for state in reversed(STATES)
         if size or state != "fresh"]
by_data("letters", cases, shown("letter_0_fresh"))

stamp = [g.art(f"stamps.{n}", f"stamps_{n}", kind="item") for n in (0, 1)]
for value, (first, second, ingredient) in STAMPS.items():
    name = f"stamps_{value}n"
    make(name, "stamps_0", max_stack=64)
    sprites[name] = stamp[0]
    flat(name, "stamps_0", "stamps_1")
    g.write(g.ASSETS / f"items/{name}.json", {"model": shown(name, first, second)})
    if value < 20:
        g.recipe(name, ["XXX", "###", "ZZZ"], {"X": ingredient, "#": "minecraft:paper", "Z": F + "honey_drop"}, count=9)
g.tag("forustry/tags/item/stamps", *[f"stamps_{v}n" for v in STAMPS])
g.named("chat", "mail.wrongstacksize", "Can only write one letter at a time.")

# ---- tools and the rest
sprites["catalogue"] = g.art("catalogue", "catalogue", kind="item")
make("catalogue", "catalogue", use="right-click: the trade stations")
for kind, damage in FRAMES.items():
    name = f"frame_{kind}"
    sprites[name] = g.art(f"frame{kind.title()}", name, kind="item")
    make(name, name, components={"minecraft:max_damage": damage})
g.tag("forustry/tags/block/mineable/scoop", *HIVES)
TOOLS = {"scoop": ("scoop", 10, "#forustry:mineable/scoop", 1),
         # the hook damages a grafter on the leaves it grafts: the original takes no wear for a broken block
         "grafter": ("grafter", 4, "#minecraft:leaves", 0), "grafter_proven": ("grafterProven", 149, "#minecraft:leaves", 0)}
for name, (texture, damage, blocks, wear) in TOOLS.items():
    sprites[name] = g.art(texture, name, kind="item")
    make(name, name, handheld=True, components={"minecraft:max_damage": damage, "minecraft:tool": {
        "rules": [{"blocks": blocks, "speed": 4.0, "correct_for_drops": True}], "damage_per_block": wear}})
for name, texture, use in (("habitat_locator", "biomefinder", "right-click: the habitat screen"),
                           ("imprinter", "imprinter", "right-click: the imprinter screen"),
                           ("beealyzer", "beealyzer", "right-click: analyses a bee for one honey drop"),
                           ("treealyzer", "treealyzer", "right-click: analyses a tree"),
                           ("flutterlyzer", "flutterlyzer", "right-click: analyses a butterfly")):
    sprites[name] = "forustry/textures/items/biomefinder.png" if name == "habitat_locator" else g.art(texture, name, kind="item")
    make(name, name, use=use)
# The locator's needle, turned as a lodestone compass: a model for each of its 32 frames (the first points ahead), whose textures the mod keeps.
NEEDLES = 32
turns = ["habitat_locator", *(f"habitat_locator_{n:02}" for n in range(1, NEEDLES))]
for name in turns:
    flat(name, name)
g.write(g.ASSETS / "items/habitat_locator.json", {"model": {"type": "minecraft:range_dispatch", "property": "minecraft:compass",
        "target": "lodestone", "scale": NEEDLES,
        "entries": [{"threshold": max(n - 0.5, 0), "model": shown(turns[n % NEEDLES])} for n in range(NEEDLES + 1)]}})
for name, (texture, slot_name, points) in ARMOR.items():
    sprites[name] = g.art(texture, name, kind="item")
    make(name, name, components={
        "minecraft:max_damage": 100,
        "minecraft:equippable": {"slot": slot_name, "asset_id": F + "apiarist"},
        "minecraft:attribute_modifiers": [{"type": "minecraft:armor", "id": F + name, "amount": points,
                                          "operation": "add_value", "slot": slot_name}]},
         armor=points, armor_slot=slot_name)
for number, layer in ((1, "humanoid"), (2, "humanoid_leggings")):
    source = g.NEW / f"items/apiarist_armor_{number}.png"
    worn = g.ASSETS / f"textures/entity/equipment/{layer}/apiarist.png"
    if g.replaced(worn):
        continue
    worn.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, worn)
    g.mapped("copies", {"from": source.relative_to(g.ROOT).as_posix(),
                        "out": worn.relative_to(g.ROOT / "mods" / g.MOD).as_posix(), "origin": "original"})
g.write(g.ASSETS / "equipment/apiarist.json",
        {"layers": {layer: [{"texture": F + "apiarist"}] for layer in ("humanoid", "humanoid_leggings")}})
for name, (texture, housing) in CARTS.items():
    sprites[name] = g.art(texture, name, kind="item")
    make(name, name, use="right-click a rail: places the cart")
    g.recipe(name, ["B", "C"], {"B": F + housing, "C": "minecraft:minecart"})
sprites["vial_catalyst"] = g.art("vialCatalyst", "vial_catalyst", kind="item")
make("vial_catalyst", "vial_catalyst", max_stack=64)

# ---- menus and their pictures
BAG_MENUS = [(n, 125 if n in NATURALS else 45 if n in T2 else 15) for n in BAGS]
for menu, slots in (*BAG_MENUS, ("letter", 22), ("catalogue", 1),
                    ("beealyzer", 7), ("treealyzer", 7), ("flutterlyzer", 7), ("imprinter", 2), ("habitat_locator", 3)):
    g.write(g.DATA / f"horizon/menu/{menu}.json", {"slots": slots, "data_slots": 24})
for source, name in (("backpack", "backpack"), ("backpackT2", "backpack_t2"), ("apiaristinventory", "naturalist_backpack"),
                     ("letter", "letter"), ("alyzer", "alyzer"), ("imprinter", "imprinter"), ("biomefinder", "biomefinder")):
    g.art(source, name, kind="gui")

# ---- recipes
STICK, WOOL, STRING, SILK = "minecraft:stick", "#minecraft:wool", "minecraft:string", F + "woven_silk"
for name, v, y in [(f"{n}_bag", v, "#c:chests/wooden") for n, (_, v) in PACKS.items()] + \
        [(f"{n}_bag", STICK, f"{F}{n}_chest") for n in NATURAL]:
    g.recipe(name, ["X#X", "VYV", "X#X"], {"#": WOOL, "X": STRING, "V": v, "Y": y})
for name, pattern in (("apiarist_hat", ["###", "# #"]), ("apiarist_chest_armour", ["# #", "###", "###"]),
                      ("apiarist_legs", ["###", "# #", "# #"]), ("apiarist_boots", ["# #", "# #"])):
    g.recipe(name, pattern, {"#": SILK})
g.recipe("habitat_locator", [" X ", "X#X", " X "], {"#": "minecraft:redstone", "X": "#c:ingots/bronze"})
g.recipe("scoop", ["#X#", "###", " # "], {"#": STICK, "X": WOOL})
g.recipe("grafter", ["  B", " # ", "#  "], {"B": "#c:ingots/bronze", "#": STICK})
for kind, stick in (("untreated", STICK), ("impregnated", F + "impregnated_stick")):
    g.recipe(f"frame_{kind}", ["###", "#S#", "###"], {"#": stick, "S": STRING})
g.shapeless("letters", ["minecraft:paper", "#forustry:propolis"])
g.shapeless("catalogue", ["#forustry:stamps", "minecraft:book"])
g.write(g.DATA / "recipe/paper_from_letters.json", {"type": "minecraft:crafting_shaped", "pattern": ["###"],
        "key": {"#": F + "letters"}, "result": {"id": "minecraft:paper", "count": 1}})

# ---- scenarios
SCENARIOS = {}


def add(label, level, names, *steps, only=None, of=None):
    """One scenario for `names`, covering their attributes of this level (those holding `only`, if given);
    `of` takes the attributes of another level: the contract wants a level-2 scenario of every item with a use."""
    covers = sorted({a.split(": ", 1)[1] for n in names for a in ALL[n].get("attributes", [])
                     if a.startswith(f"L{of or level}: ") and (only is None or only in a)})
    assert covers, label
    SCENARIOS.setdefault(names[0], []).append({**test(label, level, covers, *steps), "for": names})


SURVIVAL, CLEAR = {"command": "gamemode survival @a"}, {"command": "clear @a"}
ESC = [{"key": "escape"}, wait(5)]
USED = [{"use_item": 0.2}, wait(5)]
SNEAK, STAND = [{"key": "shift", "action": "down"}, wait(5)], [{"key": "shift", "action": "up"}, wait(5)]


def full(item):
    return item if ":" in item.partition("[")[0] else F + item


def held(item):
    return {"hold": full(item)}


def give(item, count=1):
    return {"give": full(item), "count": count}


def have(item, count):
    return {"expect_item": [full(item), count]}


def click(n, shift=False):
    return {"click_slot": n, **({"shift": True} if shift else {})}


def slot(n, item, count="==1"):
    return {"expect_slot": [n, full(item), count]}


def screen(n=300):
    return {"ctl": ["ui"], "expect": f"slot-{n}"}


def photo(name, before=None):
    """A picture of the open screen, its upper part changed since the picture `before`."""
    return {"expect_photo": {"name": name, "no_magenta": True,
                             **({"diff_from": before, "region": [0.35, 0.25, 0.6, 0.5]} if before else {})}}


def inventory(regex):
    return {"ctl": ["inventory"], "expect": regex}


def opened(item, *gives, data=""):
    """`item` in hotbar slot 0, `gives` (id or (id, count)) in 1 on, the item's screen open."""
    return [CLEAR, held(item + data), [give(*(x if isinstance(x, tuple) else (x,))) for x in gives], USED]


def move(hotbar, to):
    return [click(hotbar), click(to)]


ORE, DIRT, COAL = "minecraft:coal_ore", "minecraft:dirt", "minecraft:coal"
DRONE, FLY, SAPLING, DROP = "bee_drone_ge", "butterfly_ge", "sapling", "honey_drop"

# backpacks
# the tooltip and the drawn icon have no probe: the mode the icon follows and the slots the count names stand for them
for size, bags in ((15, T1), (45, T2), (125, NATURALS)):
    add(f"a {size}-slot backpack item", 1, bags, SURVIVAL,
        [[CLEAR, held(f'{bag}[custom_data={{mode:"locked"}}]'), wait(5), inventory(f"{bag}.*locked|locked.*{bag}"), USED,
          screen(299 + size), ESC] for bag in bags])
for label, bags, last, thing in (("small backpacks have 15 slots", T1, 314, {"miner": ORE, "digger": "minecraft:gravel",
                                  "forester": "minecraft:oak_log", "hunter": "minecraft:feather", "builder": "minecraft:torch"}),
                                 ("woven backpacks have 45 slots", T2, 344, None)):
    steps = [SURVIVAL]
    for bag in bags:
        inside = {"miner": ORE, "digger": "minecraft:gravel", "forester": "minecraft:oak_log", "hunter": "minecraft:feather",
                  "builder": "minecraft:torch"}.get(bag.split("_")[0])
        steps += [opened(bag, inside), move(1, last), slot(last, inside), ESC] if inside else \
            [opened(bag), screen(last), ESC]
    add(label, 2, bags, *steps, only="GUI")
add("naturalist backpacks have 125 slots", 2, NATURALS, SURVIVAL, opened("apiarist_bag", DRONE), move(1, 300), slot(300, DRONE),
    screen(424), ESC, opened("lepidopterist_bag", FLY), move(1, 300), slot(300, FLY), screen(424), only="GUI")
add("sneak right-click cycles the four modes", 2, BAGS, SURVIVAL, CLEAR, held("miner_bag"), SNEAK,
    [[USED, inventory(mode)] for mode in ("locked", "receive", "resupply")], USED, have("miner_bag", "==1"),
    {"ctl": ["inventory"], "expect": r'(?s)^(?!.*(locked|receive|resupply)).*miner_bag'}, STAND, only="sneak right-click in air")
for kind, good, bad in (("miner", ORE, DIRT), ("digger", "minecraft:gravel", ORE), ("forester", "minecraft:oak_log", DIRT),
                        ("hunter", "minecraft:feather", DIRT), ("builder", "minecraft:torch", "minecraft:feather"),
                        ("adventurer", None, DIRT)):
    pair = [f"{kind}_bag", f"{kind}_bag_t2"]
    steps = [SURVIVAL]
    for bag in pair:
        steps += [opened(bag, *([good, bad] if good else [bad])), screen(), [click(1, shift=True), click(2, shift=True)] if good
                  else click(1, shift=True), wait(5), [slot(300, good), slot(301, bad, "==0")] if good else slot(300, bad, "==0"),
                  have(bad, "==1"), ESC]
    add(f"the {kind} backpacks take only their own", 3, pair, *steps, only="accept list allows")
add("naturalist backpacks take only their insects", 3, NATURALS, SURVIVAL,
    [[opened(bag, bee, DIRT), click(1, shift=True), click(2, shift=True), wait(5), slot(300, bee), slot(301, DIRT, "==0"), ESC]
     for bag, bee in (("apiarist_bag", DRONE), ("lepidopterist_bag", FLY))], only="accept list allows")
add("no backpack goes into a backpack", 3, BAGS, SURVIVAL, opened("builder_bag", "miner_bag"), screen(), click(1, shift=True),
    wait(5), slot(300, "miner_bag", "==0"), have("miner_bag", "==1"), only="never accepted")
add("a receiving backpack pulls from a chest", 4, BAGS, SURVIVAL, put(0, 0, 0, "minecraft:chest", Items=items((ORE, 8), (DIRT, 8))),
    CLEAR, held('miner_bag[custom_data={mode:"receive"}]'), SNEAK, {"use": F + "miner_bag", "on": [0, 0, 0]}, wait(5), STAND,
    holds(0, 0, 0, ORE, "==0"), holds(0, 0, 0, DIRT, "==8"), {"look": [0, -60]}, USED, slot(300, ORE, "==8"))
add("a backpack empties itself into a chest", 4, BAGS, SURVIVAL, put(0, 0, 0, "minecraft:chest"), opened("miner_bag", (ORE, 8)),
    move(1, 300), slot(300, ORE, "==8"), ESC, SNEAK, {"use": F + "miner_bag", "on": [0, 0, 0]}, wait(5), STAND,
    holds(0, 0, 0, ORE, "==8"), {"look": [0, -60]}, USED, screen(), slot(300, ORE, "==0"))
add("a backpack keeps its contents and mode", 5, BAGS, SURVIVAL, opened("miner_bag", (ORE, 8)), move(1, 300), ESC, SNEAK, USED,
    STAND, {"reload_chunk": True}, wait(5), inventory("locked"), USED, slot(300, ORE, "==8"))
drop = {"summon": "minecraft:item", "at": [0, 0, -1.5], "nbt": f'{{Item:{{id:"{ORE}",count:4}},PickupDelay:0s}}'}
add("pickup stows into a backpack unless locked", 6, BAGS, SURVIVAL, CLEAR, held("miner_bag"), drop, wait(20), USED,
    slot(300, ORE, "==4"), ESC, CLEAR, held('miner_bag[custom_data={mode:"locked"}]'), drop, wait(20), have(ORE, "==4"), USED,
    screen(), slot(300, ORE, "==0"), only="pickup stows")
add("a resupplying backpack tops up a stack", 6, BAGS, SURVIVAL,
    opened("miner_bag", (COAL, 8), data='[custom_data={mode:"resupply"}]'), move(1, 300), slot(300, COAL, "==8"), ESC, give(COAL),
    wait(100), have(COAL, "==9"), only="RESUPPLY tops up")

# mail
add("one letter opens its screen", 2, ["letters"], SURVIVAL, opened("letters", DIRT), move(1, 300), slot(300, DIRT), screen(321))
add("two letters are not one", 2, ["letters"], SURVIVAL, CLEAR, give("letters", 2), held("letters"), USED,
    {"expect_message": "(?i)one letter at a time|wrongstacksize"})
add("a letter keeps what is in it", 5, ["letters"], SURVIVAL, opened("letters", (DIRT, 5), "stamps_1n"), move(1, 300),
    move(2, 318), ESC, have(DIRT, "==0"), {"reload_chunk": True}, wait(5), USED, slot(300, DIRT, "==5"), slot(318, "stamps_1n"))
for values in ((1, 2, 5, 10), (20, 50, 100)):
    names = [f"stamps_{v}n" for v in values]
    add(f"the postage slots take {values[0]}n stamps and up, nothing else", 2, names, SURVIVAL, opened("letters", DIRT, *names),
        move(1, 318), screen(318), slot(318, DIRT, "==0"), click(1),
        [[move(n + 2, 318 + n), slot(318 + n, name)] for n, name in enumerate(names)])
add("the catalogue opens", 2, ["catalogue"], SURVIVAL, opened("catalogue"), {"ctl": ["ui"], "expect": "slot-9"})
from gen_mail import SHOP, station  # noqa: E402
add("the catalogue addresses the next letter to the station it shows", 4, ["catalogue"], station("Pickshop", SHOP),
    {"key": "escape"}, wait(5), {"command": "forustry mail virtualize Pickshop"}, {"command": "clear @a"},
    {"give": F + "letters", "count": 1}, {"look": [0, -60]}, opened("catalogue"),
    {"click_at": [164, 120], "size": [194, 227]}, wait(5), {"hold": F + "letters"}, {"look": [0, -60]}, {"use_item": 0.2}, wait(5),
    {"key": "escape"}, wait(5), {"ctl": ["inventory"], "expect": "Pickshop"})


# frames: one queen's cycle (550 ticks) takes the last point of wear
def framed(x, kind, damage):
    bees = f'{{Slot:0b,id:"{F}bee_princess_ge",count:1}},{{Slot:1b,id:"{F}{DRONE}",count:1}}'
    frame = f'{{Slot:9b,id:"{F}frame_{kind}",count:1,components:{{"minecraft:damage":{damage}}}}}'
    return [put(x, 0, 1, "minecraft:dandelion"), put(x, 0, 0, "apiary", Items=f"[{bees},{frame}]")]


frames = [f"frame_{k}" for k in FRAMES]
add("a queen wears her frame out", 2, frames, {"command": "time set day"}, {"command": "weather clear"},
    [framed(2 * x, kind, damage - 1) for x, (kind, damage) in enumerate(FRAMES.items())],
    [holds(2 * x, 0, 0, F + name, "==1") for x, name in enumerate(frames)], wait(1400),
    [holds(2 * x, 0, 0, F + name, "==0") for x, name in enumerate(frames)])
add("a worn frame stays worn", 5, frames, put(0, 0, 0, "minecraft:chest", Items="[" + ",".join(
    f'{{Slot:{n}b,id:"{F}{name}",count:1,components:{{"minecraft:damage":{33 + n}}}}}' for n, name in enumerate(frames)) + "]"),
    {"reload_chunk": True}, wait(5), [{"expect_data": [0, 0, 0, rf'damage"?\s*:\s*{33 + n}']} for n in range(3)])

# scoop and grafters
HIVE = put(0, 0, 0, "beehive_forest")


def broken(x=0):
    return [{"break": [x, 0, 0]}, wait(10)]


FETCH = [{"tp": [0, 0, 0]}, wait(30)]
add("a scoop takes a hive's bees", 2, ["scoop"], SURVIVAL, HIVE, CLEAR, held("scoop"), broken(), FETCH,
    have("bee_princess_ge", ">=1"), only="harvests")
add("a scoop has 10 uses", 2, ["scoop"], SURVIVAL, HIVE, CLEAR, held("scoop[damage=9]"), have("scoop", "==1"), broken(),
    have("scoop", "==0"), only="durability")
add("a used scoop stays used", 5, ["scoop"], put(0, 0, 0, "minecraft:chest", Items=
    f'[{{Slot:0b,id:"{F}scoop",count:1,components:{{"minecraft:damage":7}}}}]'), {"reload_chunk": True}, wait(5),
    {"expect_data": [0, 0, 0, r'damage"?\s*:\s*7']})
add("grafters have 4 and 149 uses", 2, ["grafter", "grafter_proven"], SURVIVAL,
    [[put(0, 0, 0, "leaves"), CLEAR, held(f"{name}[damage={uses - 1}]"), have(name, "==1"), broken(), have(name, "==0")]
     for name, uses in (("grafter", 4), ("grafter_proven", 149))])
add("a grafted leaf drops its sapling", 3, ["grafter", "grafter_proven"], SURVIVAL,
    [[CLEAR, [put(x, 0, 0, "leaves") for x in range(3)], held(name), [[broken(x), {"tp": [x, 0, 0]}, wait(30)] for x in range(3)],
      have(SAPLING, "==3"), {"tp": [0, 0, -2]}] for name in ("grafter", "grafter_proven")])

# armour
armor = list(ARMOR)
SEEN = {"attribute": "minecraft:armor", "target": "@s"}
add("apiarist armour is worn", 2, armor, SURVIVAL, {**SEEN, "save": "bare"},
    [{"equip": F + n, "slot": ARMOR[n][1]} for n in armor], wait(5), {**SEEN, "save": "worn"},
    {"expect_value": "$worn == $bare + 7"})
add("apiarist armour breaks after 100", 2, armor, SURVIVAL, {**SEEN, "save": "bare"},
    [{"equip": F + n + "[damage=99]", "slot": ARMOR[n][1]} for n in armor], wait(5),
    {"damage": 8, "type": "minecraft:mob_attack", "save": "lost"}, wait(5), {**SEEN, "save": "after"},
    {"expect_value": "$after == $bare"})

# analyzers
add("the beealyzer analyses a bee for a honey drop", 4, ["beealyzer"], SURVIVAL, opened("beealyzer", (DROP, 2), DRONE),
    move(1, 305), move(2, 300), wait(10), slot(301, DRONE), slot(300, DRONE, "==0"), slot(305, DROP))
add("an analysed bee stays analysed", 5, ["beealyzer"], SURVIVAL, opened("beealyzer", (DROP, 1), DRONE), move(1, 305),
    move(2, 300), wait(10), click(301, shift=True), ESC, {"reload_chunk": True}, wait(5), inventory("(?i)analy[sz]ed"))
add("the treealyzer opens on a tree", 4, ["treealyzer"], SURVIVAL, opened("treealyzer", SAPLING), move(1, 300),
    slot(300, SAPLING), screen(306))
add("the treealyzer leaves its tree as it was", 5, ["treealyzer"], SURVIVAL, opened("treealyzer", SAPLING), move(1, 300), ESC,
    have(SAPLING, "==0"), USED, slot(300, SAPLING))
add("the flutterlyzer opens", 1, ["flutterlyzer"], SURVIVAL, opened("flutterlyzer", FLY), move(1, 300), slot(300, FLY),
    screen(306))
add("the flutterlyzer keeps its butterfly", 5, ["flutterlyzer"], SURVIVAL, opened("flutterlyzer", FLY), move(1, 300), ESC,
    have(FLY, "==0"), {"reload_chunk": True}, wait(5), USED, slot(300, FLY))
add("the imprinter puts out an imprinted bee", 4, ["imprinter"], SURVIVAL, opened("imprinter", DRONE), move(1, 300), wait(10),
    slot(301, DRONE), slot(300, DRONE, "==0"), only="species slots")


for name, thing, of in (("beealyzer", DRONE, 4), ("treealyzer", SAPLING, 4), ("flutterlyzer", FLY, 1), ("imprinter", DRONE, 4)):
    add(f"right-click opens the {name}", 2, [name], SURVIVAL, opened(name, thing), move(1, 300), slot(300 if name != "imprinter"
        else 301, thing), only={"beealyzer": "slot 0", "imprinter": "species slots"}.get(name), of=of)
add("the habitat locator takes a bee", 2, ["habitat_locator"], SURVIVAL, opened("habitat_locator", DRONE), move(1, 300),
    slot(300, DRONE), only="searches")
add("one honey drop starts the locator's search", 2, ["habitat_locator"], SURVIVAL,
    opened("habitat_locator", DRONE, (F + "honey_drop", 2)), move(1, 300), move(2, 302), wait(10), slot(301, DRONE),
    slot(300, DRONE, "==0"), slot(302, F + "honey_drop"), only="searches")
def biome_here(name):
    return {"ctl": ["command", f"execute at @p run fillbiome ~-8 ~-8 ~-8 ~8 ~8 ~8 minecraft:{name}"], "expect": "."}


def needle(points):
    """Whether the locator in the player's hands has a place its needle turns to."""
    test = "if" if points else "unless"
    return {"ctl": ["command", f"execute {test} items entity @p container.* {F}habitat_locator[minecraft:lodestone_tracker]"],
            "expect": "Test passed"}


# out of its bee's biomes the needle points, in one of them it does not
add("the locator's needle points once its search has found a biome", 2, ["habitat_locator"], SURVIVAL, biome_here("desert"),
    opened("habitat_locator", DRONE, (F + "honey_drop", 2)), needle(False), move(1, 300), move(2, 302), wait(10), ESC,
    wait(200), needle(True), biome_here("plains"), wait(40), needle(False), only="points once found")
add("the imprinter shows the species a click picks", 4, ["imprinter"], SURVIVAL, opened("imprinter", DRONE), photo("first"),
    {"click_at": [20, 40], "size": [176, 185]}, wait(5), photo("next", "first"), move(1, 300), wait(10), slot(301, DRONE),
    only="species names")
add("the locator lights its bee's habitats", 4, ["habitat_locator"], SURVIVAL,
    opened("habitat_locator", DRONE, (F + "honey_drop", 2)), photo("dark"), move(1, 300), move(2, 302), wait(10),
    slot(301, DRONE), photo("lit", "dark"), only="lights habitat")

# a sinister queen at work stings whoever stands near her for 4, one less for each piece of the armour
STUNG = "minecraft:custom_data\":{bee:'{\"genome\":[\"speciesSinister\"],\"mate\":[\"speciesSinister\"]}'}"
healthy = lambda test: {"ctl": ["command", f"execute {test} data entity @p {{Health:20f}}"], "expect": "Test passed"}
heal = {"command": "effect give @a minecraft:instant_health 1 5 true"}
add("apiarist armour stops an aggressive queen's sting", 4, armor, SURVIVAL, CLEAR, heal, biome_here("nether_wastes"),
    put(2, 0, 0, "minecraft:soul_sand"), put(2, 1, 0, "minecraft:nether_wart"), healthy("if"),
    put(0, 0, 0, "apiary", Items='[{Slot:0b,id:"forustry:bee_queen_ge",count:1,components:{"' + STUNG + "}}]"), wait(100),
    healthy("unless"), [{"equip": F + n, "slot": ARMOR[n][1]} for n in armor], wait(20), heal, wait(5), healthy("if"),
    wait(120), healthy("if"), only="protects")

# carts: the game's own minecart, which the hook makes a bee cart
RAIL_CART = "minecraft:minecart"


def laid(cart, x):
    return [put(x, 0, 0, "minecraft:rail"), CLEAR, held(cart), {"use": F + cart, "on": [x, 0, 0], "keep": True}, wait(10),
            have(cart, "==0"), {"expect_entity": [RAIL_CART, "==1"], "radius": 1.5}]


carts = list(CARTS)
add("right-click a rail with a bee cart", 2, carts, SURVIVAL, [laid(c, 3 * n) for n, c in enumerate(carts)], of=1)
add("a bee cart is placed on a rail", 1, carts, SURVIVAL, [laid(c, 3 * n) for n, c in enumerate(carts)])
add("a bee cart keeps its bees", 5, ["minecart_beehouse"], SURVIVAL, laid("minecart_beehouse", 0), CLEAR, give(DRONE),
    {"interact_entity": RAIL_CART}, wait(5), move(0, 301), slot(301, DRONE),
    photo("beehouse"), ESC, {"reload_chunk": True}, wait(5),
    CLEAR, {"interact_entity": RAIL_CART}, wait(5), slot(301, DRONE))
add("a broken bee cart leaves its bees and its bee house", 5, ["minecart_beehouse"], SURVIVAL, laid("minecart_beehouse", 0), CLEAR,
    give(DRONE), {"interact_entity": RAIL_CART}, wait(5), move(0, 301), slot(301, DRONE), ESC,
    {"command": "damage @e[type=minecraft:minecart,limit=1,sort=nearest] 100 minecraft:player_attack by @p"}, wait(60),
    {"expect_entity": [RAIL_CART, "==0"], "radius": 8},
    {"command": "execute as @a at @e[type=minecraft:item,limit=1,sort=nearest] run tp @s ~ ~ ~"}, wait(60),
    have("minecraft:minecart", "==1"), have("bee_house", "==1"), have(DRONE, "==1"))
add("a bee cart's queen wears its frame out", 6, ["minecart_apiary"], {"command": "time set day"}, {"command": "weather clear"},
    SURVIVAL, biome_here("plains"), put(1, 0, 1, "minecraft:grass_block"), put(1, 1, 1, "minecraft:dandelion"), laid("minecart_apiary", 0), CLEAR, give("bee_princess_ge"), give(DRONE),
    {"command": f"give @a {F}frame_untreated[minecraft:damage=79]"}, {"interact_entity": RAIL_CART}, wait(5), move(0, 300), move(1, 301), move(2, 309),
    wait(20), slot(309, "frame_untreated"), slot(300, "bee_queen_ge"), photo("apiary"),
    wait(1400), slot(309, "frame_untreated", "==0"))

for name, fact in facts.items():
    g.contract(name, SCENARIOS.get(name, []), type="item", id=name, java=ALL[name].get("java"), sprite=sprites[name], **fact)
left = {a for n in facts for a in ALL[n].get("attributes", [])}
done = {(f"L{s['level']}: {c}", n) for some in SCENARIOS.values() for s in some for c in s["covers"] for n in s["for"]}
for a in sorted(left):
    missing = [n for n in facts if a in ALL[n].get("attributes", []) and (a, n) not in done]
    if missing:
        print("uncovered:", a, "|", " ".join(missing))
print(f"{len(facts)} items, {sum(map(len, SCENARIOS.values()))} scenarios")
