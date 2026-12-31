import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent / "content"
NS = "mystcraft"

RECIPES = {
    "ink_vial": {"type": "minecraft:crafting_shapeless", "ingredients": ["#c:dyes/black", "#c:dyes/black", "minecraft:potion"], "result": {"id": f"{NS}:vial", "count": 1}},
    "linkbook": {"type": "minecraft:crafting_shapeless", "ingredients": ["minecraft:book"], "result": {"id": f"{NS}:linkbook", "count": 1}},
    "notebook": {"type": "minecraft:crafting_shaped", "pattern": ["# #", " # "], "key": {"#": "minecraft:leather"}, "result": {"id": f"{NS}:notebook", "count": 1}},
    "receptacle": {"type": "minecraft:crafting_shaped", "pattern": ["###", "# #", "###"], "key": {"#": f"{NS}:crystal"}, "result": {"id": f"{NS}:receptacle", "count": 1}},
    "lectern": {"type": "minecraft:crafting_shaped", "pattern": ["#  ", "##S", "###"], "key": {"#": "#minecraft:planks", "S": "minecraft:stick"}, "result": {"id": f"{NS}:lectern", "count": 2}},
    "bookstand": {"type": "minecraft:crafting_shaped", "pattern": ["S S", " # "], "key": {"S": "minecraft:stick", "#": "#minecraft:planks"}, "result": {"id": f"{NS}:bookstand", "count": 1}},
    "writing_desk_item": {"type": "minecraft:crafting_shaped", "pattern": ["I F", "###", "# #"], "key": {"I": "minecraft:glass_bottle", "F": "minecraft:feather", "#": "#minecraft:planks"}, "result": {"id": f"{NS}:writing_desk_item", "count": 1}},
    "bookbinder": {"type": "minecraft:crafting_shaped", "pattern": ["III", "###", "# #"], "key": {"I": "#c:ingots/iron", "#": "#minecraft:planks"}, "result": {"id": f"{NS}:bookbinder", "count": 1}},
}


TAGS = {"dyes/black": "minecraft:black_dye", "ingots/iron": "minecraft:iron_ingot"}


def main():
    out = ROOT / "data" / NS / "recipe"
    out.mkdir(parents=True, exist_ok=True)
    for name, recipe in RECIPES.items():
        (out / f"{name}.json").write_text(json.dumps(recipe, indent=2) + "\n", encoding="utf-8")
    for tag, item in TAGS.items():
        path = ROOT / "data" / "c" / "tags" / "item" / f"{tag}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"values": [item]}, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
