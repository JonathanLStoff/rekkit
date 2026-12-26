"""InrustrialCraft 2's recipes as vanilla recipes (data/inrustrialcraft_2/recipe), the smelting list as
minecraft:smelting, and the machine recipes the Rust reads (src/machine/recipes.json). A recipe the vanilla
format cannot hold in full is written plain and listed in src/crafting_keeps.json with its reason:
"keeps" (a charge goes into the result), "damage" (a damaged ingredient or result that cannot be
expressed). Run from mods/inrustrialcraft_2."""

import json

from gen_lib import DATA, MOD, ROOT, write

PARTS = ROOT / "planning" / "mods" / f"{MOD}.parts"
SRC = ROOT / "mods" / MOD / "src"
# What holds a fluid (the liquid container registry): its bucket or our cell of it.
FLUIDS = {f"fluid:minecraft:{fluid}": [f"minecraft:{fluid}_bucket", f"{MOD}:{fluid}_cell"]
          for fluid in ("water", "lava")}
# Liquids that are no items any more come in a cell.
LIQUIDS = {"minecraft:water": f"{MOD}:water_cell", "minecraft:lava": f"{MOD}:lava_cell"}
# The damage of a coffee is an item of its own here.
COFFEE = {1: f"{MOD}:dark_coffee", 2: f"{MOD}:coffee_with_milk"}


def load(name):
    return json.loads((PARTS / name).read_text(encoding="utf-8"))


def name_for(result, seen):
    """The result's path; _2, _3 ... for further recipes of the same result."""
    base = result.split(":", 1)[1]
    name, n = base, 2
    while name in seen:
        name, n = f"{base}_{n}", n + 1
    seen.add(name)
    return name


def ingredient(value, reasons):
    if isinstance(value, dict):
        if value["id"] == f"{MOD}:coffee":
            return COFFEE[value["damage"]]
        reasons.add("damage")
        value = value["id"]
    if value in FLUIDS:
        value = FLUIDS[value]
    return value


def pattern(rows):
    """Padded to one width, outer empty rows and columns cut; a space is an empty cell."""
    width = max(map(len, rows))
    rows = [row.ljust(width) for row in rows]
    while rows and not rows[0].strip():
        rows.pop(0)
    while rows and not rows[-1].strip():
        rows.pop()
    used = [c for c in range(width) if any(row[c] != " " for row in rows)]
    return [row[used[0]:used[-1] + 1] for row in rows]


def result(entry, durability, reasons):
    out = {"id": LIQUIDS.get(entry["result"], entry["result"]), "count": entry.get("count", 1)}
    if entry.get("damage") is not None:
        if durability.get(entry["result"]) is not None:
            out["components"] = {"minecraft:damage": entry["damage"]}
        else:
            reasons.add("damage")
    return out


def main():
    features = load("map_items.features.json")["items"]
    durability = {f"{MOD}:{i['id']}": i["durability"] for i in features}
    crafting, machine = load("recipes_crafting.json"), load("recipes_machine.json")
    # Nothing makes an industrial diamond, so the port has none; each of its recipes has a twin with a diamond.
    crafting = {k: [e for e in v if "industrial_diamond" not in json.dumps(e)] if isinstance(v, list) else v for k, v in crafting.items()}
    # RedPower has the silver ingot, so it has the recipe too (its smelt_silver_dust).
    machine = {k: [e for e in v if e.get("out") != "#c:ingots/silver"] if isinstance(v, list) else v for k, v in machine.items()}
    seen, keeps = set(), []

    def save(entry, body, reasons):
        if entry.get("keeps"):
            reasons.add("keeps")
        name = name_for(entry["result"], seen)
        write(DATA / "recipe" / f"{name}.json", body)
        keeps.extend({"recipe": f"{MOD}:{name}", "why": why} for why in sorted(reasons))

    for entry in crafting["shaped"]:
        reasons = set()
        rows = pattern(entry["pattern"])
        used = {c for row in rows for c in row} - {" "}
        key = {k: ingredient(v, reasons) for k, v in entry["key"].items() if k in used}
        save(entry, {"type": "minecraft:crafting_shaped", "pattern": rows, "key": key,
                     "result": result(entry, durability, reasons)}, reasons)
    for entry in crafting["shapeless"]:
        if entry["result"] == f"{MOD}:coffee" and entry.get("damage"):
            entry = {**entry, "result": COFFEE[entry["damage"]], "damage": None}
        reasons = set()
        ingredients = [ingredient(v, reasons) for v in entry["ingredients"]]
        save(entry, {"type": "minecraft:crafting_shapeless", "ingredients": ingredients,
                     "result": result(entry, durability, reasons)}, reasons)
    for entry in machine["smelting"]:
        name = name_for(entry["out"], seen)
        write(DATA / "recipe" / f"{name}.json", {
            "type": "minecraft:smelting", "category": "misc", "cookingtime": 200, "experience": entry["xp"],
            "ingredient": ingredient(entry["in"], set()),
            "result": {"id": entry["out"], "count": entry["out_count"]}})
    write(SRC / "crafting_keeps.json", keeps)

    def io(e):
        return {"input": e["in"], "input_count": e["in_count"], "output": e["out"], "output_count": e["out_count"]}

    write(SRC / "machine" / "recipes.json", {
        **{k: [io(e) for e in machine[k]] for k in ("macerator", "extractor", "compressor")},
        "scrapbox": [{"output": e["out"], "count": e["count"], "weight": e["weight"]} for e in machine["scrapbox"]],
        "recycler_blacklist": machine["recycler_blacklist"],
        "canning": [{"input": e["in"], "meta": e["meta"], "value": e["value"]} for e in machine["canning"]],
        "fuels": [{"item": e["item"], "burn_ticks": e["burn_ticks"]} for e in machine["fuels"]
                  if isinstance(e["burn_ticks"], (int, float))]})
    print(f"{len(crafting['shaped']) + len(crafting['shapeless'])} crafting, {len(machine['smelting'])} smelting, "
          f"{len(keeps)} keeps entries")


if __name__ == "__main__":
    main()
