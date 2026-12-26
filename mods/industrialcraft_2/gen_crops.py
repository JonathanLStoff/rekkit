"""The crop block: one cross model per texture number the crop cards use, chosen by the `sprite`
state (`empty` is the bare stick). Reads the numbers from src/crops/cards.rs. Runs after gen_blocks.py,
which it replaces for `crop`; the crop item is the crop sticks, shown with the empty model."""
import re
from pathlib import Path

from gen_lib import ASSETS, DATA, DISPLAY, MOD, block, blockstate, contract, held, write

CARDS = Path(__file__).resolve().parent / "src" / "crops" / "cards.rs"


def sprite_numbers():
    numbers = set()
    for body in re.findall(r"sprite: &\[([^\]]*)\]", CARDS.read_text(encoding="utf-8")):
        numbers.update(int(n) for n in re.findall(r"\d+", body))
    return sorted(numbers)


def cross(name, texture):
    write(ASSETS / f"models/block/{name}.json", {
        "parent": "minecraft:block/cross", "textures": {"cross": f"{MOD}:block/{texture}"},
        "render_type": "minecraft:cutout", "display": DISPLAY})


SPRITES = ["empty", "doubled"] + [f"crop_{n:03d}" for n in sprite_numbers()]
for name in SPRITES:
    cross(f"crop/{name}", {"empty": "crop_000", "doubled": "crop_001"}.get(name, name))
block("crop", "Crop", 0.8, resistance=0.2, template="minecraft:poppy", sounds="minecraft:grass_block",
      states={"sprite": {"type": "enum", "values": SPRITES}, "lit": {"type": "enum", "values": ["false", "true"]}},
      default={"sprite": "empty", "lit": "false"}, dynamic_light=True)
blockstate("crop", {f"sprite={name},lit={lit}": (f"crop/{name}", {}) for name in SPRITES for lit in ("false", "true")})
write(ASSETS / "models/item/crop.json", {"parent": f"{MOD}:block/crop/empty"})
held("crop", "item/crop")
contract("crop", [], shape="cross", facing="none", faces={}, gui=None)

write(DATA / "horizon/menu/cropnalyzer.json", {"slots": 3})
# The engine passes a screen's buttons only for menus of the mod's own.
for rows in (1, 6):
    write(DATA / f"horizon/menu/generic_9x{rows}.json", {"slots": 9 * rows, "data_slots": 64})
