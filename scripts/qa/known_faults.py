#!/usr/bin/env python3
"""known_faults.py: small copies of faults that once got through, and of the same things repaired.

Run by `make check-mods` and after every change to a check. Each fault has to be found and its repaired twin left alone: a
check that misses one is broken, and one that reports the twin costs an agent a needless search. Needs no game and no build.
To add a fault that got through: a line in CASES with the files that had it, and the same files repaired."""
import json
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import crack_checks as cracks  # noqa: E402
import e2e_harness as harness  # noqa: E402
import played  # noqa: E402

DATA, ASSETS, PLAN, CODE = "mods/m/content/data/m", "mods/m/content/assets/m", "planning/mods/m.contract", "mods/m/hooks/src/lib.rs"
BLOCK = {f"{DATA}/horizon/block/b.json": {"template": "minecraft:stone"}}
MENU = 'const MENU: &str = "m:b"; fn open() { Opening { menu: Some(MENU) } }'


def recipe(**more) -> dict:
    return {**BLOCK, f"{DATA}/recipe/b.json": {"type": "minecraft:crafting_shaped", "pattern": ["#"], "result": {"id": "m:b"}, **more}}


def leaves(shade: tuple) -> dict:
    return {**BLOCK, f"{ASSETS}/blockstates/b.json": {"variants": {"": {"model": "m:block/b"}}}, f"{ASSETS}/textures/block/b.png": shade,
            f"{ASSETS}/models/block/b.json": {"textures": {"all": "m:block/b"}, "elements": [{"faces": {"up": {"texture": "#all", "tintindex": 0}}}]}}


def screen(arrow: int) -> dict:
    img = Image.new("RGBA", (256, 256), (198, 198, 198, 255))
    draw = ImageDraw.Draw(img)
    for x in (30, 90):
        draw.rectangle((x - 1, 34, x + 16, 51), fill=(55, 55, 55, 255))
        draw.rectangle((x, 35, x + 15, 50), fill=(139, 139, 139, 255))
    draw.rectangle((arrow, 40, arrow + 16, 45), fill=(80, 80, 80, 255))
    return {**BLOCK, f"{PLAN}/b.json": {"gui": {"slots": [[30, 35], [90, 35]]}}, f"{ASSETS}/textures/gui/b.png": img}


HIDDEN = [{"type": "neoforge:not", "value": {"type": "neoforge:tag_empty", "tag": "c:plates/steel"}}]
SILVER = {"mods/rekkit_materials/content/data/rekkit_materials/horizon/item/silver_ingot.json": {},
          "mods/rekkit_materials/content/data/c/tags/item/ingots/silver.json": {"values": ["rekkit_materials:silver_ingot"]}}
ORE = {**BLOCK, "mods/m/content/data/c/tags/item/ores/b.json": {"values": ["m:b"]}, f"{ASSETS}/textures/block/b.png": (200, 180, 0, 0)}
# what got through, the kind of the finding, the faulty files, the repaired ones
CASES = [
    ("a part no mod gives (RustBM)", "needs another mod", recipe(key={"#": "#c:plates/steel"}), recipe(key={"#": "#c:ingots/iron"})),
    ("the same recipe, hidden while the part is missing", "needs another mod", recipe(key={"#": "#c:plates/steel"}, **{"neoforge:conditions": HIDDEN}),
     recipe(key={"#": ["#c:plates/steel", "minecraft:iron_block"]})),
    ("a mod's own silver ingot", "belongs in the core", {**BLOCK, **SILVER, "mods/m/content/data/c/tags/item/ingots/silver.json": {"values": ["m:b"]}},
     {**BLOCK, **SILVER, "mods/m/content/data/c/tags/item/ingots/odd.json": {"values": ["m:b"]},
      "planning/mods/m.features.json": {"blocks": [{"id": "b"}], "only_here": {"ingots/odd": "nobody else has it"}}}),
    ("an ore vein that names a feature that is not there", "never generates", {**BLOCK, f"{DATA}/worldgen/placed_feature/ore_b.json": {"feature": "m:b_ore"}},
     {**BLOCK, f"{DATA}/worldgen/placed_feature/ore_b.json": {"feature": "m:ore_b"}, f"{DATA}/worldgen/feature/ore_b.json": {}}),
    ("an ore that is only its specks (Rustyrails)", "see-through", {**ORE, f"{ASSETS}/models/block/b.json": {"textures": {"all": "m:block/b"}}},
     {**ORE, f"{ASSETS}/models/block/b.json": {"textures": {"stone": "minecraft:block/stone", "all": "m:block/b"}}}),
    ("a screen no file declares (the uncrafting table)", "never opens", {**BLOCK, CODE: MENU}, {**BLOCK, CODE: MENU, f"{DATA}/horizon/menu/b.json": {"slots": 1}}),
    ("a screen the contract denies", "screen denied", {**BLOCK, f"{PLAN}/b.json": {"gui": None}, f"{DATA}/horizon/menu/b.json": {"slots": 1}},
     {**BLOCK, f"{PLAN}/b.json": {"gui": {"slots": []}}, f"{DATA}/horizon/menu/b.json": {"slots": 1}}),
    ("an arrow over a slot", "art over a slot", screen(80), screen(60)),
    ("leaves nobody colours (darkwood, rubber)", "drawn grey", leaves((150, 150, 150, 255)), leaves((40, 90, 30, 255))),
    ("a fact the writer guessed", "not read", {**BLOCK, f"{PLAN}/b.json": {"unsure": {"faces": "class not read"}}}, {**BLOCK, f"{PLAN}/b.json": {"faces": {}}}),
    ("looks vanilla, and nobody says where from", "no source", {**BLOCK, f"{PLAN}/b.json": {"vanilla_look": "as it is"}},
     {**BLOCK, f"{PLAN}/b.json": {"vanilla_look": "as the original (BlockB.java:12)"}}),
]


def found(files: dict) -> set[str]:
    with tempfile.TemporaryDirectory() as folder:
        for name, what in {"planning/mods/m.features.json": {"blocks": [{"id": "b"}]}, CODE: "", **files}.items():
            path = Path(folder) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            if isinstance(what, tuple):
                what = Image.new("RGBA", (16, 16), what)
            if isinstance(what, Image.Image):
                what.save(path)
            else:
                path.write_text(what if isinstance(what, str) else json.dumps(what), encoding="utf-8")
        home, cracks.ROOT = cracks.ROOT, Path(folder)
        cracks._tags.cache_clear()
        try:
            block = {"id": "b", **cracks._json(Path(folder) / PLAN / "b.json")}
            return {kind for _, kind, _, _ in cracks.problems("m", {"b": block}, {}, [])}
        finally:
            cracks.ROOT = home
            cracks._tags.cache_clear()


def rules() -> list[str]:
    """What the harness makes of a log, and of a scenario it plays again without its key action."""
    wrong = []
    lost = '[10:29:29] [load-items/WARN]: recipes: ingredient has no placement candidates; recipe cannot be placed: "#c:ingots/silver"'
    if harness.log_errors(lost, harness.allowed_warnings()) != [lost]:
        wrong.append("the game's line on a recipe nobody can make is let through")
    click, look = {"interact": [0, 0, 0]}, {"expect_photo": {"name": "open", "diff_from": "shut"}}
    if (left := played.without_action({"name": "opens its screen", "steps": [{"photo": "shut"}, click, {"wait": 5}, look]})) is None or click in left["steps"]:
        wrong.append("a photo test is not played again without its click")
    take, tidy = {"click_slot": 200}, {"click_slot": 8}
    left = played.without_action({"name": "crafts", "steps": [click, {"expect_slot": [200, "x"]}, take, tidy, {"key": "escape"}, look]})
    if not left or take in left["steps"] or click not in left["steps"] or {"key": "escape"} not in left["steps"]:
        wrong.append("a crafting test is not played again without taking the result")
    if played.without_action({"name": "keeps its items", "steps": [click, look]}) is not None:
        wrong.append("a test that nothing changes is played without its action, where it passes rightly")
    return wrong


def main() -> int:
    wrong = [f"MISSED: {name} [{kind}]" for name, kind, bad, _ in CASES if kind not in found(bad)]
    wrong += [f"FALSE ALARM: {name}, repaired [{kind}]" for name, kind, _, good in CASES if kind in found(good)]
    wrong += rules()
    print("\n".join(wrong) or f"known faults: all {len(CASES)} found, their repaired twins left alone")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
