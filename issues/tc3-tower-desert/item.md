---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-aspect-points']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the wizard tower in deserts, its chest and how often; magical trees in hills and jungles

# thaumrust_3: the wizard tower in deserts, its chest and how often; magical trees in hills and jungles

1. **Desert villages.** The tower is sandstone there in the original (`ComponentWizardTower:102-108`: 1.4.7's village pieces swap cobblestone, planks, logs, stairs and gravel for sandstone in a desert); ours is cobblestone. Give the desert village's houses pool its own element of the tower with a processor that swaps the blocks as the original does, and let `finish()` in `hooks/src/glue/worldgen/tower.rs` use sandstone for the foundation and the stair test there.
2. **Chest.** 4 to 8 stacks, not 4 to 9 (`ComponentWizardTower:82-83`).
3. **How often.** The original rolls a limit of 0 or 1 towers for each village (`VillageManager:23-25`): never two, and about half the villages none. See what the pools can do (weight, a legacy single element, a limit in the glue's `finish()` or a structure processor) and come as near as the engine allows; say in the report what the result is.
4. **Biomes** (`src/worldgen/biomes.rs`): "extreme hills edge" is `windswept_forest` and "jungle hills" is `sparse_jungle` in current Minecraft for our rules (decided by the conductor, 2026-12-28), so magical trees grow there at the original's rates.

Acceptance: unit tests for 2 and 4 and the desert pool; `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 1 as a follow_up, plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/hooks/src/glue/worldgen, mods/thaumrust_3/src/worldgen, mods/thaumrust_3/content/data

## Comments

### 2026-12-28T22:30:09Z · @hook-engineer

[hook-engineer] done: Desert villages get a sandstone wizard tower with a sandstone foundation; the chest rolls 4 to 8 stacks; about 35-55% of villages get a tower and never two; magical trees grow in windswept_forest and sparse_jungle.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/src/worldgen/biomes.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/template_pool/village_houses.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/template_pool/village_houses_desert.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/template_pool/wizard_tower.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/template_pool/wizard_tower_desert.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/processor_list/wizard_tower.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/processor_list/wizard_tower_desert.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/wizard_tower.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/greatwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/silverwood_tree.json
STATUS: done
HOOKS: feature type wizard_tower_site + level_tick_post -> tower::finish: reads the tower's wall and uses sandstone for the foundation and sandstone_stairs for the stair test in a desert, cobblestone elsewhere.
DESERT: cobblestone -> sandstone, cobblestone stairs -> sandstone stairs, planks -> cut sandstone, and chiseled stone bricks -> chiseled sandstone (ComponentWizardTower:102-108 is this last one only; the others are 1.4.7's village base class, vanilla code not in the decompiled mod, from knowledge of it: planks take sandstone meta 2). Logs and gravel are not in the template.
HOW OFTEN: the original rolls limit 0 or 1 per village at weight 15. The pool elements have a fixed limit and no per-village roll, so the limit stays 1 (never two) and the weight went from 15 to 1, the lowest a pool allows. Measured with an own simulation of the jigsaw layout (target/scratch/tc3_tower_odds.py: real 26.4.1 pools and templates, flat ground, 1000 villages each), not in generated worlds. Villages with a tower at weight 1: plains 55%, savanna 46%, taiga 41%, desert 37%, snowy 35%. At weight 15 (150 villages each) 95-98%.
NEW POOLS: thaumrust_3:wizard_tower and thaumrust_3:wizard_tower_desert hold only the tower, so `/place jigsaw` places it for certain. No village uses them.
BIOMES: the two biomes also take their row's aura (windswept_forest 600, was 500; sparse_jungle stays 800).
CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass; worldgen::tower (12) and biomes (5) unit tests pass.
HARNESS: make e2e-mod ONLY=wizard_tower FAILS, 5 scenarios, all in follow_ups. 4 assume the old weight or stone; 1 has no {x} {y} {z} set. Seen in the game: the mod's pools load, and the desert draw placed a tower's wizard with no chiseled stone bricks near him. NOT seen in the game: the sandstone foundation and stair (unit tests only); the scenario below would show it and has not been played.
GAPS: see the horizon follow_up.

## Resolution

### 2026-12-28T22:30:09Z · @conductor

Desert villages get a sandstone wizard tower with a sandstone foundation; the chest rolls 4 to 8 stacks; about 35-55% of villages get a tower and never two; magical trees grow in windswept_forest and
