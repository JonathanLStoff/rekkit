"""What the machines make of the plain materials: tubes, mouldy wheat, lava and wax."""
import json
from pathlib import Path

from gen_steps import holds, items, put, saved, sees, test, wait, water

F = "forustry:"
OUTLINE = json.loads((Path(__file__).parents[3] / "planning/mods/forustry.features.json").read_text(encoding="utf-8"))
ALL = {e["id"]: e for e in OUTLINE["items"]}
SCENARIOS = {}
METALS = {"copper": "minecraft:copper_ingot", "tin": F + "ingot_tin", "bronze": F + "ingot_bronze", "iron": "minecraft:iron_ingot",
          "gold": "minecraft:gold_ingot", "diamond": "minecraft:diamond", "emerald": "minecraft:emerald", "apatite": F + "apatite",
          "lapis": "minecraft:lapis_lazuli", "obsidian": "minecraft:obsidian", "blaze": "minecraft:blaze_powder",
          "ender": "minecraft:end_stone"}


def add(names, label, level, only, *steps):
    names = [names] if isinstance(names, str) else names
    covers = sorted({a.split(": ", 1)[1] for n in names for a in ALL[n]["attributes"] if a.startswith(f"L{level}: ") and only in a})
    SCENARIOS.setdefault(names[0], []).append({"for": names, **test(label, level, covers, *steps)})


def fabricator(x, metal, dust):
    grid = ["", metal, "", dust, metal, dust, metal, metal, metal]
    return put(x, 0, 0, "fabricator", energy=1500, fluids=water(1000, F + "fluid_glass"), state=saved({"grid": grid, "heat": 4000}),
               Items=f'[{{Slot:12b,id:"{metal}",count:5}},{{Slot:13b,id:"{dust}",count:2}}]')


names = list(METALS)
for at in range(0, len(names), 6):
    some = names[at:at + 6]
    dust = {n: "minecraft:ender_pearl" if n == "ender" else "minecraft:redstone" for n in some}
    add([f"electron_tube_{n}" for n in some], f"the fabricator makes tubes, {at // 6 + 1}", 2, "fabricator",
        [fabricator(2 * x, METALS[n], dust[n]) for x, n in enumerate(some)], wait(60),
        [[holds(2 * x, 0, 0, f"{F}electron_tube_{n}", "==4"), holds(2 * x, 0, 0, METALS[n], "==0")] for x, n in enumerate(some)])

def tank(fluid, mb):
    return rf"(Fluid\W+{fluid}\W+Amount\W+{mb}\b|Amount\W+{mb}\W+Fluid\W+{fluid}\b)"


add("phosphor", "the squeezer melts cobblestone with phosphor", 2, "squeezer",
    put(0, 0, 0, "squeezer", energy=6000, Items=items((F + "phosphor", 2), ("minecraft:cobblestone", 1))), wait(70),
    sees(0, 0, 0, tank("minecraft:lava", 1600)), holds(0, 0, 0, F + "phosphor", "==0"))
add("ice_shard", "the squeezer crushes ice", 2, "squeezer",
    put(0, 0, 0, "squeezer", energy=6000, Items=items(("minecraft:snowball", 1), (F + "ice_shard", 4))), wait(70),
    sees(0, 0, 0, tank(F + "fluid_ice", 4000)), holds(0, 0, 0, F + "ice_shard", "==0"))
add("refractory_wax", "simmering combs give refractory wax", 2, "centrifuge",
    put(0, 0, 0, "centrifuge", energy=6000, Items=items((F + "simmering_comb", 1))), wait(115),
    holds(0, 0, 0, F + "refractory_wax", "==1"))
# In the dark wheat ages four times as fast as its time says, and only while the seeds beside it grow.
for wheat, product, ticks in (("minecraft:wheat", "mouldy_wheat", 110), (F + "mouldy_wheat", "decaying_wheat", 190)):
    add(product, f"the moistener makes {product}", 2, "moistener",
        put(0, 1, 0, "minecraft:stone"),
        put(0, 0, 0, "moistener", fluids=water(10000), Items=f'[{{Slot:0b,id:"{wheat}",count:1}},{{Slot:11b,id:"minecraft:wheat_seeds",count:1}}]'),
        wait(ticks), holds(0, 0, 0, F + product, "==1"), holds(0, 0, 0, wheat, "==0"))
J, C, W, P = F + "royal_jelly", F + "pollen_cluster", F + "beeswax", "minecraft:oak_planks"
panel = [put(0, 0, 0, "carpenter", energy=6000, fluids=water(500, F + "fluid_honey"),
             Items=f'[{{Slot:12b,id:"{P}",count:3}},{{Slot:13b,id:"{J}",count:1}},{{Slot:14b,id:"{C}",count:1}},{{Slot:15b,id:"{W}",count:2}}]',
             state=saved({"grid": ["", J, "", P, P, P, W, C, W]})),
         [[wait(50), {"command": "data merge block {x} {y} {z} {energy:6000}"}] for _ in range(5)], wait(30)]
add("scented_paneling", "the carpenter scents a panel", 2, "carpenter", panel, holds(0, 0, 0, F + "scented_paneling", "==1"))
