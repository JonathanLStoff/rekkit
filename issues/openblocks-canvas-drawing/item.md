---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-canvas-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-canvas-block', '@openblocks-canvas-glass']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Canvas: drawing (per-side base face, layer quads, rotation)

Build src/paint/canvas_draw.rs and hooks/src/paint/canvas_draw.rs. Each face of the canvas cube: the base texture from the painted block's texture for that side (register_face_sprite_pickers, client), or the canvas texture with no painted block, with the side's base colour as multiplier; then one overlay quad per layer on that side (BlockEntityDrawContext::quad) in the layer's colour (white for a cover), its stencil texture (stencil_<name> for a colour-less cover, stencilcover_<name> otherwise) and its rotation (0 to 3, with 2 and 3 swapped as the original renderer does). Faces drawn one side at a time. No shared mutable state on the block: all render inputs are passed per call. Done: the levels 1 and 3 scenarios of canvas that need the draw pass pass; contract-check clean for canvas.

Size: ~60k tokens.
Covers: canvas
Read first: spec canvas, Hooks
Java: BlockCanvasRenderer, TileEntityCanvas#getBaseTexture, TileEntityCanvas#getLayersForSide, TileEntityCanvas#getColorForRender, TileEntityCanvas#getTextureForRender
Files: mods/openblocks/src/paint/canvas_draw.rs, mods/openblocks/hooks/src/paint/canvas_draw.rs

## Comments

### 2026-12-30T12:07:03Z · @domain-builder

[domain-builder] done: Each side shows the covered block in its colour with the layers on top, all in the terrain's mesh; nothing is made again before a canvas changes.
Files: mods/openblocks/src/paint/canvas_draw.rs, mods/openblocks/hooks/src/paint/canvas_draw.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. The covered block's sprites come from a face sprite picker, the colour from a block tint per side, the layers from add_section_geometry; what clients need is kept by section and dropped when the chunk or the world goes. No block entity is drawn per frame. Pictures looked at: a plain canvas and one with six colours (tt3), a wall of eight blocks before, after and from behind (tt15: the unpainted sides still show the block), stencils in four turns on top, north, south and west and the same after a chunk reload (tt15), canvases across section borders in x, z and y (tt3). A PERSON MAY JUDGE: a layer has one light for its whole side and no soft shadow in corners, which the side below it has (the hook takes one colour and light per quad). The second half needs nothing here: all 30 stencil sprites are known. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:03Z · @conductor

Each side shows the covered block in its colour with the layers on top, all in the terrain's mesh; nothing is made again before a canvas changes.
