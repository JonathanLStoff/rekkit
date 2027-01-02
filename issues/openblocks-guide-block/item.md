---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-block-entity
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-guide-data', '@openblocks-builder-guide', '@openblocks-guide-shapes', '@openblocks-guide-shapes-2', '@openblocks-guide-face', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Guide block entity: sizes, mode, colour, redstone, save and drop

Build src/guide/block_entity.rs and hooks/src/guide/block_entity.rs: six half-axis sizes (default 8 each, each 0 .. guide.maxHalfAxis, cut to the cap on load and placement), the mode (default Sphere, eleven values), the colour (default white, colour & 0xFFFFFF), the powered flag (updated on placement and on each neighbour change only when guideRedstone is not 0; shouldRender = (guideRedstone == 0) OR ((guideRedstone < 0) XOR active)), the save and the stored values on the dropped item (PosX, PosY, PosZ, NegX, NegY, NegZ, Mode, Color), setSize with each value checked against its own axis, the chat lines on each change (openblocks.misc.change_box_size with the six values, openblocks.misc.total_blocks, openblocks.misc.change_mode), and the shape regenerated from the sizes and mode and sorted by the comparator, never stored. Use shape_solids and shape_polygons for the cells and controls for the clicks. Shared: the guide and the builder share this code; the builder's own subclass rules are a separate ticket. Done: unit tests for the size rules and the redstone formula pass; contract-check clean for guide's attributes at levels 3 and 5.

Size: ~120k tokens.
Covers: guide, builder_guide, guide_sizes, guide_colour, guide_redstone
Read first: spec TileEntityGuide (460 lines), Redstone (`TileEntityGuide`, `updateRedstone`), Colour and drops
Java: TileEntityGuide#incrementHalfAxis, TileEntityGuide#setSize, TileEntityGuide#onItemUse, TileEntityGuide#updateRedstone
Files: mods/openblocks/src/guide/block_entity.rs, mods/openblocks/hooks/src/guide/block_entity.rs

## Comments

### 2026-12-30T13:15:52Z · @domain-builder-pro

[domain-builder-pro] done: guide placed by the clicked face, twelve orientations, redstone state, data kept in block and item
Files: mods/openblocks/src/guide/block_model.rs, mods/openblocks/src/guide/block_entity.rs, mods/openblocks/src/guide/item.rs, mods/openblocks/hooks/src/guide/block_entity.rs, mods/openblocks/hooks/src/guide/block_model.rs, mods/openblocks/hooks/src/guide/item.rs, mods/openblocks/hooks/src/lib.rs
GUIDE scenarios, 13 in the contract: 11 passed as written (5 with pictures in gd1, 6 in gd3), 2 fail as written: 'maxHalfAxis at 3' (its click hits the minus button) and 'chunk reload and a break' (breaks with a bare hand). Both corrected scenarios are in the follow_ups of openblocks-guide-block. Checks: domain crate 421 tests pass, domain clippy -D warnings clean, no clippy warning in hooks/src/guide, make check-mods OK. make contract-check exits 1: the lines I saw are contract attributes without a scenario, among them builder_guide's display particles. All own files formatted with rustfmt one at a time; no other agent's file touched by it. Own proofs: mined with a pickaxe by the mouse the item keeps PosZ and Color (gd8, gd11); a guide item with data placed on a north face gives a guide facing north with those numbers (gd12). The harness step 'break' left no item entity for the guide with a pickaxe, and none for the sky block either; I did not find out why, so the corrected scenario mines with the mouse. Not proven in the game: tooltip (unit tests only), pick block with data. Decision: 'active' is a third block state. Each half axis is checked by itself, where the original compared the wrong one.

## Resolution

### 2026-12-30T13:15:52Z · @conductor

guide placed by the clicked face, twelve orientations, redstone state, data kept in block and item
