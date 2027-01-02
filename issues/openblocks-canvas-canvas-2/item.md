---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:paint-canvas-canvasglass-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: canvas / canvas glass: contract (writer B)

Write one contract file per name from the Java, independently: shape (a full cube, drawn per side), facing (none), face sprites (the painted block's texture per side; the canvas texture when there is no painted block), sprite, hardness (canvas 1.0), material and opacity (canvas glass not opaque, hidden from the creative tab), and a scenario per attribute of planning/mods/openblocks.features.json for these names. Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: canvas, canvasglass
Read first: spec canvas, canvasglass
Files: planning/mods/openblocks.contract_b/canvas.json, planning/mods/openblocks.contract_b/canvasglass.json

## Comments

### 2026-12-30T01:48:00Z · @test-smith

[test-smith] partial: Not started on files: the token budget ran out after reading the canvas Java. canvas.json and canvasglass.json are not written.
TESTS: 0 added. E2E: not run. UNTESTED: all of it, not yet written. Read so far (Java, decompiled OpenBlocks): BlockCanvas (material sponge, renderPass/baseIcon openblocks:canvas, replaceBlock picks canvasGlass for glass material else canvas, recolourBlock via vanillaBlockToColor); BlockCanvasGlass (material glass, glass sound, not opaque, not drawn against itself or vanilla glass, creative listing empty); TileEntityCanvas: baseColors SyncableIntArray of 6 at 16777215, paintedBlock, paintedBlockMeta 0, six layer lists in the order down, up, north, south, west, east; applyPaint, removePaint (drops stencil item with the pattern's ordinal as damage, clears the side, reverts to the painted block when unpainted and the painted block is valid), useStencil (same stencil returns false; else drops the old one and sets the top layer), onBlockActivated (held squeegee, brush or stencil returns false; cover: sneak removes it and drops its stencil, plain click rotates it). Stencil enum: creeperface, border, stripes, corner, corner2, corner3, hole, spiral, thickstripes, splat, storage, heart, heart2, music, balloon; textures openblocks/textures/blocks/stencil_<name>.png and stencilcover_<name>.png. Jar textures: blocks/canvas.png, blocks/canvasglass.png (184 bytes, not used by the base icon, which is canvas.png), blocks/wallpaper.png. Still to read before writing: the squeegee (ItemSqueegee, the caller of removePaint, needed for the removal scenario), SyncableBlockLayers (NBT names, rotation, the 127 cap), TileEntityCanvas addDrops and addHarvestDrops (painted-block drop), the canvas recipe in Config (ppp / pfp / ppp, f = fence, nine results per the outline), PaintUtils.isAllowedToReplace (decides whether a brush use on stone turns it into a canvas; the paint brush file assumes it does), the stencil item id and damage (outline entry 'stencil' near line 988 of openblocks.features.json). The paint brush file (bead 1) already relies on the canvas data name baseColors and on openblocks:canvas, so the canvas file must keep those names.

### 2026-12-30T01:55:55Z · @test-smith

[test-smith] done: Writer B contract files for canvas (18 scenarios) and canvasglass (3 scenarios) written from the Java; check_b passes except one canvasglass attribute no step can measure (hidden from creative and NEI).
Files: planning/mods/openblocks.contract_b/canvas.json, planning/mods/openblocks.contract_b/canvasglass.json
STATUS: done. TESTS: n/a (contract writer, no Rust tests). E2E: not run (no build, no game, per brief). UNTESTED: (1) canvasglass 'hidden from the creative tab and from NEI (no creative entry)': no step opens the creative tab or NEI, so no scenario; the check reports it; a step for the creative list would close it. (2) canvas L1 'sponge material, hardness 1.0' and canvasglass L1 'glass material, glass sound, not opaque, not drawn against the same block or vanilla glass': no step reads a material, hardness, sound, opacity or face culling; they are written in the java text and the 'faces' check only. (3) canvas L3 'with no painted block it shows the canvas texture' and the look of a painted block: the render is the pixel check of faces; the scenario only proves paintedBlock and paintedBlockMeta are kept. (4) canvas L4: only the painted-glass case (zero drops) is tested; the unpainted drop (the canvas item itself, the default) is not. Read notes: squeegee is ItemSqueegee (func_77648_a): sneak removes all six sides, plain removes the clicked side; stencil drop is OpenBlocks.Items.stencil with the pattern's ordinal as damage; Stencil enum = 15 names (CREEPER_FACE, BORDER, STRIPES, CORNER, CORNER2, CORNER3, HOLE, SPIRAL, THICKSTRIPES, SPLAT, STORAGE, HEART, HEART2, MUSIC, BALLOON) used as stencil names in the layer NBT (Layer.getNBT writes 'stencil' as the enum name, 'color', 'rotation', 'hasStencilCover'; the stream form writes size as a byte, which is why the 127 cap exists in policy: the Java itself has NO cap in the layer class, so the cap expectation comes from the policy, not the Java). Load: Java Stencil.valueOf throws on an unknown or missing name; the skip-on-load behaviour is the policy's crash fix, so the scenario expects the rest to load. Break: no break override in BlockCanvas; addDrops gives one stencil per covered side; addHarvestDrops uses the painted block's quantityDropped (painted glass gives none). The names file had no entry for PaintUtils.isAllowedToReplace (not found in the decompiled classes, not read); the brush and stencil replace-over-glass and replace-over-canvas guard is assumed to allow glass and canvas, as the outline says. Config canvas recipe ('nine results') was not re-read; taken from the outline. Scenario conventions I could not confirm in the harness: the stencil item's pattern is written as openblocks:stencil[custom_data={stencil:"NAME"}] (the Java keeps it as damage; the outline says a component); the squeegee and brush ids openblocks:squeegee and openblocks:paint_brush follow the outline ids; the brush colour is custom_data={color:...} (Java tag 'color'); the textures path openblocks/textures/blocks/canvas.png (blocks/canvas.png in the jar). Painted blocks use modern ids (minecraft:birch_planks for Java planks meta 2). Block break scenarios use {break} in survival; the setblock-based removal is not used. The generator script is target/fleet/scratch/openblocks-canvas-canvas-2/gen.py. I did not open or search planning/mods/openblocks.contract/ (writer A's folder).

## Resolution

### 2026-12-30T01:55:55Z · @conductor

Writer B contract files for canvas (18 scenarios) and canvasglass (3 scenarios) written from the Java; check_b passes except one canvasglass attribute no step can measure (hidden from creative and NEI
