import collections
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MOD = "thaumrust_4"
NS = MOD + ":"
OUTLINE = ROOT / "planning/mods" / (MOD + ".features.json")
OUT = ROOT / "planning/mods" / (MOD + ".contract")
ASSETS = ROOT / "mods" / MOD / "content/assets" / MOD
RECIPES = ROOT / "mods" / MOD / "content/data" / MOD / "recipe"
STACK_ONE = (r"sword|pickaxe|axe|shovel|hoe|helmet|chestplate|leggings|boots|robe_|hood|cuirass|"
             r"thigh_guards|ring|amulet|girdle|bow$|bucket|mirror|scribing_tools|thaumonomicon|thaumometer|"
             r"primal_crusher|goggles|harness|bell$|resonator|sanity_checker|traveling_trunk|vis_stone|blade")
AIR = "minecraft:air"
GRASS = "minecraft:grass_block"
SHARDS = ("air", "fire", "water", "earth", "order", "entropy")
TOOLS = {"axe": "minecraft:wooden_axe", "pickaxe": "minecraft:wooden_pickaxe"}
CROSS_PARENTS = ("cross", "tintedcross")
GROUND = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~2 ~ ~2 minecraft:grass_block"], "at": [0, 0, 0]},
          {"tp": [0, 1, -2]}]
PAD = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~ ~-1 ~1 ~ ~2 minecraft:grass_block"], "at": [0, 0, 0]}]
CHAMBER = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~ ~-1 ~1 ~2 ~1 minecraft:stone"], "at": [0, 0, 0]},
           {"tp": [0, 1, -2]}]

outline = json.loads(OUTLINE.read_text(encoding="utf8"))
blocks = {b["id"]: b for b in outline["blocks"]}
items = {i["id"]: i for i in outline["items"]}


def full(name):
    return name if ":" in name else NS + name


def tool_of(attrs):
    text = " ".join(attrs)
    if "pickaxe" in text:
        return "pickaxe"
    if re.search(r"\baxe\b", text):
        return "axe"
    return None


def tool_steps(tool):
    t = TOOLS.get(tool)
    return [{"give": t, "count": 1}, {"hold": t}] if t else []


def break_steps(f, item, tool, floor=PAD):
    return [*floor, {"setblock": [0, 1, 0, f]}, {"command": "gamemode survival @s"}] + tool_steps(tool) + \
        [{"wait": 2}, {"break": [0, 1, 0]}, {"tp": [0, 1, 0]}, {"wait": 30}, {"expect_item": [item, ">=1"]}]


def placed_steps(f, floor=GROUND):
    return [*floor, {"give": f, "count": 1}, {"use": f, "on": [0, 0, 0]}, {"wait": 5},
            {"expect_block": [0, 1, 0, re.escape(f)]}]


def light_steps(f, n):
    check = {"ctl": ["command", "execute positioned {x} {y} {z} if predicate {type:\"minecraft:location_check\",predicate:{light:{light:{min:%d,max:%d}}}}" % (n, n)],
             "at": [0, 1, 0], "expect": "Test passed"}
    return [*CHAMBER, {"setblock": [0, 1, 0, f]}, {"wait": 5}, check]


def unbreakable_steps(f):
    return [*CHAMBER, {"setblock": [0, 1, 0, f]}, {"command": "gamemode survival @s"}, {"wait": 2},
            {"break": [0, 1, 0]}, {"wait": 30}, {"expect_block": [0, 1, 0, re.escape(f)]}]


def six_shard_steps(f, tool):
    breaking = [*PAD, {"setblock": [0, 1, 0, f]}, {"command": "gamemode survival @s"}] + tool_steps(tool) + \
        [{"wait": 2}, {"break": [0, 1, 0]}, {"tp": [0, 1, 0]}, {"wait": 30}]
    return breaking + [{"expect_item": [NS + a + "_shard", "==1"]} for a in SHARDS]


def support_steps(f):
    return [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"setblock": [0, 1, 0, f]}, {"wait": 2},
            {"expect_block": [0, 1, 0, re.escape(f)]}, {"setblock": [0, 0, 0, AIR]}, {"wait": 5},
            {"expect_block": [0, 1, 0, re.escape(AIR)]}]


def stair_steps(f):
    return [{"setblock": [0, 1, 0, f + "[facing=east]"]}, {"wait": 2},
            {"expect_block": [0, 1, 0, re.escape(f) + r"\[(?=[^\]]*facing=east)"]}]


def shears_steps(f):
    return [*PAD, {"setblock": [0, 1, 0, f]}, {"give": "minecraft:shears", "count": 1},
            {"hold": "minecraft:shears"}, {"command": "gamemode survival @s"}, {"wait": 2}, {"break": [0, 1, 0]},
            {"tp": [0, 1, 0]}, {"wait": 30}, {"expect_item": [f, ">=1"]}]


def decay_steps(f):
    return [{"command": "gamerule random_tick_speed 100"}, {"setblock": [0, 0, 0, GRASS]},
            {"setblock": [0, 1, 0, f]}, {"setblock": [1, 1, 0, "minecraft:oak_log"]}, {"wait": 2},
            {"setblock": [1, 1, 0, AIR]}, {"wait": 200}, {"expect_blocks": [-1, 1, -1, 1, 2, 1, f, "==0"]},
            {"command": "gamerule random_tick_speed 3"}]


def stack_steps(f, n):
    return [{"give": f, "count": n + 1}, {"expect_slot": [0, re.escape(f), "==%d" % n]},
            {"expect_slot": [1, re.escape(f), "==1"]}]


def slab_steps(f, typ, n, tool):
    return [*PAD, {"setblock": [0, 1, 0, f + "[type=" + typ + "]"]}, {"command": "gamemode survival @s"}] + \
        tool_steps(tool) + [{"wait": 2}, {"break": [0, 1, 0]}, {"tp": [0, 1, 0]}, {"wait": 30},
                            {"expect_item": [f, "==%d" % n]}]


FACT_WORDS = ("stack", "max stack", "not ", "durability", "hardness", "resistance", "light ", "food", "armour",
              "armor", "box", "facing", "sound", "shape", "drops", "rarity", "level", "unbreakable")
FACT_SPLIT = re.compile(r",\s*(?=(?:%s))" % "|".join(re.escape(w) for w in FACT_WORDS), re.IGNORECASE)


def split_facts(raw):
    level, body = raw.split(":", 1)
    pieces = [p.strip() for part in body.split(";") for p in FACT_SPLIT.split(part.strip())]
    return [f"{level}: {p}" for p in pieces if p]


def durability_steps(f, n):
    return [{"give": f, "count": 1}, {"hold": f}, {"wait": 5},
            {"ctl": ["select", f], "save": {"name": "max", "path": "held.max_damage"}},
            {"expect_value": "$max == %d" % n}]


def attr_pairs(entry):
    return [(int(raw[1]), raw.split(":", 1)[1].strip()) for raw in entry["attributes"]]


def craft_steps(result, ingredients):
    steps = [{"give": i, "count": n} for i, n in ingredients]
    shown = result[len(NS):] if result.startswith(NS) else result
    return steps + [{"craft": result}, {"ctl": ["inventory"], "expect": re.escape(shown) + "\""}]


def scen(owner, name, level, text, steps):
    return {"name": name, "for": [owner], "level": level, "covers": [text], "steps": steps}


def recipe_index():
    index = {}
    for path in sorted(RECIPES.rglob("*.json")):
        data = json.loads(path.read_text(encoding="utf8"))
        kind = data.get("type", "")
        if kind not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless"):
            continue
        result = data.get("result", {})
        rid = result.get("id", result.get("item")) if isinstance(result, dict) else result
        if not rid or rid in index:
            continue
        counts = collections.Counter()
        if kind.endswith("shapeless"):
            ings = data.get("ingredients", [])
        else:
            keys = data.get("key", {})
            ings = [keys[ch] for row in data.get("pattern", []) for ch in row if ch != " " and ch in keys]
        ok = True
        for ing in ings:
            name = ing.get("item") if isinstance(ing, dict) else ing
            if not isinstance(name, str) or name.startswith("#"):
                ok = False
                break
            counts[full(name) if name.startswith(NS) else name] += 1
        if ok:
            index[full(rid)] = list(counts.items())
    return index


RECIPE = recipe_index()


def model_of(bid):
    for name in (bid, bid + "_core", bid + "_left"):
        path = ASSETS / "models/block" / (name + ".json")
        if path.is_file():
            return json.loads(path.read_text(encoding="utf8"))
    return {}


def texture_path(value):
    if value.startswith("minecraft:"):
        return value
    return value.split(":", 1)[-1] + ".png"


def faces_of(model):
    tex = model.get("textures", {})
    faces = {}
    for key, val in tex.items():
        if key.startswith("#"):
            continue
        ref = texture_path(val)
        if key == "end":
            faces["top"] = faces["bottom"] = ref
        elif key == "side":
            faces.update({d: ref for d in ("front", "back", "left", "right")})
        elif key == "all":
            faces.update({d: ref for d in ("top", "bottom", "front", "back", "left", "right")})
        else:
            faces[key] = ref
    return faces


def shape_of(model):
    parent = model.get("parent", "")
    if any(parent.endswith(p) for p in CROSS_PARENTS):
        return "cross"
    if "cube" in parent:
        return "full"
    return None


def block_scens(bid, entry):
    f = full(bid)
    attrs = entry["attributes"]
    tool = tool_of(attrs)
    out = []
    for raw in attrs:
        level, text = int(raw[1]), raw.split(":", 1)[1].strip()
        low = text.lower()
        if ("placed" in low and ("grass" in low or "dirt" in low or "soil" in low)) or (level == 1 and "sapling" in bid) or "bush" in low:
            floor = [*GROUND]
            if "desert" in low:
                floor = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~2 ~ ~2 minecraft:sand"], "at": [0, 0, 0]},
                         {"tp": [0, 1, -2]}]
            out.append(scen(bid, f"{entry['name']}: placed on its soil", level, text, placed_steps(f, floor)))
        elif low == "drops one shard of each of the six aspects":
            out.append(scen(bid, f"{entry['name']}: drops one shard of each aspect", level, text,
                            six_shard_steps(f, tool_of(attrs))))
        elif low in ("needs a solid block below", "breaks when it is lost"):
            out.append(scen(bid, f"{entry['name']}: {low}", level, text, support_steps(f)))
        elif low == "unbreakable (hardness -1)":
            out.append(scen(bid, f"{entry['name']}: unbreakable", level, text, unbreakable_steps(f)))
        elif (m := re.fullmatch(r"light (\d+)", low)):
            out.append(scen(bid, f"{entry['name']}: light {m.group(1)}", level, text,
                            light_steps(f, int(m.group(1)))))
        elif re.fullmatch(r"(max )?stack \d+", low):
            n = int(re.search(r"\d+", low).group())
            out.append(scen(bid, f"{entry['name']}: stacks to {n}", level, text, stack_steps(f, n)))
        elif re.fullmatch(r"(single|double) slab drops (one|two) slab items?", low):
            typ = "bottom" if low.startswith("single") else "double"
            out.append(scen(bid, f"{entry['name']}: {typ} slab drops {1 if ' one ' in low else 2}", level, text,
                            slab_steps(f, typ, 1 if ' one ' in low else 2, tool)))
        elif "stair shape" in low:
            out.append(scen(bid, f"{entry['name']}: stairs keep the facing", level, text, stair_steps(f)))
        elif "shears" in low:
            out.append(scen(bid, f"{entry['name']}: shears give the block", level, text, shears_steps(f)))
        elif "decays when no log" in low or ("random tick" in low and "decays" in low):
            out.append(scen(bid, f"{entry['name']}: decays when no log is near", level, text, decay_steps(f)))
        elif low.startswith("drops itself") or low == "drops itself, one per block":
            out.append(scen(bid, f"{entry['name']}: drops itself", level, text, break_steps(f, f, tool)))
        elif re.search(r"drops .*(%s) shards?" % "|".join(SHARDS), low):
            shard = re.search(r"(%s) shards?" % "|".join(SHARDS), low).group(1) + "_shard"
            out.append(scen(bid, f"{entry['name']}: drops its shards", level, text, break_steps(f, NS + shard, tool)))
    if bid in RECIPE:
        out.append(scen(bid, f"{entry['name']}: crafted from its recipe", 1, "craft by the recipe",
                        craft_steps(f, RECIPE[bid])))
    return out


def build_block(bid):
    entry = blocks[bid]
    model = model_of(bid)
    shape = shape_of(model)
    d = {"id": bid, "shape": shape or "full", "facing": "horizontal" if bid.endswith("_stairs") else "none",
         "faces": {} if shape == "cross" else faces_of(model), "gui": None, "energy": None}
    wall = ASSETS / "models/block" / (bid + "_wall.json")
    box_model = json.loads(wall.read_text(encoding="utf8")) if wall.is_file() else model
    if shape is None and box_model.get("elements"):
        boxes = [(*el["from"], *el["to"]) for el in box_model["elements"]]
        d["shape"] = [min(b[i] for b in boxes) for i in range(3)] + [max(b[i] for b in boxes) for i in range(3, 6)]
    elif shape is None:
        d.pop("shape")
    d["scenarios"] = block_scens(bid, entry)
    return d


def item_sprite(iid):
    for folder in ("item", "block"):
        if (ASSETS / "textures" / folder / (iid + ".png")).is_file():
            return f"{folder}/{iid}.png"
    return None


def build_item(iid):
    entry = items[iid]
    text = " ".join(entry["attributes"])
    stack = re.search(r"stack (\d+)", text)
    dura = re.search(r"durability (\d+)", text)
    single = re.search(STACK_ONE, iid)
    d = {"id": iid, "sprite": item_sprite(iid), "max_stack": int(stack.group(1)) if stack else (1 if single else 64),
         "durability": int(dura.group(1)) if dura else None, "scenarios": []}
    for level, text in attr_pairs(entry):
        low = text.lower()
        if re.fullmatch(r"(max )?stack \d+", low):
            n = int(re.search(r"\d+", low).group())
            d["scenarios"].append(scen(iid, f"{entry['name']}: stacks to {n}", level, text, stack_steps(full(iid), n)))
        elif re.fullmatch(r"durability \d+", low):
            n = int(re.search(r"\d+", low).group())
            d["scenarios"].append(scen(iid, f"{entry['name']}: durability {n}", level, text, durability_steps(full(iid), n)))
    if iid in RECIPE:
        d["scenarios"].append(scen(iid, f"{entry['name']}: crafted from its recipe", 1, "craft by the recipe",
                                   craft_steps(full(iid), RECIPE[iid])))
    return d


def emit(path_id, d, written):
    if path_id in written:
        old = written[path_id]
        old["scenarios"] += d.get("scenarios", [])
        for k, v in d.items():
            if k != "scenarios" and v is not None:
                old.setdefault(k, v)
        return
    written[path_id] = d


def looks_scen(owner, label, names):
    row = [[x, 1, 0, full(n)] for x, n in enumerate(names)]
    steps = [{"command": "time set day"}, {"command": "weather clear"},
             {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~8 ~ ~2 minecraft:stone"], "at": [0, 0, 0]},
             {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~1 ~-2 ~8 ~6 ~2 minecraft:air"], "at": [0, 0, 0]},
             {"tp": [2, 1, -4]}, *[{"setblock": r} for r in row], {"wait": 10},
             {"photo": label}, {"expect_photo": {"name": label, "no_magenta": True}}]
    return scen(owner, f"looks: {label}", 2, f"looks: {label}", steps)


def main():
    for ent in list(blocks.values()) + list(items.values()):
        ent["attributes"] = [part for raw in ent["attributes"] for part in split_facts(raw)]
    OUTLINE.write_text(json.dumps(outline, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
    OUT.mkdir(parents=True, exist_ok=True)
    written = {}
    for bid in blocks:
        emit(bid, build_block(bid), written)
    for iid in items:
        emit(iid, build_item(iid), written)
    written["crucible"]["scenarios"].append(looks_scen("crucible", "devices",
        ["crucible", "arcane_worktable", "research_table", "aura_node", "air_crystal_cluster"]))
    written["essentia_tube"]["scenarios"].append(looks_scen("essentia_tube", "essentia",
        ["jar_label", "arcane_alembic", "essentia_tube", "essentia_buffer", "essentia_valve"]))
    count = {"files": 0, "scenarios": 0, "no_scenario_rows": 0}
    for pid, d in written.items():
        (OUT / f"{pid}.json").write_text(json.dumps(d, indent=2) + "\n", encoding="utf8")
        count["files"] += 1
        count["scenarios"] += len(d["scenarios"])
    count["no_scenario_rows"] = sum(1 for b in list(blocks.values()) + list(items.values())
                                    if not written[b["id"]]["scenarios"])
    print(json.dumps(count))


if __name__ == "__main__":
    main()
