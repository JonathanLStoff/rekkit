"""BuildRust's plain items: the wrench, gears, templates, chipsets, pipe parts and gates. Their sprites
are the Java's setIconIndex (or the meta's icon) on items.png. Chipsets, wires and gates are made on
the assembly table, so they have no recipe here (src/silicon/recipes.rs)."""

from gen_lib import ASSETS, DISPLAY, MOD, SIDES, contract, item, recipe, scenario, shapeless, write

SHEET = "buildrust/items/items.png"
# name: (English name, sprite index, max stack). Stacks are the Java's: ItemBptBase sets 1, the rest 64.
ITEMS = {
    "wrench": ("Wrench", 2, 64),
    "wooden_gear": ("Wooden Gear", 16, 64),
    "stone_gear": ("Stone Gear", 17, 64),
    "iron_gear": ("Iron Gear", 18, 64),
    "gold_gear": ("Gold Gear", 19, 64),
    "diamond_gear": ("Diamond Gear", 20, 64),
    "template": ("Template", 80, 1),
    "blueprint": ("Blueprint", 82, 1),
    "redstone_chipset": ("Redstone Chipset", 96, 64),
    "iron_chipset": ("Redstone Iron Chipset", 97, 64),
    "golden_chipset": ("Redstone Golden Chipset", 98, 64),
    "diamond_chipset": ("Redstone Diamond Chipset", 99, 64),
    "pulsating_chipset": ("Pulsating Chipset", 100, 64),
    "pipe_waterproof": ("Pipe Waterproof", 33, 64),
    "pipe_wire_red": ("Red Pipe Wire", 64, 64),
    "pipe_wire_blue": ("Blue Pipe Wire", 65, 64),
    "pipe_wire_green": ("Green Pipe Wire", 66, 64),
    "pipe_wire_yellow": ("Yellow Pipe Wire", 67, 64),
    # Gate meta 0 to 6 of ItemGate (series 0 uses icons 38 to 44, series 1 uses 54 to 60).
    "pipe_gate": ("Gate", 38, 64),
    "pipe_gate_iron_and": ("Iron AND Gate", 39, 64),
    "pipe_gate_iron_or": ("Iron OR Gate", 40, 64),
    "pipe_gate_gold_and": ("Gold AND Gate", 41, 64),
    "pipe_gate_gold_or": ("Gold OR Gate", 42, 64),
    "pipe_gate_diamond_and": ("Diamond AND Gate", 43, 64),
    "pipe_gate_diamond_or": ("Diamond OR Gate", 44, 64),
    "pipe_gate_autarchic": ("Autarchic Gate", 54, 64),
    "pipe_gate_autarchic_iron_and": ("Autarchic Iron AND Gate", 55, 64),
    "pipe_gate_autarchic_iron_or": ("Autarchic Iron OR Gate", 56, 64),
    "pipe_gate_autarchic_gold_and": ("Autarchic Gold AND Gate", 57, 64),
    "pipe_gate_autarchic_gold_or": ("Autarchic Gold OR Gate", 58, 64),
    "pipe_gate_autarchic_diamond_and": ("Autarchic Diamond AND Gate", 59, 64),
    "pipe_gate_autarchic_diamond_or": ("Autarchic Diamond OR Gate", 60, 64),
}

# Only the wrench does something alone. Its scenario is BlockEngine's wrench check on an engine.
WRENCH = "L2: a wrench in the hand rotates machines (canWrench)"
WRENCH_TEXT = WRENCH.split(": ", 1)[1]
WRENCH_STEPS = [{"setblock": [0, 0, 0, f"{MOD}:engine_wood"]}, {"setblock": [1, 0, 0, f"{MOD}:engine_stone"]},
                {"use": f"{MOD}:wrench", "on": [0, 0, 0]}, {"wait": 5},
                {"expect_block": [0, 0, 0, f"{MOD}:engine_wood.*facing[^a-z]+east"]}]

# Shaped recipes: name, pattern, key. Gears chain up: wooden -> stone -> iron -> gold -> diamond.
RECIPES = {
    "wrench": (["I I", " G ", " I "], {"I": "minecraft:iron_ingot", "G": f"{MOD}:stone_gear"}),
    "wooden_gear": ([" S ", "S S", " S "], {"S": "minecraft:stick"}),
    "stone_gear": ([" I ", "IGI", " I "], {"I": "minecraft:cobblestone", "G": f"{MOD}:wooden_gear"}),
    "iron_gear": ([" I ", "IGI", " I "], {"I": "minecraft:iron_ingot", "G": f"{MOD}:stone_gear"}),
    "gold_gear": ([" I ", "IGI", " I "], {"I": "minecraft:gold_ingot", "G": f"{MOD}:iron_gear"}),
    "diamond_gear": ([" I ", "IGI", " I "], {"I": "minecraft:diamond", "G": f"{MOD}:gold_gear"}),
    "template": (["ppp", "pip", "ppp"], {"p": "minecraft:paper", "i": "minecraft:ink_sac"}),
    "blueprint": (["ppp", "pip", "ppp"], {"p": "minecraft:paper", "i": "minecraft:lapis_lazuli"}),
}


def facade():
    """FacadeItemRenderer: a plate of the block it covers with, and a stub of structure pipe behind it.
    The mod swaps the plate's texture for the block's; stone is what an unset one shows."""
    item("pipe_facade", "Facade", "items_038")
    every = lambda texture, uv=None: {s: {"texture": texture, **({"uv": uv} if uv else {})} for s in SIDES}
    write(ASSETS / "models/item/pipe_facade.json", {
        "textures": {"plate": "minecraft:block/stone", "layer0": f"{MOD}:block/blocks_125", "particle": "#plate"},
        "display": DISPLAY,
        "elements": [{"from": [0, 0, 15], "to": [16, 16, 16], "faces": every("#plate")},
                     {"from": [4, 4, 8], "to": [12, 12, 15], "faces": every("#layer0", [4, 4, 12, 12])}]})
    contract("pipe_facade", [], type="item", sprite="buildrust/blocks/blocks.png#125", max_stack=64)


def main():
    for name, (title, index, stack) in ITEMS.items():
        item(name, title, f"items_{index:03d}", max_stack=stack)
        scenarios = [scenario(WRENCH_TEXT, 2, WRENCH_TEXT, WRENCH_STEPS)] if name == "wrench" else []
        # No `attributes` here: the outline's stay in force, so the check lists what has no scenario yet.
        contract(name, scenarios, type="item", sprite=f"{SHEET}#{index}", max_stack=stack)
    for name, (pattern, key) in RECIPES.items():
        recipe(name, pattern, key)
    shapeless("pipe_waterproof", ["minecraft:green_dye"])
    # BuildRustSilicon.loadRecipes: a redstone chipset turns an AND gate into an OR gate and back.
    for series in ("pipe_gate", "pipe_gate_autarchic"):
        for metal in ("iron", "gold", "diamond"):
            for made, used in (("and", "or"), ("or", "and")):
                shapeless(f"{series}_{metal}_{made}", [f"{MOD}:redstone_chipset", f"{MOD}:{series}_{metal}_{used}"])
    facade()
    # The gate's screen; a menu needs a slot, and the mod keeps this one shut.
    write(ASSETS.parents[1] / f"data/{MOD}/horizon/menu/gate.json", {"slots": 1})
    # The engine passes a screen's buttons only for menus of the mod's own.
    for rows in (1, 2, 3, 4):
        write(ASSETS.parents[1] / f"data/{MOD}/horizon/menu/generic_9x{rows}.json", {"slots": 9 * rows, "data_slots": 64})


if __name__ == "__main__":
    main()
