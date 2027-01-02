---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-plate
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-pressure-3', '@thaumcraft-3-owned', '@thaumcraft-3-config', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane pressure plate

Owner, access list and setting, the three messages, who presses it in each setting, redstone out, saving. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: arcane_pressure_plate, warding
Read first: spec Arcane Pressure Plate block entity, Warded blocks and keys
Java: BlockWoodenDevice:254-300, BlockWoodenDevice:421-539
Files: mods/thaumrust_3/src/arcane_pressure_plate.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_pressure_plate.rs

## Comments

### 2026-12-28T14:57:23Z · @domain-builder

[domain-builder] done: Arcane pressure plate: three settings with messages, who presses it in each, redstone, sounds, saving; hooks written and wired. Unit tests, clippy and contract-check pass; not played in the game.
Files: mods/thaumrust_3/src/arcane_pressure_plate.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_pressure_plate.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
TEST: cargo test (719 pass), clippy -D warnings, hooks clippy (nothing from this file), make contract-check OWNER=domain-builder: pass. Scenarios NOT run (step 8). Setting and pressed are block state properties, so they save with the chunk and come back with a restored plate; owner and guests are in warding.rs. Sound: random.click is minecraft:block.lever.click, as in arcane_worktable.rs. Never pressed by a bat (Java), nor by spectators, displays, interactions and markers (kinds newer than the original). A pressed plate is checked every 20 ticks through a scheduled block tick, asked for in on_place. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:57:23Z · @conductor

Arcane pressure plate: three settings with messages, who presses it in each, redstone, sounds, saving; hooks written and wired. Unit tests, clippy and contract-check pass; not played in the game.
