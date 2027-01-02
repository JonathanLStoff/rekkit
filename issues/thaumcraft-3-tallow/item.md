---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-candles
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-candles', '@thaumcraft-3-candles-2', '@thaumcraft-3-candles-3', '@thaumcraft-3-candles-4', '@thaumcraft-3-candles-5', '@thaumcraft-3-candles-6', '@thaumcraft-3-candles-9', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Tallow candles: support and flame

Stands only on a solid top, drops itself in its colour when that goes, smoke and flame at 0.7 high. One module for all 16 colours. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle, pink_tallow_candle, gray_tallow_candle, light_gray_tallow_candle, cyan_tallow_candle, purple_tallow_candle, blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle
Read first: spec Tallow candles
Java: BlockCandle:26-43, BlockCandle:90-96
Files: mods/thaumrust_3/src/tallow_candle.rs, mods/thaumrust_3/hooks/src/glue/blocks/tallow_candle.rs

## Comments

### 2026-12-28T05:44:25Z · @domain-builder

[domain-builder] done: All 16 tallow candles stand only on a solid top, fall off as their own item when it goes, and give smoke and flame at 0.7 high; wired, not yet played in the game.
Files: mods/thaumrust_3/src/tallow_candle.rs, mods/thaumrust_3/hooks/src/glue/blocks/tallow_candle.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test (thaumrust_3) pass, 328 tests, 3 of them new; cargo clippy (thaumrust_3) clean; contract-check OWNER=domain-builder clean; cargo test (hooks crate) pass, 116 tests. Clippy with -D warnings on the hooks crate fails on unused functions in other tickets' glue files that nothing calls yet, none in this ticket's files. NOT RUN: the contract scenarios (step 8) and the particles in a client. The covered contracts have no `notes`, so no extra unit tests were asked for. Light 14, shape, no collision and the loot tables were already in the content. DESIGN: can_survive and update_shape read LevelHost::face_sturdy(below, Up, Full); an unloaded support keeps the candle; update_shape returns air and relies on the game to drop the loot, as the bellows do. 'Solid top' is the engine's present-day rule, which can differ from 1.4.7's for some blocks. can_survive_v2 (worldgen) is not implemented: this ticket has no candle placed by world generation. Smoke and flame use the global client hook block_animate_tick (one line in lib.rs). Engine lookups added to blocks.md: face_sturdy, BlockState::block, block_animate_tick. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T05:44:25Z · @conductor

All 16 tallow candles stand only on a solid top, fall off as their own item when it goes, and give smoke and flame at 0.7 high; wired, not yet played in the game.
