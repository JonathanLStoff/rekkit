---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-forge-logic
- mod:oxidized_shards
- role:domain-builder
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-2', '@soul-shards-contracts-5', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul forge: fuel, progress and stalls in pure Rust

The forge's state (three slots, fuel, fuel of the last essence, progress, time of the input) and its tick as a pure function: the recipe for the input is handed in (output item, count, ticks), the result says what changed (slots, lit). Keep the original's order of steps: the lighting tick cooks nothing, finishing and relighting never share a tick. The one change: progress above the input's time goes to 0. Also the gauge sizes (flame, arrow) and the save form. Slots from rekkit_core::inventory. Unit tests: 8 iron ore on one essence, a diamond on 8 and on 7, every stall, the swapped input. No engine types. src/lib.rs must declare the module; if the scaffold did not, say so in the report. Done: unit tests pass.

Size: ~80k tokens.
Covers: soul_forge, soul_forge_smelting
Read first: spec Soul forge block entity, 10. Uses from rekkit_core
Java: TESoulForge:111-168, TESoulForge:178-213
Files: mods/oxidized_shards/src/forge.rs

## Comments

### 2026-12-28T17:58:08Z · @domain-builder

[domain-builder] done: Soul forge state, tick, gauge sizes and save form written in pure Rust in forge.rs, with 15 unit tests; all checks pass.
Files: mods/oxidized_shards/src/forge.rs
STATUS: done
FILES: mods/oxidized_shards/src/forge.rs (src/lib.rs already declared the module)
TEST: cargo test pass (15), clippy -D warnings pass, cargo fmt --check clean, contract-check OWNER=domain-builder pass, agent-gate pass, check-mods pass.
API: Forge::tick(Option<&Smelt>) -> Changed { slots, lit }; the caller looks up the recipe of the item now in the input slot. Forge::save/load use rekkit_core ModBlockEntity: items = the three slots, nbt = burnTime, cookTime, currentItemBurnTime, itemCookTime. flame_height() is 0 or 2..14, arrow_width() is 0 or 1..24, both 0 when the fuel is out (formulas of the spec's GUI table).
FOR THE HOOKS: (1) Changed does not report the counters, which change on every lit tick: save and sync them while is_lit(), and also when lit changes. (2) When fuel ends in the tick that finishes an item, the forge is unlit for that one tick and relights in the next, so Changed.lit fires twice; the original sent no block update on that finishing tick (TESoulForge#g:123-124), so its front did not flicker, but it could also stay lit after the last item. This follows the spec's 'lit while fuel is left'. (3) The output stack must be built with the item's real max stack size, since merging uses ItemStack::can_merge, which compares it, and also damage and extra: a renamed stack in the output blocks the forge.
DIFFERENCE BESIDES THE TICKET'S ONE CHANGE: the original skips canCook when a swapped input's time equals the progress exactly (TESoulForge#g:119-124), so for that one tick it could add the result to a full or different output stack. Here the output is always checked, as spec 2.8 says ('the output must be the same item and fit in 64').
NOT PROVEN: no contract scenario was played in the game and no screenshots were taken (step 8). The recipe table is not in this file: recipes are handed in, and the unit tests use only iron ore and diamond.
DEFERRED: none
CORE-NEEDS: none

## Resolution

### 2026-12-28T17:58:08Z · @conductor

Soul forge state, tick, gauge sizes and save form written in pure Rust in forge.rs, with 15 unit tests; all checks pass.
