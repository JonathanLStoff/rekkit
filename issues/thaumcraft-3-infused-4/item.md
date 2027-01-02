---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-infused
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infused', '@thaumcraft-3-infused-2', '@thaumcraft-3-infused-3', '@thaumcraft-3-biome', '@markedly-fixed-cactus', '@thaumcraft-3-aura-8', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infused stones: trading vis with nodes

The random tick, 1 in 500: give 10 vis and turn dull, spread to a stone beside it for 50 vis, or as dull stone take 10 vis and gain an element. Xp 3 to 7 when mined, sparkles when hit. Nodes and vis come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone
Read first: spec Infused stones, Biome aura data
Java: BlockCustomOre:97-104, BlockCustomOre:122-200, UtilsFX#infusedStoneSparkle
Files: mods/thaumrust_3/src/infused_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs

## Comments

### 2026-12-28T07:53:55Z · @domain-builder-pro

[domain-builder-pro] done: Infused stones trade vis with aura nodes on a random tick (give 10 and turn dull, spread for 50, dull takes 10 and gains an element), give 3 to 7 xp plus fortune, and have their colours and hit sparkles. Wired in; scenarios not played yet.
Files: mods/thaumrust_3/src/infused_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (602, 10 of them for this ticket). cargo clippy with --all-targets -- -D warnings: pass. Hooks crate: it compiles, clippy shows nothing for infused_stone.rs, and every_register_function_is_called passes. make contract-check still reports 149 problems in the mod; none of its lines names an infused stone.
NOT TESTED: nothing was played in the game. No L3 or L4 scenario was run, and the glue (queue, block_drops, tints, sparkles) has no unit tests of its own; it only compiles.
Random tick: a part gets a LevelWriteHost, which cannot reach the nodes. The 1 in 500 is drawn there and the position queued; infused_stone::tick does the trade in level_tick_post of the same level, before the nodes' own tick. Trades run one after another on the current node level, so several stones cannot overshoot a node.
Xp is set in the global block_drops hook, not in exp_drop: the engine sets a part's exp_drop answer to 0 for silk touch, while the original gives xp then too. An exploded stone gives xp as well, as the original's drop method does. None is given when a player's break has no drops (wrong tool).
Overlay colours in the world: they were only in the item definitions, so placed blocks had no tint source. They are now registered from the glue (infused_stone::tints); a unit test compares them with the item definitions.
lib.rs: four lines (level_tick_post, server_stopped, block_drops, register_block_tint_sources).
Engine reference: blocks.md now has add_hit_effects, with_random on LevelWriteHost, and the experience field of block_drops. It is about 16,060 characters, slightly over its 16,000.
DEFERRED: the exact gravity of the hit sparkles, see the follow_up.
CORE-NEEDS: none

## Resolution

### 2026-12-28T07:53:55Z · @conductor

Infused stones trade vis with aura nodes on a random tick (give 10 and turn dull, spread for 50, dull takes 10 and gains an element), give 3 to 7 xp plus fortune, and have their colours and hit sparkl
