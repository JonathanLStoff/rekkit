---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-vacuumhopper-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-vacuumhopper-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: vacuumhopper: screen

GuiVacuumHopper: a tank bar at (140, 18), 17 by 37, and the two tabs (item outputs: chest, lightblue, six-face selector; XP outputs: XP bottle, blue, six-face selector), 40 px selectors at (15, 15); the 10 slots in a 5-wide grid at (44, 20); player inventory from y 69; 176 by 151. Done: L3 scenarios for the slots and tabs pass; the screen opens for a player and shows the tank and the side selectors.

Size: ~60k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: TileEntityVacuumHopper
Files: mods/openblocks/src/machines/vacuumhopper_gui.rs

## Comments

### 2026-12-30T20:09:09Z · @domain-builder

[domain-builder] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/vacuumhopper_gui.rs, mods/openblocks/hooks/src/machines/vacuumhopper_screen.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:51Z · @domain-builder

[domain-builder] partial: The hopper's own screen with ten slots, gauge and two tabs works; only part of it was played on the newest build (token budget reached)
Files: mods/openblocks/src/machines/vacuumhopper_gui.rs, mods/openblocks/hooks/src/machines/vacuumhopper_screen.rs
STATUS: partial (token budget). Looked at: both tabs open, valves following the chosen sides, gauge at half. Passed: sides kept after a relog and shift clicks out of both machines (jjd2, build 2), 'right click without sneaking opens ...' and the corrected gauge (jjd4, build 2), shift clicks into the hopper and back (jjd5, build 3). LEFT: the relog and gauge scenarios on build 3. CORE-NEEDS: none.

### 2026-12-30T21:21:52Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. 10 slots, tank bar, two tabs, shift clicks and a stack on the cursor played in jl3 and jl10, photo looked at.
