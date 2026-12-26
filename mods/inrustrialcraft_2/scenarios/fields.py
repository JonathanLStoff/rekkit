"""Persistence (level 5): a block's items, and fuel where it burns any, are still there after its chunk reloads from disk."""

from gen_steps import check, put, read, sees, test, wait
from gen_steps import items as stacks
from scenario_text import attr
from scenarios.screens import SCREENS

#: Blocks whose contract asks for a level-5 scenario and whose slots hold items.
BLOCKS = ["electrolyzer", "induction_furnace", "mass_fabricator", "crop_matron", "iron_furnace", "miner", "pump", "canning_machine",
          "personal_safe", "geothermal_generator"]


def covers(block):
    """The block's persistence line when the outline has one; the level-5 scenario still runs without it."""
    try:
        return [attr(block, "keeps")]
    except KeyError:
        return []


def kept(block):
    """Holds the items of its slots, reloads the chunk and still finds the first of them where it was."""
    slots = SCREENS[block][2]
    size = SCREENS[block][1]
    first = slots[min(slots)].split(":")[-1]
    seen = [sees(0, 0, 0, first)]
    return test("keeps its items", 5, covers(block),
                put(0, 0, 0, block, Items=stacks(*[(slots[i], 64) if i == min(slots) else slots.get(i) for i in range(size)])),
                wait(5), seen, {"reload_chunk": True}, wait(5), seen)


def kept_energy(block, energy, text=None, item_id=None):
    """Holds `energy` (and an item), reloads the chunk and still finds both where they were."""
    seen = [sees(0, 0, 0, rf"energy[^0-9]+{energy}")] + ([sees(0, 0, 0, item_id.split(":")[-1])] if item_id else [])
    nbt = {"energy": energy, **({"Items": stacks(item_id)} if item_id else {})}
    return test("keeps its energy", 5, [attr(block, text)] if text else [], put(0, 0, 0, block, **nbt),
                wait(5), seen, {"reload_chunk": True}, wait(5), seen)


def buffer(block, size):
    """Its EU buffer is `size`, as the outline's `buffer N` line says."""
    return test(f"{block} buffer is {size} EU", 3, attr(block, f"buffer {size}"), put(0, 0, 0, block),
                read(0, 0, 0, "eu_capacity", "cap"), check(f"$cap == {size}"))


SCENARIOS = {block: [kept(block)] for block in BLOCKS}
SCENARIOS.setdefault("generator", []).append(kept_energy("generator", 4000, "fuel and storage", "minecraft:coal"))
for block in ("water_mill", "wind_mill", "solar_panel"):
    SCENARIOS.setdefault(block, []).append(kept_energy(block, 1000))
SCENARIOS.setdefault("canning_machine", []).append(buffer("canning_machine", 631))
SCENARIOS.setdefault("mass_fabricator", []).append(buffer("mass_fabricator", 1100000))
