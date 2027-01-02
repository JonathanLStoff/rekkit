---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-projector-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-projector-half', '@openblocks-projector-hologram', '@openblocks-asset-map']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Projector screen: slot, two rotate buttons, the map view with the height marker

The screen over its own texture openblocks:textures/gui/projector.png (176 x 234, Page from rekkit_hooks): the player inventory at (8,152), the one restricted slot at (79,130) (a height map or an empty map), the left button (7,130) calls rotate(-1) and the right one (152,130) calls rotate(+1), each 13 x 13 and the right one mirrored. The view: 160 x 138 at (left+8, top+8), black, the hologram drawn at centre (left+88, top+77) with 90 px per block; the trackball starts from the player's yaw and on a middle press; the wheel changes the height marker by 1/1000 per unit within -5.0 to 10.0 (start 2.0); five green guides at 0 to 4 and a red one at the marker. Done: the slot and buttons work in the game, and the view shows the hologram.

Size: ~120k tokens.
Covers: projector_screen
Read first: spec projector (screen): `GuiProjector` and `ContainerProjector`
Java: GuiProjector, ContainerProjector
Files: mods/openblocks/src/maps/projector_screen.rs, mods/openblocks/hooks/src/maps/projector_screen.rs

## Comments

### 2026-12-30T23:52:43Z · @domain-builder-pro

[domain-builder-pro] partial: The map in its view, drag, wheel, middle click and outlines are written; unit tests and hooks check pass; not yet played in the game.
Files: mods/openblocks/src/maps/projector_screen.rs, mods/openblocks/hooks/src/maps/projector_screen.rs, mods/openblocks/hooks/src/lib.rs
Interim report: the first build is running, no scenario of this bead has been played yet, so nothing is proven in the game. Trials: planning/mods/openblocks.contract/zz_proj.json, made by target/fleet/scratch/openblocks-projector-model/t1.py.

### 2026-12-31T00:39:11Z · @domain-builder-pro

[domain-builder-pro] partial: The screen shows the turning map, and its two scenarios passed in the game on build 2 (run pj9); the contract's own scenarios were played on the final build, but the budget ended before I could read their results.
Files: mods/openblocks/src/maps/projector_screen.rs, mods/openblocks/hooks/src/maps/projector_screen.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_proj.json
PASSED (seen), run pj9 on build 2: 'ee in the screen the map is seen, turned, set back, and stays in its view', 'ee the screen's button and slot work with a stack on the cursor'. Looked at in pj3: the view after opening, two drags, the wheel, the middle button, from below, a stack on the cursor, and guiScale 2 in a 1920 x 1080 window.
NOT DONE: a really small window was not tried, only another GUI scale.
LEFT: read target/fleet/scratch/openblocks-projector-model/pj11.txt (these two on the final build), pj12.txt (the contract's projector scenarios with clicks) and pj13.txt (those without a window). I have not seen the contract's projector scenarios pass with this code.
The map is turned with the RIGHT mouse button, as in the original (TrackballWrapper(1, 150)).
DIFFERENCES: outlines behind water show dimly through it (the original hides them); the lines are 1.25 window pixels wide.

### 2026-12-31T00:39:11Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T00:39:35Z · @conductor

Committed 305caa9f0. Two scenarios in pj11 and the contract's six with clicks in pj12 passed on the final build; compared with GuiProjector and Trackball.
