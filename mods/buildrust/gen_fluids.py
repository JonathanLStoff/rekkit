"""BuildRust's two liquids (BuildRustEnergy): oil, which flows in the world, and fuel, which only tanks and pipes hold.

Their textures aren't in the jar: the original draws them while the game runs (TextureLiquidsFX, TextureOilFlowFX).
The same rules, with fixed random numbers, make the frames here.

Run with `python mods/buildrust/gen_fluids.py`; it writes the same files each time."""
import random

from PIL import Image

from gen_lib import ASSETS, CONTENT, DATA, MOD, contract, held, in_tab, item, named, write

SIZE, FRAMES, WARM_UP = 16, 32, 200


def frames(*, spread, rows, shrink, drop, chance, scroll):
    """Brightness 0 to 1 of each pixel, frame by frame. A pixel takes from the pixels `spread` beside it."""
    rolls = random.Random(1)
    cells = [(x, y) for y in range(SIZE) for x in range(SIZE)]
    light, heat, glow = ({cell: 0.0 for cell in cells} for _ in range(3))
    for tick in range(1, WARM_UP + FRAMES + 1):
        beside = lambda x, y: ((x, (y + d) % SIZE) if rows else ((x + d) % SIZE, y) for d in spread)
        light = {cell: sum(light[near] for near in beside(*cell)) / shrink + heat[cell] * 0.8 for cell in cells}
        for cell in cells:
            heat[cell] = max(0.0, heat[cell] + glow[cell] * 0.05)
            glow[cell] = 0.5 if rolls.random() < chance else glow[cell] - drop
        if tick > WARM_UP:
            down = tick if scroll else 0
            yield {(x, y): min(1.0, light[x, (y - down) % SIZE]) ** 2 for x, y in cells}


def still():
    return frames(spread=(-1, 0, 1), rows=False, shrink=3.3, drop=0.1, chance=0.05, scroll=False)


def flowing():
    return frames(spread=(-2, -1, 0), rows=True, shrink=3.2, drop=0.3, chance=0.2, scroll=True)


def texture(path, pictures, low, high, *, tiles=1):
    """An animated texture between two colours; the flowing one is two tiles wide, as the engine reads it."""
    wide = SIZE * tiles
    strip = Image.new("RGBA", (wide, wide * FRAMES))
    for n, picture in enumerate(pictures):
        for x in range(wide):
            for y in range(wide):
                light = picture[x % SIZE, y % SIZE]
                colour = tuple(int(a + light * (b - a)) for a, b in zip(low, high))
                strip.putpixel((x, y + n * wide), (*colour, 255))
    target = ASSETS / f"textures/{path}.png"
    strip.save(target)
    write(target.with_name(target.name + ".mcmeta"), {"animation": {"frametime": 1}})


def bucket(name, title, sprite):
    write(ASSETS / f"models/item/{name}.json",
          {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{sprite}"}})
    held(name, f"item/{name}")
    named("item", name, title)
    in_tab(name)
    contract(name, [], sprite=f"buildrust/items/items.png#{int(sprite[-3:])}", max_stack=1, durability=None)


def main():
    texture("block/oil_still", still(), (10, 10, 10), (31, 31, 31))
    texture("block/oil_flow", flowing(), (10, 10, 10), (32, 32, 32), tiles=2)
    texture("block/fuel_still", still(), (150, 150, 0), (250, 250, 10))
    texture("item/fuel", still(), (150, 150, 0), (250, 250, 10))

    # BlockOilFlowing is the game's own flowing liquid: water's speed and reach, but no new sources.
    # Fuel is a world fluid too, so a tank can name it; its bucket refuses the world (fluids.rs).
    write(DATA / "horizon/fluid/oil.json", {
        "sprite": f"{MOD}:block/oil_still", "bucket_item": f"{MOD}:bucket_oil", "world": {}})
    write(DATA / "horizon/fluid/fuel.json", {
        "sprite": f"{MOD}:block/fuel_still", "bucket_item": f"{MOD}:bucket_fuel", "world": {}})
    # As water and lava: only through these does a flow look for the nearest way down.
    write(CONTENT / "data/minecraft/tags/block/washed_away_by_fluids.json",
          {"replace": False, "values": [f"{MOD}:oil", f"{MOD}:fuel"]})
    for name in ("oil", "fuel"):
        named("fluid", name, name.capitalize())
        named("fluid_type", name, name.capitalize())
    named("block", "oil", "Oil")

    bucket("bucket_oil", "Oil Bucket", "items_001")
    bucket("bucket_fuel", "Fuel Bucket", "items_003")
    # The engine makes both buckets itself, from the fluids.
    item("fuel", "Fuel", "fuel")
    contract("fuel", [], sprite="drawn by the original's code", max_stack=64, durability=None)
    contract("oil", [], shape="full", facing="none", faces={"all": f"{MOD}:block/oil_still"}, gui=None)

    # OilPopulate and SpringPopulate, once a chunk, after everything else is in it.
    rare = [{"type": "minecraft:rarity_filter", "chance": 40}]
    for name, placement in (("oil", []), ("eternal_spring", rare)):
        write(DATA / f"worldgen/feature/{name}.json", {"type": f"{MOD}:{name}"})
        write(DATA / f"worldgen/placed_feature/{name}.json", {"feature": f"{MOD}:{name}", "placement": placement})
    write(DATA / "neoforge/biome_modifier/ground.json", {
        "type": "neoforge:add_features", "biomes": "#minecraft:is_overworld",
        "features": [f"{MOD}:oil", f"{MOD}:eternal_spring"], "step": "top_layer_modification"})


if __name__ == "__main__":
    main()
