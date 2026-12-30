---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:lk-modules-glue
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Block glue modules

Create the blocks module of the hooks crate with one file per module and an empty register function in each, called from blocks/mod.rs, so later tickets each edit their own file: alembic, arcane_bore, arcane_bore_base, arcane_bore_dig, arcane_bore_screen, arcane_door, arcane_ear, arcane_levitator, arcane_pressure_plate, arcane_worktable, arcane_worktable_screen, bellows, brain_jar, crucible, crystal_capacitor, crystal_cluster, crystal_core, flux_goo, golem_screens, golem_screens_advanced, hand_mirror_screen, hungry_chest, infernal_furnace, infused_stone, infusion_altar, infusion_altar_screen, infusion_altar_sources, infusion_altar_structure, magic_mirror, magic_mirror_transport, magical_flowers, magical_saplings, magical_trees, marker, nitor, obsidian_totem, portable_hole, render_arcane_bore, render_crystals, render_devices, render_essentia, render_flux_goo, render_infusion_altar, render_starfield, research_popup, research_table, research_table_bonus, research_table_screen, research_table_structure, tallow_candle, thaumonomicon_map, thaumonomicon_pages, thaumonomicon_recipes, warded_glass, warded_jar, warded_stone, warding. Done: the hooks crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Read first: spec Engine support
Files: mods/thaumrust_3/hooks/src/glue/blocks/mod.rs

## Comments

### 2026-12-28T01:10:16Z · @scaffolder

[scaffolder] done: Created the 57 empty block glue modules of the thaumrust_3 hooks crate, each with a register function called from blocks/mod.rs; the crate builds, with dead-code warnings until lib.rs calls blocks::register.
Files: mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_base.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_ear.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_levitator.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_pressure_plate.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/bellows.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_capacitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_cluster.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_core.rs, mods/thaumrust_3/hooks/src/glue/blocks/flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_sources.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_flowers.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_saplings.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_trees.rs, mods/thaumrust_3/hooks/src/glue/blocks/marker.rs, mods/thaumrust_3/hooks/src/glue/blocks/nitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/obsidian_totem.rs, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_devices.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_essentia.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_infusion_altar.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_starfield.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_popup.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_bonus.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/tallow_candle.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_glass.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs
STATUS: done. CHECK: cargo build --manifest-path mods/thaumrust_3/hooks/Cargo.toml: pass, 63 dead_code warnings (58 from blocks, 5 from entities) because lib.rs does not call the register functions yet; make check-mods MOD=thaumrust_3: pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (1 test). Signature is register(r: &mut dyn Registrar), as in the other mods' glue. lib.rs was not in this ticket's file list, so it was left alone.

## Resolution

### 2026-12-28T01:10:16Z · @conductor

Created the 57 empty block glue modules of the thaumrust_3 hooks crate, each with a register function called from blocks/mod.rs; the crate builds, with dead-code warnings until lib.rs calls blocks::r
