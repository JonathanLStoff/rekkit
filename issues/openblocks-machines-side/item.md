---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-sides
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: machines: side settings (SideConfig)

Use rekkit_core's side configuration: SideConfig with SideMode (crates/rekkit_core/src/lib.rs), one per side set; do not write a new one. Provide the helpers the four machines need: a six-face toggle as the GUI's side selector does it, and the pick of one neighbour from the faces that are set, shuffled. Used by vacuumhopper (item and XP sets), xpbottler (glass, bottles, XP), autoanvil (tool, modifier, output, XP) and autoenchantmenttable (input, output, XP); sprinkler has none. The starting value of each set is SideConfig's default until the block entity ticket reads the Java constructor. Done: unit tests for the toggle and the shuffled pick pass.

Size: ~60k tokens.
Covers: vacuumhopper, xpbottler, autoanvil, autoenchantmenttable
Read first: spec vacuumhopper, xpbottler, autoanvil, autoenchantmenttable
Files: mods/openblocks/src/machines/sides.rs

## Comments

### 2026-12-30T20:08:29Z · @domain-builder

[domain-builder] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/mod.rs, mods/openblocks/src/machines/sides.rs, mods/openblocks/src/machines/trackball.rs, mods/openblocks/src/machines/tabs.rs, mods/openblocks/hooks/src/machines/mod.rs, mods/openblocks/hooks/src/machines/sides.rs, mods/openblocks/hooks/src/machines/tabs.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:24Z · @domain-builder

[domain-builder] partial: The parts all five machines share are written and used by the first two; the middle button and a clean-up are left (token budget reached)
Files: mods/openblocks/src/machines/mod.rs, mods/openblocks/src/machines/sides.rs, mods/openblocks/src/machines/trackball.rs, mods/openblocks/src/machines/tabs.rs, mods/openblocks/hooks/src/machines/mod.rs, mods/openblocks/hooks/src/machines/sides.rs, mods/openblocks/hooks/src/machines/tabs.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial (token budget). TEST: cargo test machines passes (29: toggle, shuffled pick, trackball, tabs). In the game: sides and flags chosen in the tabs, kept after a relog (jjd2, build 2); the right button turns the cube (jjd5, build 3, picture looked at). For the next agent: hooks sides.rs has read/write of side sets, flags and tank, Sided (sides for hoppers, droppers and pipes), put_out, put_out_of, take_one, drink, pour, change; hooks tabs.rs has Shown + draw, draw_gauge, draw_arrow, press, data_at, facing_at. In lib.rs only three forwards to machines::tabs are mine. LEFT: the follow_ups. CORE-NEEDS: none.

### 2026-12-30T21:21:25Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:26Z · @conductor

Commit 7c26c0e0d. Read against GenericTank/SideSelector use in both machines; tabs, side selection and auto extract played in jl3 (screens of bottler and hopper, kept after a relog) and sided access in jl1.
