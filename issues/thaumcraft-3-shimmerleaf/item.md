---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:bl-flowers
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-flowers', '@thaumcraft-3-flowers-2', '@thaumcraft-3-flowers-3', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Shimmerleaf and Cinderpearl

Soil and light rules (cinderpearl also on sand), 1 quicksilver or 1 blaze powder with fortune up to 1 + level, the plant itself to shears, wisps and flames. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: shimmerleaf, cinderpearl
Read first: spec Shimmerleaf and Cinderpearl
Java: BlockCustomPlant:43-54, BlockCustomPlant:95-151
Files: mods/thaumrust_3/src/magical_flowers.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_flowers.rs

## Comments

### 2026-12-28T14:15:20Z · @domain-builder

[domain-builder] done: Shimmerleaf and cinderpearl: soil, light and withering rules, wisps, smoke and flame, wired into the hooks crate. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/magical_flowers.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_flowers.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
TEST: cargo test (mod crate) pass; cargo clippy --all-targets -D warnings (mod crate) pass; contract-check OWNER=domain-builder clean. The hooks crate compiles and clippy names nothing in this ticket's files; with -D warnings it fails on unused code in other files. The 26 contract scenarios were not played (step 8). Drops, fortune, shears and light 7 come from the existing loot tables and block JSON, which match the Java by reading. Planting asks only for the soil (BlockCustomPlantItem:74); light of 8 or open sky is asked when a neighbour changes and on random ticks. A random tick queues the place and level_tick_post breaks it with its drops; the queue is not saved, a later random tick finds the flower again. lib.rs: one line each in level_tick_post and block_animate_tick. Wisps hang still as in FXWisp (gravity 0), so particle_light::colored_wisp, which sinks, is not used. Soils are exactly the original's four blocks: podzol, coarse dirt and red sand are refused. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:15:20Z · @conductor

Shimmerleaf and cinderpearl: soil, light and withering rules, wisps, smoke and flame, wired into the hooks crate. Compiled and unit-tested, not played.
