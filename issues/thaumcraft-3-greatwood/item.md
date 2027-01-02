---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-greatwood
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-biome', '@thaumcraft-3-cinnabar-4', '@thaumcraft-3-ores', '@thaumcraft-3-ores-2', '@thaumcraft-3-saplings-3', '@thaumcraft-3-tree', '@thaumcraft-3-trees', '@thaumcraft-3-trees-2', '@thaumcraft-3-world-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Greatwood trees in the world

A feature type that places the greatwood shape, 1 chunk in 20 in the biomes of the silverwood flag (the original's quirk), not on flat worlds; 1 in 8 is a spider tree with its spawner, chest (the vanilla dungeon loot table) and cobwebs. Logs and leaves come from the blocks part. No greatwood in taiga, as in the original. Done: the greatwood scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: greatwood_tree, world_generation
Read first: spec Engine support, Greatwood tree
Java: WorldGenGreatwoodTrees#generate, ThaumcraftWorldGenerator#generateGreatwood
Files: mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/greatwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/greatwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/greatwood_tree.json

## Comments

### 2026-12-28T14:30:26Z · @hook-engineer

[hook-engineer] done: Greatwoods generate in new chunks (1 in 20 without a silverwood roll, biomes of the silverwood flag, not in flat worlds), 1 in 8 with a cave spider spawner, dungeon chest and cobwebs. Unit tests, clippy on the file and check-mods pass; no scenario was played and nothing was run in game. agent-gate fails on formatting in six files of other tickets.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/greatwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/greatwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/greatwood_tree.json, planning/mods/thaumrust_3.engine/world.md, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done
HOOKS:
- register_feature_type thaumrust_3:greatwood -> Greatwood::place -> one tree from tc::worldgen::tree_shape::generate_greatwood, spiders 1 in 8. /place feature uses it without the chunk roll or the flat check.
- register_placement_modifier_type thaumrust_3:greatwood_chunk (and silverwood_chunk) -> Chance::positions -> the chunk's tree roll from world seed and chunk, shared so that no chunk has both trees; nothing in flat worlds.
- level_load -> level_opened -> notes levels whose generator is minecraft:flat.
- level_tick_post -> tick -> fills spawner (SpawnData cave_spider) and chest (LootTable minecraft:chests/simple_dungeon) once their chunk is loaded; a feature cannot (FeatureContext::block_entity is not backed). Places still waiting are saved in the level attachment spider_nests.
- server_stopped -> stopped -> clears the statics.
UNCONFIRMED until played: that the engine makes no chunk of a level before its level_load (documented only for chunk_load); that merge_data fills a vanilla spawner and chest (documented as /data merge block). A nest placed in the last moment before a crash, before the next tick, stays empty.
Contract unit tests: 1/8 chance, both scale widths, cobwebs touching greatwood and chance per chunk are in tree_shape.rs (16 pass); chance per chunk on the real seed mix, the biome list against the silverwood flag, the saved nests and the spawner and chest data are in greatwood.rs (4 pass). No spider tree from a sapling: grow() has no spiders, only generate_greatwood does; the sapling's own glue was not looked at. world_generation asks also for the order of all steps and what the Nether and End get: only the tree step is covered here (its biome list has no Nether or End biome).
Engine reference: set_loot_table and block_entity corrected in world.md; new worldgen.md. world.md is at about 16,300 characters, over its 16,000.
GAPS: horizon: FeatureContext::block_entity is not backed.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 fail at cargo fmt --check, before its later steps ran.

## Resolution

### 2026-12-28T14:30:26Z · @conductor

Greatwoods generate in new chunks (1 in 20 without a silverwood roll, biomes of the silverwood flag, not in flat worlds), 1 in 8 with a cave spider spawner, dungeon chest and cobwebs. Unit tests, clip
