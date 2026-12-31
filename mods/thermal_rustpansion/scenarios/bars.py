"""The charge bar of the capacitors and of the cells' items, read from the picture of the hotbar: the same item lies in the
middle slot with no charge, half and full, and nothing else in that slot can differ between two of the pictures."""

import json

from gen_steps import test, wait
from scenarios.crafting import FEATURE_ENTRIES

MOD = "thermal_rustpansion"
# Only the bar under the item in the middle hotbar slot (a stone is held in the first one): the world shows through the
# rest of the slot, and the creative capacitor's own art is purple, which reads as a missing texture.
SLOT = [0.48, 0.974, 0.52, 0.986]
SCENARIOS = {}


def attr(item, text):
    return next(t for t in (e.split(": ", 1)[1] for e in FEATURE_ENTRIES[item]) if text in t)


def lay(item, data):
    return [{"command": f"item replace entity @s hotbar.4 with {MOD}:{item}[custom_data={data}]"}, wait(10)]


def bar(item, text, capacity, data, *more):
    """`data(energy)` is the custom data of the item with that charge."""
    name = item.replace("_", "")
    SCENARIOS[item] = [test(
        f"{item} draws its charge as a bar", 2, attr(item, text), {"command": "clear @s"}, {"give": "minecraft:stone", "count": 1}, {"hold": "minecraft:stone"}, wait(60),
        lay(item, data(0)), {"photo": f"{name}_none"}, *more,
        lay(item, data(capacity // 2)), {"expect_photo": {"name": f"{name}_half", "diff_from": f"{name}_none", "region": SLOT, "min_changed": 10}},
        lay(item, data(capacity)), {"expect_photo": {"name": f"{name}_full", "diff_from": f"{name}_half", "region": SLOT, "min_changed": 10}},
        lay(item, data(capacity)), {"expect_photo": {"name": f"{name}_same", "diff_from": f"{name}_full", "region": SLOT, "max_changed": 5}})]


for tier, capacity in {"creative": 100_000, "potato": 32_000, "basic": 80_000, "hardened": 400_000, "reinforced": 4_000_000,
                       "resonant": 20_000_000}.items():
    one = {"ctl": ["command", f"execute if items entity @s hotbar.4 {MOD}:capacitor_{tier}[minecraft:max_stack_size=1]"],
           "at": [0, 0, 0], "expect": "Test passed"}
    bar(f"capacitor_{tier}", "durability bar", capacity, lambda rf: f"{{energy:{rf},active:0}}", one)


def cell(tier, rate):
    """The custom data a broken cell keeps (`CellItem`), with this charge."""
    def data(rf):
        kept = {"energy": rf, "send": rate, "receive": rate, "sides": ["Output", *["Input"] * 5], "redstone": "Low"}
        return "{cell:'" + json.dumps(kept, separators=(",", ":")) + "'}"
    return data


for tier, capacity, rate in [("basic", 400_000, 200), ("hardened", 2_000_000, 800), ("reinforced", 20_000_000, 8_000),
                             ("resonant", 80_000_000, 32_000)]:
    bar(f"cell_{tier}", "durability bar", capacity, cell(tier, rate))
