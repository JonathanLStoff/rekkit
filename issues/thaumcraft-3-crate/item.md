---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:lk-modules-roots
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crate roots: every top module

Declare every top module of both crates and create each one empty but compiling, so later module tickets only fill their own. Domain crate folders (<name>/mod.rs): aspects, aura, client, golems, items, recipes, research, worldgen, infusion_altar, magic_mirror, render, research_table. Domain crate files: config, alembic, arcane_bore, arcane_bore_base, arcane_bore_dig, arcane_bore_screen, arcane_door, arcane_ear, arcane_levitator, arcane_pressure_plate, arcane_worktable, arcane_worktable_screen, bellows, brain_jar, crucible, crystal_capacitor, crystal_cluster, crystal_core, flux_goo, golem_screens, golem_screens_advanced, hand_mirror_screen, hungry_chest, infernal_furnace, infused_stone, infusion_altar_screen, magical_flowers, magical_saplings, magical_trees, marker, nitor, obsidian_totem, portable_hole, research_popup, research_table_screen, tallow_candle, thaumonomicon_map, thaumonomicon_pages, thaumonomicon_recipes, warded_glass, warded_jar, warded_stone, warding. Glue folders (<name>/mod.rs): blocks, client, entities, items, worldgen. The mod must be scaffolded first. Done: both crates build. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Files: mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/hooks/src/glue/mod.rs

## Comments

### 2026-12-28T01:06:55Z · @scaffolder

[scaffolder] done: Declared and created all 55 domain modules (12 folders, 43 files) and the 5 glue folders, each empty; both crates build.
Files: mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/aura/mod.rs, mods/thaumrust_3/src/client/mod.rs, mods/thaumrust_3/src/golems/mod.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/src/recipes/mod.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/worldgen/mod.rs, mods/thaumrust_3/src/infusion_altar/mod.rs, mods/thaumrust_3/src/magic_mirror/mod.rs, mods/thaumrust_3/src/render/mod.rs, mods/thaumrust_3/src/research_table/mod.rs, mods/thaumrust_3/src/config.rs, mods/thaumrust_3/src/alembic.rs, mods/thaumrust_3/src/arcane_bore.rs, mods/thaumrust_3/src/arcane_bore_base.rs, mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/src/arcane_bore_screen.rs, mods/thaumrust_3/src/arcane_door.rs, mods/thaumrust_3/src/arcane_ear.rs, mods/thaumrust_3/src/arcane_levitator.rs, mods/thaumrust_3/src/arcane_pressure_plate.rs, mods/thaumrust_3/src/arcane_worktable.rs, mods/thaumrust_3/src/arcane_worktable_screen.rs, mods/thaumrust_3/src/bellows.rs, mods/thaumrust_3/src/brain_jar.rs, mods/thaumrust_3/src/crucible.rs, mods/thaumrust_3/src/crystal_capacitor.rs, mods/thaumrust_3/src/crystal_cluster.rs, mods/thaumrust_3/src/crystal_core.rs, mods/thaumrust_3/src/flux_goo.rs, mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/src/golem_screens_advanced.rs, mods/thaumrust_3/src/hand_mirror_screen.rs, mods/thaumrust_3/src/hungry_chest.rs, mods/thaumrust_3/src/infernal_furnace.rs, mods/thaumrust_3/src/infused_stone.rs, mods/thaumrust_3/src/infusion_altar_screen.rs, mods/thaumrust_3/src/magical_flowers.rs, mods/thaumrust_3/src/magical_saplings.rs, mods/thaumrust_3/src/magical_trees.rs, mods/thaumrust_3/src/marker.rs, mods/thaumrust_3/src/nitor.rs, mods/thaumrust_3/src/obsidian_totem.rs, mods/thaumrust_3/src/portable_hole.rs, mods/thaumrust_3/src/research_popup.rs, mods/thaumrust_3/src/research_table_screen.rs, mods/thaumrust_3/src/tallow_candle.rs, mods/thaumrust_3/src/thaumonomicon_map.rs, mods/thaumrust_3/src/thaumonomicon_pages.rs, mods/thaumrust_3/src/thaumonomicon_recipes.rs, mods/thaumrust_3/src/warded_glass.rs, mods/thaumrust_3/src/warded_jar.rs, mods/thaumrust_3/src/warded_stone.rs, mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q on the domain crate pass (1 existing test); cargo build -q on hooks/Cargo.toml pass, no warnings. hooks/src/lib.rs was not in the ticket's list of files to edit, but it needed one line (`mod glue;`) or the glue would never be compiled. `glue` is private to the hooks crate.

## Resolution

### 2026-12-28T01:06:55Z · @conductor

Declared and created all 55 domain modules (12 folders, 43 files) and the 5 glue folders, each empty; both crates build.
