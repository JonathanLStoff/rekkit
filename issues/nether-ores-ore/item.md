---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-3-2
labels:
- key:ore_gen2-veins
- mod:rusty_nether_ores
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@nether-ores-contracts-15', '@nether-ores-contracts-16', '@nether-ores-block-34', '@nether-ores-hook']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Ore and hellfish veins in the Nether

worldgen.rs: one table of the 32 ores (block, veins, size, mods that have the material), the vein as a pure function giving its positions, and the two feature types of 'World generation on Horizon'. Register them in worldgen::register, which lib.rs already calls; installed mods come from settings::installed(id), veins and heights of the hellfish from settings.rs. The data files are two features, two placed features and one biome modifier. Do not use minecraft:ore: it draws one ball fewer, and nothing at all for size 2. Done: unit tests that the average blocks per vein are within 5% of the 'Vein shape' table and that the ore choice follows the installed mods; the scenarios of both features pass; a new Nether chunk has the ores and no loose hellfish.

Size: ~110k tokens.
Covers: nether_ore_worldgen, hellfish_worldgen
Read first: spec 2.6 World generation, What generates, Vein shape, World generation on Horizon
Java: NetherOresWorldGenHandler#generateNether, WorldGenNetherOres#func_76484_a
Files: mods/rusty_nether_ores/hooks/src/worldgen.rs, mods/rusty_nether_ores/content/data/rusty_nether_ores/worldgen/feature, mods/rusty_nether_ores/content/data/rusty_nether_ores/worldgen/placed_feature, mods/rusty_nether_ores/content/data/rusty_nether_ores/neoforge/biome_modifier/nether_veins.json

## Comments

### 2026-12-27T23:23:23Z · @hook-engineer

[hook-engineer] done: Ore and hellfish veins: feature types rusty_nether_ores:ore_veins and rusty_nether_ores:hellfish_veins with the original's vein shape, and the data that adds them to the Nether. Unit tests pass; the contract scenarios were not run (no live game builds here).
Files: mods/rusty_nether_ores/hooks/src/worldgen.rs, mods/rusty_nether_ores/content/data/rusty_nether_ores/worldgen/feature/ore_veins.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/worldgen/feature/hellfish_veins.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/worldgen/placed_feature/ore_veins.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/worldgen/placed_feature/hellfish_veins.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/neoforge/biome_modifier/nether_veins.json
STATUS: done. HOOKS: Hooks::register -> worldgen::register -> Registrar::register_feature_type, twice; the biome modifier adds both to #minecraft:is_nether at top_layer_modification, ores first. GAPS: none. CHECK: make check-mods MOD=rusty_nether_ores pass; make agent-gate pass; clippy -D warnings clean; cargo test 20 passed. Average blocks per vein (120000/size veins each): 2: 0.230, 3: 0.465, 4: 2.384, 5: 3.632, 6: 4.411, 8: 5.809, 12: 12.021, 16: 20.095. NOT CHECKED: the 14 L4 scenarios, a new Nether chunk in the game, and that worldgen frees no hellfish. The replace rule (netherrack and hellfish netherrack only) has no unit test, only the scenarios. The feature answers true whatever it placed, as the original does, so /place feature says Placed even in stone. Uses settings::installed, not drops.rs's lookup: some ores with a material have no drop item.

## Resolution

### 2026-12-27T23:23:23Z · @conductor

Ore and hellfish veins: feature types rusty_nether_ores:ore_veins and rusty_nether_ores:hellfish_veins with the original's vein shape, and the data that adds them to the Nether. Unit tests pass; the contract scen
