"""Equivalent Rust 2's recipes, from planning/mods/equivalent_rust_2.parts/recipes.json, and the 16 alchemy
bags made from wool or dyed from any bag (the tag alchemical_bags lists them). A recipe that keeps an ingredient
(the philosopher's stone stays in the grid, a tool keeps its damage) is written plain and listed in
src/crafting_keeps.json with its reason, as IC2 does. Run from mods/equivalent_rust_2: `python gen_recipes.py`."""

import json

from gen_items import COLOURS
from gen_lib import DATA, MOD, ROOT, recipe, shapeless, write

RECIPES = ROOT / "planning" / "mods" / f"{MOD}.parts" / "recipes.json"
SRC = ROOT / "mods" / MOD / "src"
STONE = f"{MOD}:philosophers_stone"
BAGS = [f"{MOD}:{colour}_alchemical_bag" for colour in COLOURS]


def pattern(rows):
    """Padded to one width, outer empty rows and columns cut; a space is an empty cell."""
    width = max(map(len, rows))
    rows = [row.ljust(width) for row in rows]
    while not rows[0].strip():
        rows.pop(0)
    while not rows[-1].strip():
        rows.pop()
    used = [c for c in range(width) if any(row[c] != " " for row in rows)]
    return [row[used[0]:used[-1] + 1] for row in rows]


def keeps(entry):
    """Why a recipe keeps an ingredient: the philosopher's stone stays in the grid, a tool keeps its damage."""
    used = entry.get("ingredients") or list(entry.get("key", {}).values())
    why = ["keeps: philosophers_stone stays in the grid"] if STONE in used else []
    why += [f"damage: {tool.split(':')[1]} keeps its damage in the result" for tool in entry.get("keeps_damage_of", [])]
    return why


def name_for(result, seen):
    """The result's path; _2, _3 ... for further recipes of the same result."""
    base = result.split(":", 1)[1]
    name, n = base, 2
    while name in seen:
        name, n = f"{base}_{n}", n + 1
    seen.add(name)
    return name


def shaped(name, result, count, rows, key):
    if result.startswith(f"{MOD}:"):
        recipe(name, rows, key, count=count, result=result.split(":", 1)[1])
    else:
        write(DATA / "recipe" / f"{name}.json", {"type": "minecraft:crafting_shaped", "pattern": rows,
                                                 "key": key, "result": {"id": result, "count": count}})


def shapeless_of(name, result, count, ingredients):
    if result.startswith(f"{MOD}:"):
        shapeless(name, ingredients, count=count, result=result.split(":", 1)[1])
    else:
        write(DATA / "recipe" / f"{name}.json", {"type": "minecraft:crafting_shapeless",
                                                 "ingredients": ingredients, "result": {"id": result, "count": count}})


def main():
    recipes = json.loads(RECIPES.read_text(encoding="utf-8"))
    seen, kept, done = set(), [], set()
    for entry in recipes["shaped"]:
        name = name_for(entry["result"], seen)
        rows = pattern(entry["pattern"])
        used = {c for row in rows for c in row} - {" "}
        shaped(name, entry["result"], entry["count"], rows, {c: v for c, v in entry["key"].items() if c in used})
        kept += [{"recipe": f"{MOD}:{name}", "why": why} for why in keeps(entry)]
    for entry in recipes["shapeless"]:
        # The Java adds the void ring twice: one recipe, the second (same ingredients) is dropped.
        same = json.dumps({k: v for k, v in entry.items() if k != "note"}, sort_keys=True)
        if same in done:
            continue
        done.add(same)
        name = name_for(entry["result"], seen)
        shapeless_of(name, entry["result"], entry["count"], entry["ingredients"])
        kept += [{"recipe": f"{MOD}:{name}", "why": why} for why in keeps(entry)]
    # The bag is made from wool with high covalence dust and the chest, or dyed from any bag.
    for colour in COLOURS:
        bag = f"{colour}_alchemical_bag"
        recipe(f"{bag}_wool", ["HHH", "WCW", "WWW"],
               {"H": f"{MOD}:high_covalence_dust", "W": f"minecraft:{colour}_wool", "C": f"{MOD}:alchemical_chest"},
               result=bag)
        shapeless(f"{bag}_dye", [f"#{MOD}:alchemical_bags", f"minecraft:{colour}_dye"], result=bag)
    write(DATA / "tags" / "item" / "alchemical_bags.json", {"values": BAGS})
    write(SRC / "crafting_keeps.json", kept)
    print(f"{len(recipes['shaped'])} shaped, {len(recipes['shapeless'])} shapeless, {len(kept)} keeps entries, "
          f"{2 * len(COLOURS)} bag recipes")


if __name__ == "__main__":
    main()
