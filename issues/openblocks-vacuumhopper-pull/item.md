---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-vacuumhopper-pull
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-vacuumhopper-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: vacuumhopper: pull, collect and output numbers

Pure Rust, no world access: pull_strength(d) for an entity at centre distance d inside the 3-block box (pull (dx/d, dy/d, dz/d) times (1 - d/15)^2 times 0.05 horizontal and 0.2 vertical, nothing at or beyond 15); collect at d < 1.1; the output every 10 ticks, 50 mB of xpJuice to the XP faces and one slot per 10 ticks up to 64 items; the XP orb rule: mB taken = min(orb mB, space), the orb keeps the points that did not fit (never lost). Done: unit tests at d = 1.1, 3, 15 and the boundaries pass; a partly full tank leaves the orb with its leftover points.

Size: ~60k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: TileEntityVacuumHopper
Files: mods/openblocks/src/machines/vacuumhopper_pull.rs

## Comments

### 2026-12-30T20:09:05Z · @domain-builder

[domain-builder] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/vacuumhopper_pull.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:46Z · @domain-builder

[domain-builder] partial: The pull is written and tested; the scenario for its limit needs a floor under the item and one more run (token budget reached)
Files: mods/openblocks/src/machines/vacuumhopper_pull.rs
STATUS: partial (token budget). TEST: unit tests at 1.1, 1.5, 3, 15 blocks and for the box pass. In the game an item two blocks away and a stack of three are pulled in (jjm5, build 3). LEFT: 'an item five blocks away ...' passed in jjm1 and failed in jjm5, where the item was no longer in the world: it is summoned off the plot's floor. Follow_up in openblocks-vacuumhopper-block. CORE-NEEDS: none.

### 2026-12-30T21:21:47Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. Pull of items and XP orbs, full hopper, output into neighbours played in jl1 and jl2; code compared with TileEntityVacuumHopper. The cannon's falling item is openblocks-hopper-catches-flying.
