---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-xpbottler-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-xpbottler-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpbottler: screen

GuiXPBottler: slot 0 at (48, 30) restricted to glass bottles, slot 1 at (110, 30) restricted; a tank bar at (140, 18), 17 by 37; the progress bar at (72, 33) for 40 ticks; three tabs (glass bottle blue, XP bottle lightblue, bucket green) with the six-face selectors; player inventory from y 69; 176 by 151. Done: L3 scenarios for the slots and tabs pass; the screen opens for a player and shows the tank and the side selectors.

Size: ~60k tokens.
Covers: xpbottler
Read first: spec xpbottler
Java: TileEntityXPBottler
Files: mods/openblocks/src/machines/xpbottler_gui.rs

## Comments

### 2026-12-30T20:09:21Z · @domain-builder

[domain-builder] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/xpbottler_gui.rs, mods/openblocks/hooks/src/machines/xpbottler_screen.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:22:09Z · @domain-builder

[domain-builder] partial: The bottler's own screen with its three tabs, gauge and arrow works; not played on the newest build (token budget reached)
Files: mods/openblocks/src/machines/xpbottler_gui.rs, mods/openblocks/hooks/src/machines/xpbottler_screen.rs
STATUS: partial (token budget). Looked at: the plain screen, tabs 1 and 3 open, the full gauge, the arrow under way. Passed on build 2: sides and flags kept after a relog (jjd2), corrected gauge and progress scenarios, a stack on the cursor stays there when a tab is pressed (jjd3), 'input takes only glass bottles' (jjd4). LEFT: one run of these on build 3, which changed only the hopper's client tick; a look at tab 2's picture. CORE-NEEDS: none.

### 2026-12-30T21:22:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:26Z · @conductor

Commit 7c26c0e0d. Slots, tank bar, progress bar, tabs and shift clicks played in jl3, photo looked at.
