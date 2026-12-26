"""The three engines (BlockEngine, RenderEngine). The mod draws the piston and its chamber moving;
the block model is the base and the trunk, which shows how hot the engine is."""

from gen_lib import (ASSETS, DISPLAY, MOD, STAND, block, blockstate, contract, held, recipe, scenario, unfolded, write)
from gen_steps import check

STAGES = ("blue", "green", "yellow", "red")
POWERED = [{"setblock": [0, 0, 0, "minecraft:redstone_block"]}]
ENERGY = r"energy\W+"


def energy(name, at):
    """The energy the engine at `at` holds, read from its state text, saved as `name`."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": list(at),
            "save": {"name": name, "regex": r"energy\W+(\d+\.?\d*)"}}


def model(name, base, trunk, *more):
    sprite = lambda n: f"{MOD}:block/{n}"
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"base": sprite(base), "trunk": sprite(trunk), "chamber": sprite("chamber"), "particle": sprite(base)},
        "display": DISPLAY,
        "elements": [unfolded((0, 0, 0), (16, 4, 16), (0, 1), "base"),
                     unfolded((4, 4, 4), (8, 12, 8), (1, 1), "trunk"), *more]})


def engine(name, title, base, corner, gear, gui, attributes, scenarios):
    for stage in STAGES:
        model(f"{name}_{stage}", base, f"trunk_{stage}")
    # RenderEngine.inventoryRender: a quarter into its stroke.
    model(f"{name}_item", base, "trunk_blue", unfolded((0, 7.995, 0), (16, 4, 16), (0, 1), "base"),
          *(unfolded((3, 4 + 2 * i, 3), (10, 2, 10), (1, 1), "chamber") for i in range(3)))
    held(name, f"block/{name}_item")
    blockstate(name, {f"facing={side},stage={stage}": (f"{name}_{stage}", turn)
                      for side, turn in STAND.items() for stage in STAGES})
    block(name, title, 0.5, tool="pickaxe", sounds="minecraft:iron_block", template="minecraft:glass",
          states={"facing": {"type": "enum", "values": sorted(STAND)}, "stage": {"type": "enum", "values": list(STAGES)}},
          default={"facing": "up", "stage": "blue"})
    recipe(name, ["www", " g ", "GpG"], {"w": corner, "g": "minecraft:glass", "G": f"{MOD}:{gear}", "p": "minecraft:piston"})
    sheet = f"buildrust/blocks/{base}.png"
    contract(name, [scenario(a.split(": ", 1)[1], int(a[1]), a.split(": ", 1)[1], s) for a, s in zip(attributes, scenarios)],
             shape="full", facing="none", faces={"all": sheet, "up": "buildrust/blocks/trunk_blue.png"},
             gui=gui, energy={"role": "producer"}, attributes=attributes)


def main():
    at = lambda x, y, z, b: {"setblock": [x, y, z, b]}
    data = lambda x, y, z, seen: {"expect_data": [x, y, z, seen]}
    engine("engine_wood", "Redstone Engine", "base_wood", "#minecraft:planks", "wooden_gear", None, [
        "L2: a wrench turns it to the next side with something that takes MJ, and leaves it alone when there is none",
        "L3: gains 1 MJ every 20 ticks while it has a redstone signal, and loses 1 MJ a tick without one",
        "L4: gives a machine in front of it 1 MJ a stroke",
        "L5: keeps its energy when its chunk reloads",
    ], [
        [at(0, 0, 0, f"{MOD}:engine_wood"), at(1, 0, 0, f"{MOD}:engine_stone"),
         {"use": f"{MOD}:wrench", "on": [0, 0, 0]}, {"wait": 5},
         {"expect_block": [0, 0, 0, f"{MOD}:engine_wood.*facing[^a-z]+east"]},
         at(1, 0, 0, "minecraft:air"), {"wait": 5}, {"use": f"{MOD}:wrench", "on": [0, 0, 0]}, {"wait": 5},
         {"expect_block": [0, 0, 0, f"{MOD}:engine_wood.*facing[^a-z]+east"]}],
        [*POWERED, at(0, 1, 0, f"{MOD}:engine_wood"), {"wait": 110}, data(0, 1, 0, ENERGY + r"[4-8]\."),
         at(0, 0, 0, "minecraft:air"), {"wait": 20}, data(0, 1, 0, ENERGY + r"0\.")],
        [*POWERED, at(0, 1, 0, f"{MOD}:engine_wood[facing=up]"), at(0, 2, 0, f"{MOD}:engine_wood[facing=up]"),
         at(1, 2, 0, "minecraft:redstone_block"), {"wait": 400}, data(0, 2, 0, ENERGY + r"(2[1-9]|3\d)\.")],
        [*POWERED, at(0, 1, 0, f"{MOD}:engine_wood"), {"wait": 210}, energy("before", (0, 1, 0)),
         {"reload_chunk": True}, energy("after", (0, 1, 0)), check("$after >= $before"), check("$before > 0")],
    ])
    engine("engine_stone", "Stirling Engine", "base_stone", "minecraft:cobblestone", "stone_gear",
           {"size": [176, 166], "title": "Stirling Engine", "slots": [[80, 41]]}, [
        "L2: right-clicking opens a screen with one fuel slot",
        "L3: burns fuel from its slot while it has a redstone signal and gains 1 MJ a tick",
        "L4: gives a machine in front of it up to 100 MJ a stroke",
        "L5: keeps its fuel and energy when its chunk reloads",
        "L6: takes fuel from a hopper",
    ], [
        [at(0, 0, 0, f"{MOD}:engine_stone"), {"insert": [0, 0, 0, "minecraft:coal", 1]}, {"wait": 5},
         {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_slot": [300, "minecraft:coal", "==1"]}, {"ctl": ["close"]}],
        [at(0, 0, 0, f"{MOD}:engine_stone"), {"insert": [0, 0, 0, "minecraft:coal", 2]}, {"wait": 40},
         {"expect_container": [0, 0, 0, "minecraft:coal", "==2"]}, at(0, 1, 0, "minecraft:redstone_block"), {"wait": 100},
         {"expect_container": [0, 0, 0, "minecraft:coal", "==1"]}, data(0, 0, 0, ENERGY + r"(9\d|1[0-4]\d)\.")],
        [at(0, 0, 0, f"{MOD}:engine_stone[facing=east]"), at(1, 0, 0, f"{MOD}:engine_iron[facing=up]"),
         at(1, 1, 0, "minecraft:redstone_block"),
         {"insert": [0, 0, 0, "minecraft:coal", 1]}, at(0, 1, 0, "minecraft:redstone_block"), {"wait": 200},
         data(1, 0, 0, ENERGY + r"\d\d+\.")],
        [at(0, 0, 0, f"{MOD}:engine_stone"), {"insert": [0, 0, 0, "minecraft:coal", 3]},
         at(0, 1, 0, "minecraft:redstone_block"), {"wait": 60}, {"reload_chunk": True},
         {"expect_container": [0, 0, 0, "minecraft:coal", "==2"]}, data(0, 0, 0, ENERGY + r"\d\d+\.")],
        [at(0, 0, 0, f"{MOD}:engine_stone"), at(0, 1, 0, "minecraft:hopper[facing=down]"),
         {"insert": [0, 1, 0, "minecraft:coal", 1]}, {"wait": 20}, {"expect_container": [0, 0, 0, "minecraft:coal", "==1"]}],
    ])
    fuel = lambda fluid, mb: {"command": f'data merge block ~{{x}} ~{{y}} ~{{z}} {{fluids:[{{Fluid:"{fluid}",Amount:{mb}}}]}}'}
    engine("engine_iron", "Combustion Engine", "base_iron", "minecraft:iron_ingot", "iron_gear",
           {"size": [176, 166], "title": "Combustion Engine", "slots": [[52, 41]]}, [
        "L2: right-clicking opens a screen with one slot and two gauges",
        "L3: empties a bucket of lava from its slot into its fuel tank and leaves the bucket",
        "L4: burns lava at 1 MJ a tick while it has a redstone signal, and gets as much hotter",
        "L5: keeps its fuel, energy and heat when its chunk reloads",
        "L6: takes fuel and coolant from pipes on every side, 10000 mB of each",
    ], [
        [at(0, 0, 0, f"{MOD}:engine_iron"), {"insert": [0, 0, 0, "minecraft:bucket", 1]}, {"wait": 5},
         {"interact": [0, 0, 0]}, {"wait": 5}, {"expect_slot": [300, "minecraft:bucket", "==1"]}, {"ctl": ["close"]}],
        [at(0, 0, 0, f"{MOD}:engine_iron"), {"insert": [0, 0, 0, "minecraft:lava_bucket", 1]}, {"wait": 5},
         {"expect_container": [0, 0, 0, "minecraft:bucket", "==1"]}, data(0, 0, 0, "minecraft:lava"), data(0, 0, 0, "Amount: 1000")],
        [at(0, 0, 0, f"{MOD}:engine_iron"), {"insert": [0, 0, 0, "minecraft:lava_bucket", 1]}, {"wait": 5},
         at(0, 1, 0, "minecraft:redstone_block"), {"wait": 100}, data(0, 0, 0, ENERGY + r"(9\d|1[0-4]\d)\."),
         data(0, 0, 0, r"heat\W+(9\d|1[0-4]\d)\b"), data(0, 0, 0, r"Amount: 99\d")],
        [at(0, 0, 0, f"{MOD}:engine_iron"), {"insert": [0, 0, 0, "minecraft:lava_bucket", 1]},
         at(0, 1, 0, "minecraft:redstone_block"), {"wait": 60}, {"reload_chunk": True},
         data(0, 0, 0, "minecraft:lava"), data(0, 0, 0, ENERGY + r"\d\d+\."), data(0, 0, 0, r"heat\W+\d\d+")],
        [at(0, 0, 0, f"{MOD}:engine_iron"), at(0, 1, 0, "minecraft:hopper[facing=down]"),
         {"insert": [0, 1, 0, "minecraft:water_bucket", 1]}, {"wait": 20}, data(0, 0, 0, "minecraft:water")],
    ])


if __name__ == "__main__":
    main()
