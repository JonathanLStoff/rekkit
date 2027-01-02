---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-drawingtable-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-drawing-table', '@openblocks-drawing-table-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Drawing table screen: pattern buttons, preview, Draw button

Build src/paint/drawing_table_screen.rs and hooks/src/paint/drawing_table_screen.rs: the container with the slot at (80, 34) and the player inventory at the offset of the spec; the screen 176 x 172 with title openblocks.gui.drawingtable; the left and right icon buttons (47, 32 and 108, 32) stepping the pattern index over the 15 patterns, wrapping at both ends; the preview (80, 34) showing the chosen pattern's block icon, black overlay, enabled only while the slot holds an item the slot accepts (checked each tick); the Draw button (68, 57, 40 x 13) calling craft with the chosen pattern. Done: level 1 scenarios of the screen pass; the Draw button sends the chosen pattern.

Size: ~40k tokens.
Covers: drawingtable
Read first: spec drawingtable, Hooks
Java: ContainerDrawingTable#<init>, GuiDrawingTable#initGui
Files: mods/openblocks/src/paint/drawing_table_screen.rs, mods/openblocks/hooks/src/paint/drawing_table_screen.rs

## Comments

### 2026-12-30T15:05:01Z · @domain-builder

[domain-builder] done: The drawing table's screen: slot, two arrows, Draw, and the chosen pattern in black over an unprepared stencil.
Files: mods/openblocks/src/paint/drawing_table_screen.rs, mods/openblocks/src/paint/buttons.rs, mods/openblocks/hooks/src/paint/buttons.rs, mods/openblocks/hooks/src/paint/drawing_table_screen.rs, mods/openblocks/hooks/src/lib.rs
Played with a window: pdJ 'pp table screen', 'the screen opens' and 'refuses a stone in the hand' (both corrected) passed; pdI: the arrows both ways passed as written. Looked at (pdJ): creeper face, third pattern after two clicks, after Draw, empty. The arrow buttons are 20 x 20 as in the Java, not 16 x 16 as in the outline. hooks/src/lib.rs has a new forward, screen_render_foreground. Shared files were changed with the Edit tool only, own lines only. cargo test (485 passed), cargo clippy on the rules (no warning), make check-mods: pass. make hooks-cargo CMD=clippy: no error; its 4 other warnings are in files of other agents.

## Resolution

### 2026-12-30T15:05:02Z · @conductor

The drawing table's screen: slot, two arrows, Draw, and the chosen pattern in black over an unprepared stencil.
