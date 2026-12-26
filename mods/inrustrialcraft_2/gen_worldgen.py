"""InrustrialCraft 2's ore veins (IC2#generate, world.md "World generation"): tin and uranium, in stone and
deepslate alike, with 1.4.7's counts, vein sizes and heights at sea level 63. Copper is vanilla's, so it is not
here; rubber trees and resin holes are done in Rust. Run: cd mods/inrustrialcraft_2 && python gen_worldgen.py"""

from gen_lib import DATA, MOD, write

# name: (veins per chunk, vein size, highest y; the lowest is 0). The original's count is round(gaussian * sqrt(K)
# + K), mean K and deviation sqrt(K); a uniform spread with that deviation has width sqrt(12K), so it is K +- w/2.
ORES = {"tin": (25, 6, 39), "uranium": (20, 3, 63)}
REPLACEABLE = ("minecraft:stone_ore_replaceables", "minecraft:deepslate_ore_replaceables")

TREES = {
    "taiga": ["taiga", "snowy_taiga", "old_growth_pine_taiga", "old_growth_spruce_taiga"],
    "forest": ["forest", "flower_forest", "birch_forest", "old_growth_birch_forest", "dark_forest",
               "windswept_forest", "jungle", "sparse_jungle", "bamboo_jungle"],
    "swamp": ["swamp", "mangrove_swamp"],
}


def main():
    for name, (count, size, top) in ORES.items():
        feature = f"ore_{name}"
        half = (12 * count) ** 0.5 / 2
        write(DATA / f"worldgen/feature/{feature}.json", {
            "type": "minecraft:ore", "size": size, "discard_chance_on_air_exposure": 0.0,
            "targets": [{"target": {"predicate_type": "minecraft:tag_match", "tag": tag},
                         "state": f"{MOD}:{name}_ore"} for tag in REPLACEABLE]})
        write(DATA / f"worldgen/placed_feature/{feature}.json", {
            "feature": f"{MOD}:{feature}",
            "placement": [
                {"type": "minecraft:count", "count": {
                    "type": "minecraft:uniform", "min_inclusive": round(count - half), "max_inclusive": round(count + half)}},
                {"type": "minecraft:in_square"},
                {"type": "minecraft:height_range", "height": {
                    "type": "minecraft:uniform", "min_inclusive": {"absolute": 0}, "max_inclusive": {"absolute": top}}},
                {"type": "minecraft:biome"}]})
    write(DATA / "neoforge/biome_modifier/ores.json", {
        "type": "neoforge:add_features", "biomes": "#minecraft:is_overworld",
        "features": [f"{MOD}:ore_{name}" for name in ORES], "step": "underground_ores"})

    # Rubber trees: hooks/src/glue/tree.rs counts and places them; a biome of the original's name
    # match ("taiga", "forest" or "jungle", "swamp") says how many.
    for name, biomes in TREES.items():
        write(DATA / f"worldgen/feature/rubber_trees_{name}.json", {"type": f"{MOD}:rubber_trees_{name}"})
        write(DATA / f"worldgen/placed_feature/rubber_trees_{name}.json",
              {"feature": f"{MOD}:rubber_trees_{name}", "placement": []})
        write(DATA / f"neoforge/biome_modifier/rubber_trees_{name}.json", {
            "type": "neoforge:add_features", "biomes": [f"minecraft:{b}" for b in biomes],
            "features": [f"{MOD}:rubber_trees_{name}"], "step": "vegetal_decoration"})


if __name__ == "__main__":
    main()
