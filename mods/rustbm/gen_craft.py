"""craft(id): a scenario that makes the item from its real recipe in a vanilla crafter. Used by the gen_contracts_*.py."""
import json
from functools import cache
from pathlib import Path

MODS = Path(__file__).resolve().parents[1]
RECIPES = MODS / "rustbm" / "content" / "data" / "rustbm" / "recipe"


@cache
def tag_item(tag):
    """The item to use for a c: tag: ours or the game's when there is one, else another mod's."""
    found = []
    for path in sorted(MODS.glob(f"*/content/data/c/tags/item/{tag.removeprefix('c:')}.json")):
        for value in json.loads(path.read_text(encoding="utf-8"))["values"]:
            value = value["id"] if isinstance(value, dict) else value
            owner, _, name = value.lstrip("#").partition(":")
            if value.startswith("#"):
                found.append(tag_item(value[1:])) if value[1:] != tag else None
            elif owner == "minecraft" or any((MODS / owner / "content" / "assets" / owner / "items").glob(f"{name}.json")):
                found.append(value)
    found = [item for item in found if item]
    return min(found, key=lambda item: (item.split(":")[0] not in ("rustbm", "minecraft"), item), default=None)


def craft(item_id, covers, level=4):
    """The scenario, or None when no crafting recipe can be filled from the mods we have."""
    for path in sorted(RECIPES.glob("*.json")):
        recipe = json.loads(path.read_text(encoding="utf-8"))
        if recipe.get("result", {}).get("id") != f"rustbm:{item_id}" or "crafting" not in recipe["type"]:
            continue
        if "pattern" in recipe:
            cells = {r * 3 + c: recipe["key"][mark] for r, row in enumerate(recipe["pattern"]) for c, mark in enumerate(row) if mark != " "}
        else:
            cells = dict(enumerate(recipe["ingredients"]))
        cells = {slot: value[0] if isinstance(value, list) else value for slot, value in cells.items()}
        cells = {slot: tag_item(value[1:]) if value.startswith("#") else value for slot, value in cells.items()}
        if None in cells.values():
            continue
        steps = [{"setblock": [0, 0, 0, "minecraft:crafter[orientation=up_north]"]}, {"setblock": [0, 1, 0, "minecraft:chest"]}]
        steps += [{"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {item}"], "at": [0, 0, 0]}
                  for slot, item in sorted(cells.items())]
        steps += [{"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"wait": 20},
                  {"expect_container": [0, 1, 0, f"rustbm:{item_id}", f"=={recipe['result'].get('count', 1)}"]}]
        scenario = {"for": [item_id], "name": f"{item_id}: crafted from its recipe", "level": level,
                    "covers": [covers] if isinstance(covers, str) else covers, "steps": steps}
        others = sorted({item.split(":")[0] for item in cells.values()} - {"rustbm", "minecraft"})
        return scenario | ({"with": others} if others else {})
    return None
