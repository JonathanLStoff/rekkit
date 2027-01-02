---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-ores-infused
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-biome', '@thaumcraft-3-config', '@thaumcraft-3-infused-3', '@thaumcraft-3-ores', '@thaumcraft-3-ores-2', '@thaumcraft-3-world-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infused stone generation

A feature type (register_feature_type) making one vein of size 4 at y 0-59, 8 per overworld chunk: an even pick of the five infused stones, one time in three the biome's element. World generation has no Host: if the biome cannot be read there, use one placed feature per element with biome tags instead and keep the odds. Keep the original heights as they are; do not stretch them to the deeper modern world. Done: both infused stone scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: ore_veins
Read first: spec Engine support, Ore veins, Biome aura data
Java: ThaumcraftWorldGenerator#generateSurface
Files: mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/ore_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/ore_infused_stone.json

## Comments

### 2026-12-28T14:15:08Z · @hook-engineer

[hook-engineer] done: Feature type thaumrust_3:infused_stone places one size 4 vein (even pick of five, one in three the biome's element); the placed feature makes 8 per overworld chunk at y 0-59. Unit tests pass; not played in game.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/ore_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/ore_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/ore_infused_stone.json, planning/mods/thaumrust_3.engine/world.md
STATUS: done. HOOKS: register_feature_type -> Vein::place -> one vein; tags_updated (server) -> infused::data_changed -> takes the TagKey of stone_ore_replaceables; level_tick_post (server) -> infused::tick -> lists the biome keys again after each data load. BIOME: a new chunk is asked by name (noise_biome_is, no host needed); in the running world (/place, regeneration) that answers None and the BiomeKey is compared with the listed keys. DIFFERENCES FROM THE JAVA: WorldGenMinable's shift of 8 blocks on x and z is left out (as modern ores do), so a chunk's veins stay in that chunk; no minecraft:biome filter, so regeneration also works in nether_wastes. The vein shape was written from knowledge of the 1.4.7 WorldGenMinable, whose Java was not in the brief. GAPS: none that block. CHECK: make check-mods MOD=thaumrust_3 pass; hooks cargo test pass (4 new tests), hooks clippy has no error and nothing on infused.rs; make agent-gate MOD=thaumrust_3 FAILS at its first step, cargo fmt, on src/arcane_ear.rs and src/arcane_levitator.rs (other tickets), so its later steps did not run. The hooks crate also has 63 warnings, none in infused.rs. No scenario was played. world.md is 16,172 characters, 172 over its limit; two duplicate lines were removed from it (client_config, attachment encoding).

## Resolution

### 2026-12-28T14:15:08Z · @conductor

Feature type thaumrust_3:infused_stone places one size 4 vein (even pick of five, one in three the biome's element); the placed feature makes 8 per overworld chunk at y 0-59. Unit tests pass; not pla
