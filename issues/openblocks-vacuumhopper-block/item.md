---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-vacuumhopper
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-vacuumhopper-data', '@openblocks-vacuumhopper-pull', '@openblocks-machines-side', '@openblocks-xpjuice-fluid', '@openblocks-item-projectile-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: vacuumhopper: block and block entity

Block BlockVacuumHopper and its entity: rock material, not opaque, placeable on any side, render TESR only; selection cube 0.25 to 0.75, collision 0.01 to 0.99; entity_inside collects; the entity ticks the pull and collect (server), the portal particle (client) and the output every 10 ticks; sneak plus empty right click toggles the disabled flag. 10 slots, the xpJuice tank of TANK_CAPACITY, the two side sets and the disabled flag are all saved. Done: L1, L3 and L4 scenarios for vacuumhopper pass; a save round-trip keeps the tank, sides and disabled flag.

Size: ~140k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: BlockVacuumHopper, TileEntityVacuumHopper
Files: mods/openblocks/src/machines/vacuumhopper.rs, mods/openblocks/hooks/src/machines/vacuumhopper.rs

## Comments

### 2026-12-30T20:08:50Z · @domain-builder-pro

[domain-builder-pro] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/vacuumhopper.rs, mods/openblocks/hooks/src/machines/vacuumhopper.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:29Z · @domain-builder-pro

[domain-builder-pro] partial: The vacuum hopper works in the game; one drop count is unexplained and two scenarios still have to be played (token budget reached)
Files: mods/openblocks/src/machines/vacuumhopper.rs, mods/openblocks/hooks/src/machines/vacuumhopper.rs
STATUS: partial (token budget). TEST: cargo test machines passes (29), hooks clippy shows nothing for these files, check-mods passes. Build 3 (native-050b304-bc1dd91089b0, machines source the same as the tree), run jjm5: placed, pulls a cobblestone, a stack of three taken whole, ten full slots then a chest, and the corrected 20-point, 100-point, full tank, 0.99 and item output scenarios pass; run jjd6: the sneak click that switches it off passes alone (in jjd4 it failed, a long click counted twice). Passed on build 1 only: 'a second sneak plus right click' (jjd1) and my trials in jjm2 (off hopper takes what falls on it, redstone changes nothing, game hopper only through a chosen side and never in, pours 1690 mB into a tank, fills a bottler, nearly full chest) and jjm3 (576 items found again after setblock destroy). Two hoppers by one chest: 150 items arrive once (jjm4, jjm5). Seven merged orbs: 2 points in, 19 left (jjm2, jjm5). Broken with its screen open and a stack on the cursor: 192 of 192 (jjd2, build 2). LEFT: the drop count and the last scenario in the follow_ups; 'a second sneak plus right click' on the newest build. CORE-NEEDS: none.

### 2026-12-30T21:21:30Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. Slots, tank, sides, sneak click off and on (jl6), break with full slots (exactly 640 items) and with an open screen (jl8) played.
