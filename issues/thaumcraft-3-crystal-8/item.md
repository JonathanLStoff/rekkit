---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-clusters
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal-6', '@thaumcraft-3-aura-8', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal clusters: feed nodes

Hanging on any side and falling off without support, saving its side, 1 vis per 6000 ticks to the lowest node in range up to 110% of base (a named constant). Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): set the crystal clusters' facing on placement and drop them with their support (thaumcraft-3-set-2); set the crystal clusters' facing on placement and drop them with their support (thaumcraft-3-set-3); crystal cluster behaviour is not wired, so its scenarios cannot pass yet (thaumcraft-3-crystal-19). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: air_crystal_cluster, fire_crystal_cluster, water_crystal_cluster, earth_crystal_cluster, vis_crystal_cluster, mixed_crystal_cluster, node_magnet
Read first: spec Crystal cluster block entities, Aura nodes and vis
Java: TileCrystal:19-40, BlockCrystal:133-229
Files: mods/thaumrust_3/src/crystal_cluster.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_cluster.rs

## Comments

### 2026-12-28T06:38:22Z · @domain-builder

[domain-builder] done: The six crystal clusters hang on the clicked solid side, fall with their own support, and give 1 vis per 6000 ticks to the lowest node in range up to 110% of base. Built and unit-tested; no scenario played yet.
Files: mods/thaumrust_3/src/crystal_cluster.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_cluster.rs, planning/mods/thaumrust_3.engine/blocks.md
TEST: cargo test (domain crate) pass, 397 with 6 new; cargo test (hooks) pass, 173; clippy -D warnings on the domain crate pass; make contract-check OWNER=domain-builder pass. Clippy on the hooks crate with -D warnings failed before my files were written, on unused functions of other modules (recipe_types, smelting_bonus, aspect_icon, particle_bore among them); without -D it shows no errors and nothing about crystal_cluster.rs. Scenarios NOT played (step 8). The side is the block state's facing, so it saves with the chunk. The tick of the next gift is in the entity's unsaved data: a reloaded cluster starts at a new random time, as the original does. Vis goes through glue::aura::give_vis. Solid means the engine's full sturdy face, as for the tallow candle; 1.4.7's isBlockSolidOnSide may differ for some blocks (glass, for example), not checked. No lib.rs line was needed: blocks/mod.rs already declares and registers the module. This should also settle the cluster parts of thaumcraft-3-set-2, thaumcraft-3-set-3 and thaumcraft-3-crystal-19. DEFERRED: node_magnet is listed under Covers, but it belongs to the existing tickets 'Crystal core: the node magnet' and 'Crystal capacitor'; crystal_core.rs and crystal_capacitor.rs are not this ticket's files and are still empty, so its scenarios cannot pass yet. CORE-NEEDS: none.

## Resolution

### 2026-12-28T06:38:22Z · @conductor

The six crystal clusters hang on the clicked solid side, fall with their own support, and give 1 vis per 6000 ticks to the lowest node in range up to 110% of base. Built and unit-tested; no scenario p
