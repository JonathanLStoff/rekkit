---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-canvasglass
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-canvas-block', '@openblocks-canvas-glass']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Canvas glass: glass block rules, hidden from the creative tab

Build src/paint/canvas_glass.rs: the glass block on the canvas's block entity and rules: glass material and sound, not opaque, a side is not drawn against the same block or vanilla glass, no creative entry and no NEI entry (the creative tab is base's: say so in your notes). Made only by replacing a glass block (the canvas's replace). Done: contract-check clean for canvasglass; its levels 1 and 3 scenarios pass.

Size: ~15k tokens.
Covers: canvasglass
Read first: spec canvasglass
Java: BlockCanvasGlass
Files: mods/openblocks/src/paint/canvas_glass.rs

## Comments

### 2026-12-30T12:07:06Z · @domain-builder

[domain-builder] partial: Glass becomes a glass canvas, looks through, and hides its sides towards glass; one contract scenario waits for the stencil item.
Files: mods/openblocks/src/paint/canvas_glass.rs, mods/openblocks/hooks/src/paint/canvas_draw.rs, mods/openblocks/hooks/src/paint/canvas.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. Contract canvasglass.json: 3 of 4 played (tt6), 2 passed; 1 failed because the player picks the stencil up before the count, corrected it passes (tt10, tt17). 1 not played: uses the stencil item. Pictures (tt3): glass canvases beside each other, beside glass and beside a canvas, in several colours. DEFERRED: that scenario (follow_up under openblocks-canvas-block).

### 2026-12-30T12:07:06Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Built; its scenarios pass, also with the stencil.
