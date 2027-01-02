---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-tank-fluid
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-xpjuice-fluid', '@openblocks-tank-tank', '@openblocks-tank-contract', '@openblocks-tank-contract-2', '@openblocks-filledbucket-tank', '@openblocks-filledbucket-tank-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: tank: fluid joining and sharing as pure Rust (column, balance, fall, item share)

Pure Rust, no engine types, in tank_fluid.rs. Capacity 16000 mB (1000 x bucketsPerTank 16), one fluid, every face takes and gives. Fill: fills this tank, passes the rest to the tank above, up to the world height; walk the column iteratively with the world height as the bound (the Java recursion is the hazard); refuses other fluids. Drain: the tank above empties first. Fall: into the tank below, then balance. Balance: the four horizontal neighbours that accept the fluid take the suggested level = total / (count + 1); skipped when within 1 mB; only when the difference is at least tankFluidUpdateThreshold (0). Item share for a stack of n tanks: each holds amount / n (rounded down), fill returns amount x n stored, drain takes maxDrain / n from each. Unit tests: no fluid created; a stack of n loses at most n - 1 mB per call; the top of a column drains first; the comparator value 0 when empty, else max(1, trunc(15 x fill)). Done: unit tests written.

Size: ~80k tokens.
Covers: tank
Read first: spec Tank (block `tank`)
Java: TileEntityTank#fill, TileEntityTank#fillColumn, TileEntityTank#drain, TileEntityTank#drainFromColumn, TileEntityTank#tryBalanceNeighbors, TileEntityTank#tryFillBottomTank
Files: mods/openblocks/src/xp/tank_fluid.rs

## Comments

### 2026-12-30T06:42:41Z · @domain-builder

[domain-builder] partial: Column fill and drain, falling, balancing and the comparator work in the game and in unit tests.
Files: mods/openblocks/src/xp/tank_fluid.rs
STATUS: partial
TEST: unit tests passed (10 in tank_fluid). In the game passed: falls to the tank below, 1000 mB in five tanks is 200 each, the drain takes the upper tank first, comparator 0, 1, 7, 15.
LEFT: Stopped by the token budget (3.06M billed), not by a finished check. One unexplained result, see openblocks-tank-block: 2000 mB from one click over a full lower tank. The setting tankTicks=false and the balance threshold were not played.
CORE-NEEDS: none

### 2026-12-30T08:01:45Z · @domain-builder

[domain-builder] done: Tanks fall, balance and pass fluid up as the original's do; 4000 mB survive two chunk reloads.
Files: mods/openblocks/src/xp/tank_fluid.rs, mods/openblocks/src/xp/tank_item.rs, mods/openblocks/hooks/src/xp/tank_item.rs, mods/openblocks/src/xp/liquid_xp.rs
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Falling, balancing (200 mB in five tanks), passing up through a full tank, refusing water, two reloads: all passed (xpI, xpJ; falling, balancing and a reload again in xpO). The tooltip line was invisible (a colour without its opaque part) and is now grey (picture, xpL). LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: Nothing. SHARED FILES: none. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK. DEFERRED: A stack of tanks as a fluid container has unit tests only: I know of no vanilla thing that would use it in the game. CORE-NEEDS: none

## Resolution

### 2026-12-30T08:01:45Z · @conductor

Tanks fall, balance and pass fluid up as the original's do; 4000 mB survive two chunk reloads.
