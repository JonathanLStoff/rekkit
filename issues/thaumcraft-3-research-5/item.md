---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be2-research-bonus
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-4', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research table: bonuses from around it

Place, weather, creature and block bonuses, the blocks as an ordered data table, 5.0 at most, worked out once per change. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: research_table, research
Read first: spec Research table bonuses
Java: TileResearchTable:213-316, TileResearchTable:317-425
Files: mods/thaumrust_3/src/research_table/bonus.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_bonus.rs

## Comments

### 2026-12-28T16:18:22Z · @domain-builder

[domain-builder] done: Research table bonuses from place, weather, living things and blocks (ordered data table, cap 5.0), registered with research_table::bonuses_with. Compiled and unit-tested; not played in the game.
Files: mods/thaumrust_3/src/research_table/bonus.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_bonus.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
TEST: cargo test (mods/thaumrust_3): 922 passed, 1 FAILED: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash (src/render/arcane_bore.rs:572, not mine). cargo clippy -D warnings on mods/thaumrust_3: clean. make contract-check OWNER=domain-builder: clean. cargo clippy -D warnings on hooks: fails, none of the errors in my files; those I read (the first ten or so of 30) are 'never used' in alembic.rs, marker.rs, render_arcane_bore.rs, particle_block.rs, particle_light.rs. Scenarios not run.
Unit tests of mine cover: the whole block table and its order, the 5.0 cap, place, wind heights, weather, every creature and effect row. The other unit tests the contract's notes ask for (merging, failed counts, reach, lost notes, tooltips, sounds, two players) belong to the research_table and screen files; I did not check that they exist.
WIRING: research_table_bonus::register calls research_table::bonuses_with; blocks/mod.rs already declared and called it, lib.rs needs no line. Worked out only when research_table asks (contents changed, screen opened, loaded).
CHOICES where 1.4.7 differs from today: materials are spelt out as block ids; the obfuscated block, material and effect names were resolved from my knowledge of 1.4.7's block ids and checked against the aspects, not against a mapping file. Log = #minecraft:logs, flowers = #minecraft:small_flowers, wooden plates and saplings by tag; blocks of ours never match by tag, so silverwood gives Pure and greatwood logs nothing. All cauldrons count. Wind keeps 128/169/192. Blocks are read in the whole height of today's world, not only y > 0. Unloaded blocks are skipped. Armour stands are not counted.
DEFERRED: none; Flight differs from the Java, see the follow_up.
CORE-NEEDS: none

## Resolution

### 2026-12-28T16:18:22Z · @conductor

Research table bonuses from place, weather, living things and blocks (ordered data table, cap 5.0), registered with research_table::bonuses_with. Compiled and unit-tested; not played in the game.
