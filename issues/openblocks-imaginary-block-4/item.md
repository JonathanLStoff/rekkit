---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-block-entity
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-imaginary-block-3', '@openblocks-imaginary-who', '@openblocks-imaginary-modes', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary block entity: state, saving and sending

The block entity: fields Color (crayon only), IsInverted, Type (0 block, 1 panel, 2 stairs), PanelHeight, LowerPanelHeight, UpperPanelHeight, Orientation (ForgeDirection ordinal). Save and load the same names. Load clamps bad data: an unknown Type reads as block; a missing Color is a pencil; no crash. Send the state to clients with the chunk and on every change (block_entity_update_tag, block_entity_sync); clients merge it (block_entity_data_received). Ownership: block_entity_on_load applies the clamps on both sides. The visibility fade is client only, never saved. Done: a block saved, reloaded and sent gives the same shape and colour in the game; a bad Type or Color loads without crash.

Size: ~100k tokens.
Covers: imaginary_block_entity
Read first: spec imaginary_block_entity, imaginary_visibility_rule, imaginary
Java: TileEntityImaginary#readFromNBT
Files: mods/openblocks/src/imaginary/block_entity.rs, mods/openblocks/hooks/src/imaginary/block_entity.rs

## Comments

### 2026-12-30T12:07:20Z · @domain-builder

[domain-builder] done: Block and block entity of the imaginary block: colour, inversion and shape saved, sent to the client and kept over a reload; its place and break sounds.
Files: mods/openblocks/src/imaginary/block_entity.rs, mods/openblocks/hooks/src/imaginary/block_entity.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test imaginary: pass; clippy: my files clean. In the game, img3 and img4: colour stored, reload keeps it, no drop when broken: passed; the reload of an inverted panel passed in img5 with corrected positions. Orientation and the original's field names are kept. The crayon sound is played on placing and breaking, the step stays cloth, as BlockImaginary's func_150495_a and func_150496_b (their meaning is from memory: no line in names.md). A bad saved value is clamped, where the original crashed. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:21Z · @conductor

Block and block entity of the imaginary block: colour, inversion and shape saved, sent to the client and kept over a reload; its place and break sounds.
