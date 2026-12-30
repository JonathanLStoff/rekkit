---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-warded-glass
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-flowers', '@thaumcraft-3-flowers-2', '@thaumcraft-3-warded-14', '@thaumcraft-3-flowers-3', '@thaumcraft-3-config', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded glass: owner and joined frame

The same rules as warded stone through src/warding.rs, but nothing drops when it is broken with the switch off; only a wand gives it back (hardness 5 then). Keeps the side properties that join the frame when a neighbour changes. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: warded_glass
Read first: spec Warded Glass, Owned blocks
Java: BlockCosmeticOpaque:104-139, BlockCosmeticOpaqueRenderer:31-76
Files: mods/thaumrust_3/src/warded_glass.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_glass.rs

## Comments

### 2026-12-28T15:31:00Z · @domain-builder

[domain-builder] done: Warded glass joins its frame with the warded glass around it, pistons cannot push it, and the shared warding code gives it its owner, breaking, coming back and wand. Compiled and unit-tested, not played in the game.
Files: mods/thaumrust_3/src/warded_glass.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_glass.rs, planning/mods/thaumrust_3.engine/blocks.md
TEST: cargo test (mods/thaumrust_3) pass, 779 unit tests; cargo clippy --all-targets -D warnings on the same crate pass; make contract-check OWNER=domain-builder clean; the hooks crate builds. Clippy with -D warnings on the hooks crate fails, with no finding in warded_glass.rs (see follow_up). SCENARIOS: none of the 13 has been played; that is step 8. WIRING: warded_glass was already declared and registered in glue/blocks/mod.rs, and the lib.rs hooks of warding.rs already cover it, so no line was added. FRAME: state_for_placement, on_place and update_shape keep the six side properties. on_place also corrects the glass next to it, because a restored block is written with KNOWN_SHAPE and its neighbours' update_shape is not called. A side whose neighbour is not loaded keeps its value. ENGINE: Horizon's level/update.rs runs on_place before the block entity is made, so changing the own state there should not lose the owner; read in the source, not seen in the game. The contracts have no `notes` asking for unit tests; the tests cover state names, strip geometry in the models, resistance 999, the empty loot table, wand ownership and digging with the option on and off. DEFERRED: nothing. CORE-NEEDS: nothing.

## Resolution

### 2026-12-28T15:31:00Z · @conductor

Warded glass joins its frame with the warded glass around it, pistons cannot push it, and the shared warding code gives it its owner, breaking, coming back and wand. Compiled and unit-tested, not play
