---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-layers
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Paint layers, stencil patterns and colour table: pure Rust with unit tests

Pure Rust, no engine types, no hooks. layers.rs: the Stencil enum (15 patterns, names as in the spec, ordinal = damage, out of range is an error); the Layer (colour, rotation 0 to 3 wrapping at 4, optional stencil, cover flag) and the per-side ordered list with the operations of the spec (set top colour, set or push top stencil, move the cover to a new top layer keeping the old top's colour and the new top's rotation, remove cover, rotate cover, clear, is_empty, top stencil). Save as the spec's stream format and NBT format; load skips a layer whose stencil name is unknown or missing and keeps the rest; a stencil byte of -1 gives a layer with no stencil. The cap: a side holds at most 127 layers; an add that would exceed it is refused and changes nothing. colours.rs: the 16 colours in ordinal order with the rgb values of the spec table, vanilla dye id (ordinal) and vanilla block id (~ordinal & 15), the ore name per colour, and nearest colour (squared distance under 3 * 16 * 16, else none). Unit tests for every operation, for the save and load round trip, for the 127 cap, for the unknown-name skip and for nearest colour. Done: the unit tests pass; the canvas's and the brush's levels 3 scenarios can run on these functions.

Size: ~60k tokens.
Covers: canvas_layers, colour_table
Read first: spec Paint layers, Stencil patterns, Colours, Hazards
Java: SyncableBlockLayers#writeToStream, SyncableBlockLayers#readFromStream, SyncableBlockLayers#writeToNBT, SyncableBlockLayers#readFromNBT
Files: mods/openblocks/src/paint/layers.rs, mods/openblocks/src/paint/colours.rs

## Comments

### 2026-12-30T12:08:07Z · @domain-builder

[domain-builder] done: Layers of a canvas side, the 15 stencil patterns and the 16 dye colours as pure rules with tests.
Files: mods/openblocks/src/paint/layers.rs, mods/openblocks/src/paint/colours.rs, mods/openblocks/src/paint/mod.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. 16 of the tests are these two files': 127 layers and no more (a refused layer changes nothing), an unknown pattern, painting through a stencil, laying, replacing, turning, taking off, the byte form, nearest colour within 768. For the second half: ox::paint::layers::{Stencil, Layer, Layers, Laid}, ox::paint::colours::{Colour, hex}, ox::paint::Side. A layer with no pattern (only the byte form can carry one; the port sends saved data) is drawn as nothing; the original draws the block's own texture again over the layers below. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-30T12:08:08Z · @conductor

Layers of a canvas side, the 15 stencil patterns and the 16 dye colours as pure rules with tests.
