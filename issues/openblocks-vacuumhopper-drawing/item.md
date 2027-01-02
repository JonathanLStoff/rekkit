---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-vacuumhopper-drawing
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-vacuumhopper-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: vacuumhopper: drawing (renderer, model)

TileEntityVacuumHopperRenderer draws the body (8 by 8 by 8 cube at y 8, rotated 180 degrees about x) and six valve stacks (base plate 5 by 1 by 5; cap 3 by 3 by 3: outputBoth, outputItems or outputXP) from the side sets, live. Texture openblocks:textures/models/vacuumhopper.png, 64 by 32. Done: L3 scenario for the valves following the side settings passes.

Size: ~90k tokens.
Covers: vacuumhopper
Read first: spec vacuumhopper
Java: TileEntityVacuumHopperRenderer
Files: mods/openblocks/src/machines/vacuumhopper_render.rs

## Comments

### 2026-12-30T20:08:59Z · @domain-builder-pro

[domain-builder-pro] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/vacuumhopper_render.rs, mods/openblocks/hooks/src/machines/vacuumhopper_draw.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:41Z · @domain-builder-pro

[domain-builder-pro] partial: Body, valves and portal sparks are drawn as in the original; two statements of the contract still have no scenario (token budget reached)
Files: mods/openblocks/src/machines/vacuumhopper_render.rs, mods/openblocks/hooks/src/machines/vacuumhopper_draw.rs
STATUS: partial (token budget). TEST: unit tests pass (each valve ends at its side, each cap by what goes out). Looked at: from two sides in the world and in a slot (jjd1), in the tab (jjd1, jjd2), the sparks while it is on (jjd5, build 3; before that build they were missing because the block did not ask for client ticks). LEFT: the follow_up; the picture of the hopper switched off was compared by the harness in jjd5 but not looked at. CORE-NEEDS: none.

### 2026-12-30T21:21:41Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. Hopper, valves by side and the item in slots looked at in photos of jl3 and jl4; portal sparks played in jl3.
