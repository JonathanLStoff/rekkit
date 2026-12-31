import json
import shutil
from pathlib import Path

from gen_lib import CONTENT, DATA, MOD, ROOT, write
from gen_recipes_arcane import problems

RECIPE = DATA / "recipe"
SMELT_DIR = RECIPE / "smelting"
BONUS = DATA / "thaumcraft" / "smelting_bonus"
PENDING = CONTENT.parent / "pending_recipes"
MISSING = ROOT / "tmp" / "qa" / "tc4-recipes-missing.txt"
VANILLA_MISSING = {"minecraft:iron_nugget", "minecraft:copper_nugget"}
WOOLS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
         "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]


def f(v):
    return v if (":" in v or v.startswith("#")) else f"{MOD}:{v}"


def sh(res, n, pat, key):
    return {"type": "minecraft:crafting_shaped", "pattern": pat,
            "key": {k: f(v) for k, v in key.items()}, "result": {"id": f(res), "count": n}}


def sl(res, n, ing):
    return {"type": "minecraft:crafting_shapeless", "ingredients": [f(x) for x in ing],
            "result": {"id": f(res), "count": n}}


def smelt(src, res, n, xp):
    return {"type": "minecraft:smelting", "ingredient": f(src), "result": {"id": f(res), "count": n},
            "experience": xp, "cookingtime": 200}


NORMAL = [
    sh("minecraft:iron_nugget", 9, ["#"], {"#": "minecraft:iron_ingot"}),
    sh("thaumium_nugget", 9, ["#"], {"#": "thaumium_ingot"}),
    sh("void_metal_nugget", 9, ["#"], {"#": "void_metal_ingot"}),
    sh("minecraft:iron_ingot", 1, ["###"] * 3, {"#": "#c:nuggets/iron"}),
    sh("thaumium_ingot", 1, ["###"] * 3, {"#": "thaumium_nugget"}),
    sh("void_metal_ingot", 1, ["###"] * 3, {"#": "void_metal_nugget"}),
    sh("quicksilver_drop", 9, ["#"], {"#": "quicksilver"}),
    sh("wand", 1, ["  I", " S ", "I  "], {"I": "iron_wand_cap", "S": "minecraft:stick"}),
    sh("iron_wand_cap", 1, ["NNN", "N N"], {"N": "#c:nuggets/iron"}),
    sh("research_notes", 1, ["KKK"] * 3, {"K": "knowledge_fragment"}),
    sh("thaumometer", 1, [" S ", "IGI", " S "], {"S": "#thaumrust_4:shards", "I": "minecraft:iron_ingot", "G": "minecraft:glass_pane"}),
    sh("glass_phial", 8, [" C ", "G G", " G "], {"C": "minecraft:clay_ball", "G": "minecraft:glass_pane"}),
    sh("greatwood_planks", 4, ["W"], {"W": "greatwood_log"}),
    sh("silverwood_planks", 4, ["W"], {"W": "silverwood_log"}),
    sh("greatwood_stairs", 4, ["K  ", "KK ", "KKK"], {"K": "greatwood_planks"}),
    sh("silverwood_stairs", 4, ["K  ", "KK ", "KKK"], {"K": "silverwood_planks"}),
    sh("greatwood_slab", 6, ["KKK"], {"K": "greatwood_planks"}),
    sh("silverwood_slab", 6, ["KKK"], {"K": "silverwood_planks"}),
    sh("block_of_flesh", 1, ["RRR"] * 3, {"R": "minecraft:rotten_flesh"}),
    sh("thaumium_block", 1, ["III"] * 3, {"I": "thaumium_ingot"}),
    sh("thaumium_ingot", 9, ["K"], {"K": "thaumium_block"}),
    sh("tallow_block", 1, ["TTT"] * 3, {"T": "magic_tallow"}),
    sh("magic_tallow", 9, ["K"], {"K": "tallow_block"}),
    sh("amber_block", 1, ["##", "##"], {"#": "amber"}),
    sh("amber_bricks", 4, ["##", "##"], {"#": "amber_block"}),
    sh("amber", 4, ["#"], {"#": "amber_block"}),
    sh("amber", 4, ["#"], {"#": "amber_bricks"}),
    sh("table", 1, ["SSS", "W W"], {"S": "#minecraft:wooden_slabs", "W": "#minecraft:planks"}),
    sh("white_tallow_candle", 3, [" S ", " T ", " T "], {"S": "minecraft:string", "T": "magic_tallow"}),
    sh("mundane_amulet", 1, [" S ", "S S", " I "], {"S": "minecraft:string", "I": "#c:ingots/iron"}),
    sh("mundane_ring", 1, [" N ", "N N", " N "], {"N": "#c:nuggets/gold"}),
    sh("mundane_belt", 1, [" L ", "L L", " I "], {"L": "minecraft:leather", "I": "#c:ingots/iron"}),
]
for c in WOOLS[1:]:
    NORMAL.append(sl(f"{c}_tallow_candle", 1, ["white_tallow_candle", f"minecraft:{c}_dye"]))
for c, n in zip(["air", "fire", "water", "earth", "order", "entropy"], range(6)):
    NORMAL.append(sl(f"{c}_crystal_cluster", 1, [f"{c}_shard"] * 6))
NORMAL.append(sl("mixed_crystal_cluster", 1, ["air_shard", "fire_shard", "water_shard", "earth_shard",
                                             "order_shard", "entropy_shard"]))
GEAR = {
    "helmet": (["III", "I I"], None), "chestplate": (["I I", "III", "III"], None),
    "leggings": (["III", "I I", "I I"], None), "boots": (["I I", "I I"], None),
    "shovel": (["I", "S", "S"], None), "pickaxe": (["III", " S ", " S "], None),
    "axe": (["II", "SI", "S "], None), "hoe": (["II", "S ", "S "], None),
    "sword": (["I", "I", "S"], None),
}
for metal, ingot in (("thaumium", "thaumium_ingot"), ("void_metal", "void_metal_ingot")):
    for part, (pat, _) in GEAR.items():
        keys = {"I": ingot, "S": "minecraft:stick"}
        NORMAL.append(sh(f"{metal}_{part}", 1, pat, {k: v for k, v in keys.items() if any(k in r for r in pat)}))

SMELTING = [
    smelt("cinnabar_ore", "quicksilver", 1, 1.0),
    smelt("amber_bearing_stone", "amber", 1, 1.0),
    smelt("greatwood_log", "minecraft:charcoal", 1, 0.5),
    smelt("native_iron_cluster", "minecraft:iron_ingot", 2, 1.0),
    smelt("native_cinnabar_cluster", "quicksilver", 2, 1.0),
    smelt("native_gold_cluster", "minecraft:gold_ingot", 2, 1.0),
    smelt("balanced_shard", "salis_mundus", 1, 1.0),
    smelt("gold_coin", "minecraft:gold_nugget", 1, 0.0),
]

BONUSES = [
    ("gold_ore", "#c:ores/gold", "minecraft:gold_nugget"),
    ("iron_ore", "#c:ores/iron", "minecraft:iron_nugget"),
    ("cinnabar_ore", "#c:ores/cinnabar", "quicksilver_drop"),
    ("copper_ore", "#c:ores/copper", "minecraft:copper_nugget"),
    ("tin_ore", "#c:ores/tin", "tin_nugget"),
    ("silver_ore", "#c:ores/silver", "silver_nugget"),
    ("lead_ore", "#c:ores/lead", "lead_nugget"),
    ("native_gold_cluster", "native_gold_cluster", "minecraft:gold_nugget"),
    ("native_iron_cluster", "native_iron_cluster", "minecraft:iron_nugget"),
    ("native_copper_cluster", "native_copper_cluster", "minecraft:copper_nugget"),
    ("native_tin_cluster", "native_tin_cluster", "tin_nugget"),
    ("native_silver_cluster", "native_silver_cluster", "silver_nugget"),
    ("native_lead_cluster", "native_lead_cluster", "lead_nugget"),
    ("native_cinnabar_cluster", "native_cinnabar_cluster", "quicksilver_drop"),
    ("raw_chicken", "minecraft:chicken", "chicken_nugget"),
    ("raw_beef", "minecraft:beef", "beef_nugget"),
    ("raw_porkchop", "minecraft:porkchop", "pork_nugget"),
    ("raw_fish", ["minecraft:cod", "minecraft:salmon", "minecraft:tropical_fish", "minecraft:pufferfish"],
     "fish_nugget"),
]


def refs(obj):
    if isinstance(obj, dict):
        for k, v in obj.items():
            if k != "type":
                yield from refs(v)
    elif isinstance(obj, list):
        for v in obj:
            yield from refs(v)
    elif isinstance(obj, str):
        yield obj


def known_ids():
    base = CONTENT / "data" / MOD / "horizon"
    return {f"{MOD}:{p.stem}" for kind in ("item", "block") for p in (base / kind).glob("*.json")}


def missing_of(data, known):
    return sorted({r for r in refs(data) if r.startswith(f"{MOD}:") and r not in known}
                  | {r for r in refs(data) if r in VANILLA_MISSING})


def clear(*paths):
    for p in paths:
        if p.is_dir():
            shutil.rmtree(p)
        elif p.exists():
            p.unlink()


def place(folder, name, data, known, lines, tag):
    missing = missing_of(data, known)
    target = (PENDING if missing else DATA) / folder
    if missing:
        lines.append(f"normal: {tag} {folder}/{name}: {', '.join(missing)}")
    write(target / f"{name}.json", data)


def main():
    clear(*RECIPE.glob("*.json"), SMELT_DIR, BONUS, PENDING / "recipe" / "smelting", PENDING / "thaumcraft",
          *(PENDING / "recipe").glob("*.json"))
    known = known_ids()
    lines = []
    used = {}
    for data in NORMAL:
        base = data["result"]["id"].split(":", 1)[1]
        n = used.get(base, 0)
        used[base] = n + 1
        name = base if n == 0 else f"{base}_{n + 1}"
        place("recipe", name, data, known, lines, "crafting")
    for data in SMELTING:
        src = data["ingredient"].split(":", 1)[1]
        place("recipe/smelting", src, data, known, lines, "smelting")
    for name, src, out in BONUSES:
        data = {"input": f(src) if isinstance(src, str) else [f(x) for x in src],
                "output": {"id": f(out), "count": 1}}
        place("thaumcraft/smelting_bonus", name, data, known, lines, "bonus")
    old = MISSING.read_text(encoding="utf-8").splitlines() if MISSING.exists() else []
    MISSING.parent.mkdir(parents=True, exist_ok=True)
    kept = [x for x in old if not x.startswith("normal:")]
    MISSING.write_text("\n".join(kept + lines) + "\n", encoding="utf-8")
    bad = problems(NORMAL)
    print("pattern problems:", len(bad))
    for line in bad:
        print(line)
    print("normal crafting written:", len(NORMAL), "smelting:", len(SMELTING), "bonuses:", len(BONUSES))
    print("missing:", len(lines))
    for line in lines:
        print(line)


if __name__ == "__main__":
    main()
