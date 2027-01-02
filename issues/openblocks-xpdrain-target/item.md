---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-xpdrain
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-xpjuice-fluid', '@openblocks-tank-block', '@openblocks-xpdrain-data', '@openblocks-xpdrain-contract', '@openblocks-xpdrain-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpdrain: target search, XP orbs and players into a tank

Every 100 ticks (ticks % 100 == 0) scan down from y - 1 to y = 1: the first non-air fluid handler is the target; the scan stops at the first opaque block without one; the target is a weak reference, dropped when removed. Server only, each tick with a target: an orb whose box lies in the bottom 0.3 of the cell gives 20 x value mB, only when the whole amount is accepted, then it is removed. A player whose box lies in the cell gives up to 4 points per tick, the points the target accepts (liquidToXp, rounded down), then they are taken; "random.orb" every 4 ticks. Nothing stored. Done: the drain's scenarios pass at their levels; no XP or fluid created.

Size: ~70k tokens.
Covers: xpdrain
Read first: spec XP drain (block `xpdrain`)
Java: TileEntityXPDrain#searchForTank, TileEntityXPDrain#tryConsumeOrb, BlockXPDrain
Files: mods/openblocks/src/xp/xpdrain.rs, mods/openblocks/hooks/src/xp/xpdrain.rs

## Comments

### 2026-12-30T08:01:58Z · @domain-builder

[domain-builder] done: The xp drain takes xp from players and orbs into the first tank below, 4 points a tick, 20 mB a point.
Files: mods/openblocks/src/xp/xpdrain.rs, mods/openblocks/hooks/src/xp/xpdrain.rs, mods/openblocks/hooks/src/xp/xp_orb_no_fly.rs, mods/openblocks/hooks/src/lib.rs
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Contract xpdrain.json, on the last content: 3 of 7 passed as written (xpM), and one of those, 'finds no tank through an opaque stone block', proves nothing as written. The other four fail through their own steps. My corrected versions of those four and of the stone one all passed (5 of 5, xpM). Also passed in xpM: a chest between drain and tank is passed, glass stops it, three orbs lying as one count for all three, a player with one level loses 7 points and no more. So did 40 points in ten counted ticks. A drain placed at exactly 45 degrees between two sides faces as in Java, which rounds that tie upwards. LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: The sound while it drains. SHARED FILES: hooks/src/lib.rs: one line in server_stopped. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK. DEFERRED: none. CORE-NEEDS: none

## Resolution

### 2026-12-30T08:01:58Z · @conductor

The xp drain takes xp from players and orbs into the first tank below, 4 points a tick, 20 mB a point.
