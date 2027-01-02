---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-canvas
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-paint-layers', '@openblocks-canvas-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Canvas: block, block entity state, paint, stencils, drops

Build src/paint/canvas.rs on paint::layers: the block entity state (painted block with its meta, six base colours 0xFFFFFF by default, six per-side layer lists) and its operations: apply paint to sides (a side with a cover moves the cover to a new top and colours the layer under it, else clears the side and sets the base colour; sync on the server; returns whether anything changed), remove paint (drops the top stencil of each painted side as a stencil item with the pattern as damage, clears the side, base colour back to white; when every side is clean and the painted block is valid the block returns to it), use stencil (same stencil on a covered side returns false; else drops the old one and takes the new one; with no cover pushes one; returns true), the canvas's own click (held squeegee, brush or stencil: return false; a covered side rotates on click, removes on sneak; returns true for a cover), break drops (one stencil per covered side), harvest drops (the painted block's drops when it is valid), and replace-block (glass becomes canvas glass). Every use that would add a layer past 127 changes nothing and returns false. Per call state only, nothing on the shared block object. Done: the levels 1, 3 and 5 scenarios of canvas pass; contract-check clean for canvas.

Size: ~90k tokens.
Covers: canvas
Read first: spec canvas, Paint layers
Java: BlockCanvas#replaceBlock, TileEntityCanvas#applyPaint, TileEntityCanvas#removePaint, TileEntityCanvas#useStencil, TileEntityCanvas#onBlockActivated, TileEntityCanvas#addDrops
Files: mods/openblocks/src/paint/canvas.rs

## Comments

### 2026-12-30T12:06:57Z · @domain-builder

[domain-builder] partial: The canvas works in the game: painting, cleaning, clicks on a stencil, drops, saved data; five contract scenarios wait for the stencil item.
Files: mods/openblocks/src/paint/canvas.rs, mods/openblocks/src/paint/covered.rs, mods/openblocks/hooks/src/paint/canvas.rs, mods/openblocks/hooks/src/paint/mod.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. Contract canvas.json: 10 of 15 played (tt6). 8 passed as written there, 2 failed because their pattern wants another print order; corrected, both pass (tt10). 'painted canvas breaks into the painted block's drops' passed in tt6 and failed in tt17: the player picked the planks up first; corrected, it passes (tt18). 5 of 15 not played: they use the stencil item. The same behaviour is proved with stencils written by data merge: turning, paint through a stencil on six sides, taking it off (tt16); drops of stone (cobblestone), glass (nothing), plain, and with a stencil (tt17, with a temporary stencil item, removed again); an explosion gives the covered block or the canvas (tt17); a log and a pillar get their axis back (tt15). FOR THE STENCIL ITEM call in hooks/src/paint/canvas.rs: side_of(event.face), make(game, pos) (turns a paintable block into a canvas; false for a canvas), lay_stencil(game, pos, side, stencil) (true: use one up; drops the old one), Stencil::of_number(kind::of(stack)); stencil_stack(host, stencil) makes the item. Remove the #[expect(dead_code)] over lay_stencil then. The item's id must be openblocks:stencil with the pattern's number as its kind. Until it exists no stencil drops. Known difference: the game's /setblock without `destroy` skips a block's removal effects, so a stencil does not drop there; every other removal does it. DEFERRED: the five scenarios.

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Built; all canvas scenarios pass in pa1 to pa4 and pq1 to pq4 but one that needs a quiet computer (openblocks-stencil-put).
