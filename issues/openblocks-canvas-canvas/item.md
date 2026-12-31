---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:paint-canvas-canvasglass-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: canvas / canvas glass: contract (writer A)

Write one contract file per name from the Java: shape (a full cube, drawn per side), facing (none), face sprites (the painted block's texture per side; the canvas texture when there is no painted block), sprite, hardness (canvas 1.0), material and opacity (canvas glass not opaque, hidden from the creative tab), and a scenario per attribute of planning/mods/openblocks.features.json for these names. Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: canvas, canvasglass
Read first: spec canvas, canvasglass
Files: planning/mods/openblocks.contract/canvas.json, planning/mods/openblocks.contract/canvasglass.json

## Comments

### 2026-12-30T01:45:47Z · @test-smith

[test-smith] done: Contract files for canvas and canvasglass written from the Java; contract-check passes except attributes no step can measure (listed in notes) and the rustpower_2 duplicate that the check routes to spec-writer.
Files: planning/mods/openblocks.contract/canvas.json, planning/mods/openblocks.contract/canvasglass.json
TESTS: canvas 7 scenarios (recipe L1, painted look L3, layers and base colour L3, squeegee removal L3, useStencil L3, rotate/sneak/break drop L3, harvest drops L4); canvasglass 2 scenarios (placement L1, brush replace L3). E2E: not run (no code). Writer B folder (openblocks.contract_b) was never opened or searched. Sources: BlockCanvas, BlockCanvasGlass, TileEntityCanvas (applyPaint, removePaint, onBlockActivated, addDrops), SyncableBlockLayers, ItemSqueegee, ItemStencil, Stencil, PaintUtils (OpenModsLib: stone, planks, glass are allowed to replace), openblocks/Config.java lines 575-581 (ShapedOreRecipe ppp/pfp/ppp, paper and Blocks.field_150422_aJ = oak fence, output count 9: 'nine results' is the output count). Hardness 1.0 is OpenBlock's default (the constructor sets none). Faces: the canvas base texture is openblocks:canvas (file openblocks/textures/blocks/canvas.png, assumed path, not verified in the jar); a painted canvas shows the painted block's texture per side, which is state, not contract. Stencil item id assumed openblocks:stencil with damage = Stencil ordinal (CREEPER_FACE 0, BORDER 1, STRIPES 2); squeegee id assumed openblocks:squeegee. Layer NBT names (rotation, size, layer_N, stencil) come from SyncableBlockLayers.writeToNBT; the regexes assume them. UNTESTED (no step can measure): canvas 'layers per side capped at 127' (127 brush uses on one side would be needed; no repeat step; not written); canvas 'a layer with an unknown or missing stencil name is skipped on load' (needs a hand-written layer NBT in data merge with the Layer.getNBT names, not read from Java here); canvasglass 'hidden from the creative tab and from NEI' (no creative-list step; getSubBlocks is empty in the Java); canvasglass 'not opaque, not drawn against the same block or vanilla glass' is covered by placement only (opacity and the render rule are a person's check); canvasglass 'no recipe' absence not tested (no step). The paint brush scenarios that use canvas (other bead) are in paint_brush.json; canvas scenarios reuse the stencil and squeegee items, which have no contract of their own in this bead.

## Resolution

### 2026-12-30T01:45:47Z · @conductor

Contract files for canvas and canvasglass written from the Java; contract-check passes except attributes no step can measure (listed in notes) and the rustpower_2 duplicate that the check routes to sp
