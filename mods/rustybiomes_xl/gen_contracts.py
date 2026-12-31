import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MOD = "rustybiomes_xl"
NS = MOD + ":"
OUTLINE = ROOT / "planning/mods" / (MOD + ".features.json")
OUT = ROOT / "planning/mods" / (MOD + ".contract")
TEX = ROOT / "mods" / MOD / "content/assets" / MOD / "textures"
AMAP = ROOT / "mods" / MOD / "asset-map.json"

def floor(ground):
    fill = f"execute positioned {{x}} {{y}} {{z}} run fill ~-2 ~ ~-2 ~2 ~ ~2 {ground}"
    return [{"ctl": ["command", fill], "at": [0, 0, 0]}, {"tp": [0, 1, -2]}]


GROUND = floor("minecraft:grass_block")
PAD = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~ ~-1 ~1 ~ ~2 minecraft:grass_block"], "at": [0, 0, 0]}]
SOIL = [{"setblock": [0, 0, 0, "minecraft:grass_block"]}]
AIR = "minecraft:air"
TOOLS = {"axe": "minecraft:wooden_axe", "pickaxe": "minecraft:wooden_pickaxe"}
STATIC = ("hardness", "resistance", "tool", "tier", "sound", "flammable", "drops", "tint", "fuel_ticks", "tags",
          "states", "growth", "generates", "dye", "dye_name", "forestry", "fence_offset", "place_light",
          "plant_type", "no_collision", "base", "notes", "not_vanilla", "not_shared", "reason", "recipes")
CROSS = {"autumn_shrub", "hydrangea", "buttercup", "purple_flower", "root", "toadstool", "calla_lily",
         "brown_grass", "short_brown_grass", "dead_grass", "tall_dead_grass", "dead_yellow_grass", "tiny_cactus", "cat_tail"}
TREES = {
    "tree_acacia": (NS + "acacia_log", ">=6"),
    "tree_autumn": ("minecraft:birch_log", ">=3"),
    "tree_big_autumn": ("minecraft:birch_log", ">=3"),
    "tree_custom_swamp": ("minecraft:oak_log", ">=3"),
    "tree_fir": (NS + "fir_log", ">=10"),
    "tree_huge_fir": (NS + "fir_quarter_log", ">=8"),
    "tree_redwood": (NS + "redwood_quarter_log", ">=8"),
    "tree_legend_oak": ("minecraft:oak_log", ">=8"),
}
PLACED = {"tree_autumn": "tree_brown_autumn", "tree_big_autumn": "tree_brown_autumn_big", "tree_custom_swamp": "tree_swamp"}
SAPLING_WOOD = {"acacia_sapling": NS + "acacia_log", "brown_autumn_sapling": "minecraft:birch_log",
                "orange_autumn_sapling": "minecraft:birch_log", "purple_autumn_sapling": "minecraft:birch_log",
                "yellow_autumn_sapling": "minecraft:birch_log", "fir_sapling": NS + "fir_log"}

outline = json.loads(OUTLINE.read_text(encoding="utf8"))
blocks = {b["id"]: b for b in outline["blocks"]}
items = {i["id"]: i for i in outline["items"]}
features = {f["id"]: f for f in outline["features"]}


def full(name):
    return name if ":" in name else NS + name


def st(f, *states):
    look = "".join(f"(?=[^\\]]*{re.escape(s)})" for s in states)
    return re.escape(f) + r"\[" + look


def split(attr):
    m = re.match(r"\s*L(\d)\s*:\s*(.+)", attr)
    return int(m.group(1)), m.group(2).strip()


def tool_steps(tool):
    t = TOOLS.get(tool)
    return [{"give": t, "count": 1}, {"hold": t}] if t else []


def tick(n):
    return {"command": f"gamerule random_tick_speed {n}"}


def bonemeal_steps(at, times=1):
    return [{"give": "minecraft:bone_meal", "count": 16}] + [{"use": "minecraft:bone_meal", "on": at}, {"wait": 2}] * times


def break_steps(f, item, tool, ground=True):
    return ([*PAD] if ground else []) + [{"setblock": [0, 1, 0, f]}, {"command": "gamemode survival @s"}] + tool_steps(tool) + \
        [{"wait": 2}, {"break": [0, 1, 0]}, {"tp": [0, 1, 0]}, {"wait": 30}, {"expect_item": [item, ">=1"]}]


def placed_steps(f):
    return [*GROUND, {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 5},
            {"expect_block": [0, 1, 0, re.escape(f)]}]


def refused_steps(f, ground):
    return [*floor(ground), {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]},
            {"wait": 5}, {"expect_block": [0, 1, 0, AIR]}]


def decay_steps(f):
    return [*SOIL, tick(100), {"setblock": [0, 1, 0, f]}, {"setblock": [1, 1, 0, "minecraft:oak_log"]}, {"wait": 2},
            {"setblock": [1, 1, 0, AIR]}, {"wait": 200}, {"expect_blocks": [-1, 1, -1, 1, 2, 1, f, "==0"]}, tick(3)]


def stays_steps(f):
    return [*GROUND, tick(100), {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 2},
            {"setblock": [1, 1, 0, "minecraft:oak_log"]}, {"wait": 2}, {"setblock": [1, 1, 0, AIR]}, {"wait": 200},
            {"expect_block": [0, 1, 0, st(f, "persistent=true")]}, tick(3)]


def shears_steps(f):
    return [*PAD, {"setblock": [0, 1, 0, f + ("[persistent=true]" if f.endswith("_leaves") else "")]}, {"give": "minecraft:shears", "count": 1},
            {"hold": "minecraft:shears"}, {"command": "gamemode survival @s"}, {"wait": 2}, {"break": [0, 1, 0]}, {"tp": [0, 1, 0]}, {"wait": 30},
            {"expect_item": [f, ">=1"]}]


def grow_steps(sap, wood):
    return [*GROUND, {"setblock": [0, 1, 0, sap]}, {"wait": 2}, *bonemeal_steps([0, 1, 0]), {"wait": 40},
            {"expect_blocks": [-3, 1, -3, 3, 12, 3, wood, ">=4"]}]


def huge_steps(sap, wood):
    clear = {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-10 ~1 ~-10 ~11 ~48 ~11 minecraft:air"], "at": [0, 0, 0]}
    steps = [clear] + [{"setblock": [x, 0, z, "minecraft:grass_block"]} for x in (0, 1) for z in (0, 1)]
    steps += [{"setblock": [x, 1, z, sap]} for x in (0, 1) for z in (0, 1)]
    return steps + [*bonemeal_steps([0, 1, 0]),
                    {"wait": 40}, {"expect_blocks": [-3, 1, -3, 4, 14, 4, wood, ">=8"]}]


def lone_steps(sap, wood):
    return [*GROUND, {"setblock": [0, 1, 0, sap]}, {"wait": 2}, *bonemeal_steps([0, 1, 0], 4), {"wait": 40},
            {"expect_blocks": [-3, 1, -3, 4, 14, 4, wood, "==0"]}]


def turner_steps(f):
    steps = [*SOIL, {"setblock": [0, 1, 0, f + "[axis=y]"]}, {"give": NS + "log_turner", "count": 1}]
    for ax in ("x", "z", "y"):
        steps += [{"use": NS + "log_turner", "on": [0, 1, 0]}, {"wait": 2},
                  {"expect_block": [0, 1, 0, st(f, "axis=" + ax)]}]
    return steps


def quarter_turner_steps(f):
    steps = [*SOIL, {"setblock": [0, 1, 0, f + "[axis=y,corner=sw]"]}, {"give": NS + "log_turner", "count": 1}]
    for ax, cor in (("x", "sw"), ("z", "sw"), ("y", "ne")):
        steps += [{"use": NS + "log_turner", "on": [0, 1, 0]}, {"wait": 2},
                  {"expect_block": [0, 1, 0, st(f, "axis=" + ax, "corner=" + cor)]}]
    return steps


def quarter_join_steps(f):
    cells = [[1, 0, 1], [0, 0, 1], [1, 0, 0], [0, 0, 0]]
    steps = [*GROUND, {"give": f, "count": 4}]
    for c in cells:
        steps += [{"tp": [0, 1, -2]}, {"use": f, "on": c}, {"wait": 2}]
    return steps + [{"expect_block": [c[0], 1, c[2], st(f, "corner=")]} for c in cells]


def slab_double_steps(f, tool, item):
    return [*PAD, {"setblock": [0, 1, 0, f + "[type=double]"]}, {"command": "gamemode survival @s"}] + tool_steps(tool) + \
        [{"wait": 2}, {"break": [0, 1, 0]}, {"tp": [0, 1, 0]}, {"wait": 30}, {"expect_item": [item, ">=2"]}]


def craft_steps(result, ingredients):
    steps = [{"give": i, "count": n} for i, n in ingredients]
    shown = result[len(NS):] if result.startswith(NS) else result
    return steps + [{"craft": result}, {"ctl": ["inventory"], "expect": re.escape(shown) + "\""}]


def tree_steps(fid):
    wood, count = TREES[fid]
    return [*GROUND, {"place": "feature", "id": NS + PLACED.get(fid, fid), "at": [0, 1, 0]}, {"wait": 5},
            {"expect_blocks": [-11, 1, -11, 11, 60, 11, wood, count]}]


def quicksand_steps(f):
    return [{"walk_speed": 3, "save": "bare"},
            {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run fill ~-2 ~ ~-2 ~2 ~ ~4 {f}"], "at": [0, 0, 0]},
            {"walk_speed": 3, "save": "sink"}, {"expect_value": "$sink < $bare * 0.5"}]


def scarecrow_place_steps():
    f = NS + "scarecrow"
    return [*GROUND, {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 10},
            {"expect_entity": [f, ">=1"], "radius": 4}]


def scarecrow_break_steps():
    f = NS + "scarecrow"
    return [*GROUND, {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 10}] + \
        [{"attack": f}] * 6 + [{"wait": 10}, {"expect_item": [f, "==1"]}]


def scen(owner, name, level, text, steps):
    return {"name": name, "for": [owner], "level": level, "covers": [text], "steps": steps}


def block_scens(bid, entry, level, text):
    f = full(bid)
    n = entry["name"]
    base = full(entry["base"]) if "base" in entry else None
    tool = entry.get("tool")
    out = []

    def add(steps, label=None):
        out.append(scen(bid, f"{n}: {label or text}", level, text, steps))

    if text.startswith("placed on grass or dirt only"):
        add(placed_steps(f), "placed on grass")
        add(refused_steps(f, "minecraft:stone"), "refused on stone")
    elif text.startswith("placed only on grass or dirt beside water"):
        add([*GROUND, {"setblock": [1, 1, 0, "minecraft:water"]}, {"give": f, "count": 1},
             {"use": f, "on": [0, 0, 0]}, {"wait": 5}, {"expect_block": [0, 1, 0, re.escape(f)]}], "placed beside water")
        add([*GROUND, {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 5},
             {"expect_block": [0, 1, 0, AIR]}], "refused without water")
    elif text.startswith("placed on sand only"):
        add([*floor("minecraft:sand"), {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]},
             {"wait": 5}, {"expect_block": [0, 1, 0, re.escape(f)]}], "placed on sand")
        add(refused_steps(f, "minecraft:grass_block"), "refused on grass")
    elif text.startswith("placed as a bottom half"):
        add([{"setblock": [0, 1, 0, f + "[type=bottom]"]}, {"wait": 2},
             {"expect_block": [0, 1, 0, st(f, "type=bottom")]}])
    elif text.startswith("stairs keep the facing"):
        add([{"setblock": [0, 1, 0, f + "[facing=east]"]}, {"wait": 2},
             {"expect_block": [0, 1, 0, st(f, "facing=east")]}])
    elif text.startswith("axis set by placement"):
        add([*GROUND, {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 5},
             {"expect_block": [0, 1, 0, st(f, "axis=y")]}])
    elif text.startswith("placed by a player on grass") or text.startswith("placed on grass"):
        add(placed_steps(f))
    elif text.startswith("breaks when the ground is removed"):
        add([*SOIL, {"setblock": [0, 1, 0, f]}, {"wait": 2}, {"setblock": [0, 0, 0, AIR]}, {"wait": 5},
             {"expect_block": [0, 1, 0, AIR]}])
    elif text.startswith("decays when no wood"):
        add(decay_steps(f))
    elif text.startswith("user-placed leaves never decay"):
        add(stays_steps(f))
    elif text.startswith("shears give the leaf block") or text.startswith("shears drop grass"):
        add(shears_steps(f))
    elif text.startswith("bonemeal grows it at once"):
        add(grow_steps(f, SAPLING_WOOD[bid]))
    elif text.startswith("a 2x2 of fir_sapling"):
        add(huge_steps(f, NS + "fir_quarter_log"))
    elif text.startswith("a 2x2 of redwood_sapling"):
        add(huge_steps(f, NS + "redwood_quarter_log"))
        add(lone_steps(f, NS + "redwood_quarter_log"), "a lone one does not grow")
    elif text.startswith("an axe breaks it and it drops itself"):
        add(break_steps(f, f, "axe"))
    elif text.startswith("log turner cycles axis up"):
        add(turner_steps(f))
    elif text.startswith("log turner cycles the axis"):
        add(quarter_turner_steps(f))
    elif text.startswith("placement picks the corner"):
        add(quarter_join_steps(f))
    elif text.startswith("breaking drops the same corner"):
        add(break_steps(f, f, None))
    elif text.startswith("breaking with a pickaxe drops"):
        target = text.rsplit(" ", 1)[1]
        target = f if target == "itself" else full(target)
        add(break_steps(f, target, "pickaxe"))
    elif text.startswith("drops itself when broken"):
        add(break_steps(f, f, None))
    elif text.startswith("craft 4 planks from its log"):
        add(craft_steps(f, [(base, 1)]))
    elif text.startswith("craft 6 slabs from 3"):
        add(craft_steps(f, [(base, 3)]))
    elif text.startswith("craft 4 stairs from 6"):
        add(craft_steps(f, [(base, 6)]))
    elif text.startswith("craft 6 walls from 6"):
        add(craft_steps(f, [(base, 6)]))
    elif text.startswith("double state drops two slabs"):
        add(slab_double_steps(f, tool, f))
    elif text.startswith("craft an oak leaves block"):
        add(craft_steps("minecraft:oak_leaves", [(f, 9)]))
    elif text.startswith("craft sand from cracked sand"):
        add(craft_steps("minecraft:sand", [(f, 1), ("minecraft:water_bucket", 1)]))
    elif text.startswith("a player inside slows down"):
        add(quicksand_steps(f))
    else:
        raise SystemExit(f"{bid}: no scenario builder for {text!r}")
    return out


def item_scens(iid, entry, level, text):
    f = full(iid)
    out = []
    if text.startswith("right-click an own log"):
        out.append(scen(iid, "Log Turner: right-click turns a log's axis", level, text,
                        [{"setblock": [0, 0, 0, NS + "fir_log[axis=y]"]}, {"give": f, "count": 1},
                         {"use": f, "on": [0, 0, 0]}, {"wait": 2},
                         {"expect_block": [0, 0, 0, st(NS + "fir_log", "axis=x")]}]))
    elif text.startswith("right-click a block face"):
        out.append(scen(iid, "Scarecrow: right-click a block face places a scarecrow", level, text,
                        scarecrow_place_steps()))
    elif text.startswith("breaking the scarecrow returns"):
        out.append(scen(iid, "Scarecrow: breaking it returns the item", level, text, scarecrow_break_steps()))
    elif text.startswith("crafts in the 3x3 grid"):
        out.append(scen(iid, "Log Turner: crafts from sticks", level, text,
                        craft_steps(f, [("minecraft:stick", 8)])))
    elif text.startswith("crafts from pumpkin"):
        out.append(scen(iid, "Scarecrow: crafts from pumpkin, melon and sticks", level, text,
                        craft_steps(f, [("minecraft:pumpkin", 1), ("minecraft:melon", 1), ("minecraft:stick", 1)])))
    elif text.startswith("crafts from a cactus block"):
        out.append(scen(iid, "Cactus Paste: crafts from a cactus block", level, text,
                        craft_steps(f, [("minecraft:cactus", 1)])))
    elif text.startswith("smelts to green dye"):
        out.append(scen(iid, "Cactus Paste: smelts to green dye", level, text,
                        [{"give": f, "count": 1}, {"smelt": f}, {"ctl": ["inventory"], "expect": "minecraft:green_dye"}]))
    else:
        raise SystemExit(f"{iid}: no scenario builder for {text!r}")
    return out


def feature_scens(fid, level, text):
    if text.startswith("located by locate biome"):
        return [scen(fid, f"{features[fid]['name']}: found by locate biome", level, text,
                     [{"command": f"locate biome {NS}{fid}"}, {"expect_message": "is at \\["}])]
    if text.startswith("placed as a feature grows its trunk"):
        wood, count = TREES[fid]
        return [scen(fid, f"{features[fid]['name']}: placed as a feature grows its trunk", level, text,
                     tree_steps(fid))]
    raise SystemExit(f"{fid}: no scenario builder for {text!r}")


def shape_of(bid, entry):
    if bid.endswith("_sapling") or bid in CROSS:
        return "cross"
    if "shape" in entry:
        return entry["shape"]
    return "full"


SHEET = "extrabiomes/extrabiomes.png"


def cell(index):
    return f"{SHEET}#{index}"


def quarter_faces(kind):
    return {"top": cell(160 + 2 * kind), "bottom": cell(160 + 2 * kind), "front": cell(145 + 2 * kind),
            "back": cell(192 + 2 * kind), "left": cell(144 + 2 * kind), "right": cell(193 + 2 * kind)}


def plain(index):
    return {"all": cell(index)}


FACE_CELLS = {
    "brown_autumn_leaves": plain(4), "orange_autumn_leaves": plain(6),
    "purple_autumn_leaves": plain(8), "yellow_autumn_leaves": plain(10),
    "fir_leaves": plain(81), "redwood_leaves": plain(83), "acacia_leaves": plain(85),
    "brown_autumn_sapling": plain(16), "orange_autumn_sapling": plain(17), "purple_autumn_sapling": plain(18),
    "yellow_autumn_sapling": plain(19), "fir_sapling": plain(20), "redwood_sapling": plain(21),
    "acacia_sapling": plain(22),
    "fir_log": {"top": cell(113), "bottom": cell(113), "front": cell(97), "back": cell(97), "left": cell(97),
                "right": cell(97)},
    "acacia_log": {"top": cell(114), "bottom": cell(114), "front": cell(98), "back": cell(98), "left": cell(98),
                   "right": cell(98)},
    "redwood_quarter_log": quarter_faces(0), "fir_quarter_log": quarter_faces(1),
    "oak_quarter_log": quarter_faces(2),
    "redwood_planks": plain(4), "fir_planks": plain(5), "acacia_planks": plain(6),
    "redwood_slab": plain(128), "fir_slab": plain(129), "acacia_slab": plain(130),
    "redwood_stairs": plain(4), "fir_stairs": plain(5), "acacia_stairs": plain(6),
    "red_rock": plain(2), "red_cobblestone": plain(12), "red_rock_bricks": plain(11),
    "red_rock_slab": {"top": cell(14), "bottom": cell(14), "side": cell(13)},
    "red_cobblestone_slab": plain(12), "red_rock_brick_slab": plain(11),
    "red_cobblestone_stairs": plain(12), "red_rock_brick_stairs": plain(11), "red_cobblestone_wall": plain(12),
    "autumn_shrub": plain(32), "hydrangea": plain(33), "buttercup": plain(34), "purple_flower": plain(35),
    "tiny_cactus": plain(36), "root": plain(37), "toadstool": plain(38), "calla_lily": plain(39),
    "brown_grass": plain(48), "short_brown_grass": plain(49), "dead_grass": plain(50),
    "tall_dead_grass": plain(51), "dead_yellow_grass": plain(52),
    "cat_tail": plain(79), "leaf_pile": plain(64), "cracked_sand": plain(0), "quicksand": plain(1),
}


def faces_of(bid):
    return FACE_CELLS[bid]


def build_block(bid):
    entry = blocks[bid]
    scens = []
    for attr in entry["attributes"]:
        level, text = split(attr)
        scens += block_scens(bid, entry, level, text)
    d = {"id": bid, "java": entry["java"], "shape": shape_of(bid, entry),
         "facing": "horizontal" if bid.endswith("_stairs") else "none", "faces": {} if shape_of(bid, entry) == "cross" else faces_of(bid),
         "gui": None, "energy": None}
    d.update({k: entry[k] for k in STATIC if k in entry})
    d["scenarios"] = scens
    return d


def build_item(iid):
    entry = items[iid]
    scens = []
    for attr in entry["attributes"]:
        level, text = split(attr)
        scens += item_scens(iid, entry, level, text)
    d = {"id": iid, "java": entry["java"], "sprite": entry["sprite"], "max_stack": entry["max_stack"],
         "durability": entry["durability"], "scenarios": scens}
    d.update({k: entry[k] for k in STATIC if k in entry})
    return d


def build_feature(fid):
    entry = features[fid]
    scens = []
    for attr in entry["attributes"]:
        level, text = split(attr)
        scens += feature_scens(fid, level, text)
    d = {"id": fid, "name": entry["name"], "spec": entry["spec"], "attributes": entry["attributes"],
         "scenarios": scens}
    d.update({k: entry[k] for k in STATIC if k in entry})
    return d


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    count = {"blocks": 0, "items": 0, "features": 0, "scenarios": 0}
    for bid in blocks:
        d = build_block(bid)
        (OUT / f"{bid}.json").write_text(json.dumps(d, indent=2) + "\n", encoding="utf8")
        count["blocks"] += 1
        count["scenarios"] += len(d["scenarios"])
    for iid in items:
        d = build_item(iid)
        (OUT / f"{iid}.json").write_text(json.dumps(d, indent=2) + "\n", encoding="utf8")
        count["items"] += 1
        count["scenarios"] += len(d["scenarios"])
    for fid in features:
        d = build_feature(fid)
        (OUT / f"{fid}.json").write_text(json.dumps(d, indent=2) + "\n", encoding="utf8")
        count["features"] += 1
        count["scenarios"] += len(d["scenarios"])
    amap = json.loads(AMAP.read_text(encoding="utf8"))
    generated = []
    for png in sorted(TEX.rglob("*.png")):
        rel = png.relative_to(ROOT / "mods" / MOD).as_posix()
        generated.append({"out": rel, "origin": "generated", "size": 16, "src": "art/paint.py"})
    amap["generated"] = generated
    AMAP.write_text(json.dumps(amap, indent=2) + "\n", encoding="utf8")
    print(json.dumps(count))


if __name__ == "__main__":
    main()
