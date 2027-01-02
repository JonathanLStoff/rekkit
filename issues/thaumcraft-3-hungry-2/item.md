---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-chest
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-hungry', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Hungry chest

27 slots with the vanilla chest screen, swallowing item entities, sounds, lid state, drops when broken, hoppers on every side, saving. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: hungry_chest, wooden_devices
Read first: spec Hungry Chest block entity
Java: TileChestHungry:87-158, BlockChestHungry:50-114
Files: mods/thaumrust_3/src/hungry_chest.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs

## Comments

### 2026-12-28T05:19:28Z · @domain-builder

[domain-builder] done: Hungry chest written: 27 slots open to all sides, vanilla-looking screen, swallowing, sounds, lid state, facing. Unit tests and checks pass; not played in the game, and it needs a menu content file first.
Files: mods/thaumrust_3/src/hungry_chest.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done (no scenario played: that is step 8)
TEST: cargo test on mods/thaumrust_3 pass (276+1); clippy -D warnings on it clean; the hooks crate builds, its 69 tests pass, no warning from hungry_chest (clippy still has dead-code warnings in other tickets' files, e.g. aspect_table.rs, aura.rs); make contract-check OWNER=domain-builder clean.
UNTESTED: everything that needs the engine: swallowing, the one-shot fields to the clients, spilling by the engine's own container, hoppers, saving, the screen.
LID: the server keeps an unsaved lid for the sounds; clients get the one-shot fields 'viewers' and 'bite' and move their own. As in the original, a client that loads the chunk while someone has the chest open sees it closed until the next change.
FACING: state_for_placement uses the yaw; set_placed_by turns a chest placed from steeply above or below to south (the original stores up/down, drawn like south).
LIMIT: slots stop at 64 even for an item with a larger stack size.
DEFERRED: drawing the moving lid (render_devices ticket). The levitator scenarios of wooden_devices belong to the levitator ticket.
CORE-NEEDS: none
ENGINE DOCS: blocks.md got set_client_update_fields and mod_container_viewers, and now says that a block entity's data is not saved.

## Resolution

### 2026-12-28T05:19:28Z · @conductor

Hungry chest written: 27 slots open to all sides, vanilla-looking screen, swallowing, sounds, lid state, facing. Unit tests and checks pass; not played in the game, and it needs a menu content file fi
