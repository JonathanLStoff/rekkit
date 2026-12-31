---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-render-devices
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-11', '@thaumcraft-3-hungry-2', '@thaumcraft-3-arcane-12', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Bellows, chest lid and worktable wand

The pumping bellows, the chest lid and the wand lying on the worktable. Draw through the renderer or display hooks the engine has; if one is missing, report it and draw the resting model. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): arcane worktable: draw the wand lying on its top (arcane-worktable-draw); hungry chest: the lid does not move, its model is static (hungry-chest-lid); thaumrust_3 render_devices: draw the hungry chest's lid (thaumcraft-3-render-2). Also left for it by others (detail in issues/<name>/item.md): draw the bellows' bag from PUMPS.inflation (thaumcraft-3-draw-3); make the machine renderers use the six model sheets (thaumcraft-3-make-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: arcane_bellows, hungry_chest, arcane_worktable
Read first: spec Block entity renderers
Java: TileBellowsRenderer:10-66, TileChestHungryRenderer:12-56, TileArcaneWorkbenchRenderer:15-42
Files: mods/thaumrust_3/src/render/devices.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_devices.rs

## Comments

### 2026-12-28T07:14:40Z · @domain-builder-pro

[domain-builder-pro] done: Renderers written for the pumping bellows, the hungry chest with its moving lid and the wand on the arcane worktable. They compile and their unit tests pass; nothing was seen in the game. The bellows' and lid's movement stays hidden or doubled by the still block models until the content follow_up (render_shape) is done.
Files: mods/thaumrust_3/src/render/devices.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_devices.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done, not played.
FILES: devices.rs has the model boxes, turns, plank and bag movement, lid angle, the wand's place and its sync code. render_devices.rs draws them: the bellows whole from PUMPS.inflation, the chest whole from LIDS.openness, the wand as the engine's own item model, 0.75 long and 0.045 thick. Both were declared and registered in blocks/mod.rs already; lib.rs is unchanged.
WAND SYNC: the client's copy of a block entity has no items and a menu click does not sync by itself. A second part on the worktable's type (TableLook) therefore sends the tag shown_wand (byte, 0 none, 1 to 3 the wand) and syncs when the wand in the slot changes. It writes nothing to the saved data.
TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (482). cargo clippy on the same crate, --all-targets -D warnings: clean. render_devices tests in the hooks crate: 2 pass. Clippy with -D warnings on the hooks crate as a whole FAILS on other tickets' files (many are functions not used yet: aspect_icon, particle_bore, particle_block, zombies, research and others); nothing in render_devices.rs. make contract-check MOD=thaumrust_3 fails with 170 problems, none of them for arcane_bellows, hungry_chest or arcane_worktable.
SCENARIOS: none played (step 8).
UNIT TESTS THE CONTRACTS ASK FOR: pump, wheeze, eating sound, lid and chest sounds are covered by the finished tickets in src/bellows.rs and src/hungry_chest.rs; here are the geometry and the sync.
TO LOOK AT IN THE GAME: which way the wand points on the table (picture's top to the south, its right to the west), the lid opening at the back, the nozzle pointing at the furnace.
ENGINE REFERENCE: render.md now says that render_shape goes inside properties, that client block entities have no items, how to add a second part to our own type, how a client reads the facing, how draw.item is placed, and LayerDefinition::create.
DEFERRED: the bellows as an item do not pump in the inventory (TileBellowsRenderer:25-28), see follow_up.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:14:40Z · @conductor

Renderers written for the pumping bellows, the hungry chest with its moving lid and the wand on the arcane worktable. They compile and their unit tests pass; nothing was seen in the game. The bellows'
