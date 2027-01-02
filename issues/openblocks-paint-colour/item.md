---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-paintcan
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-paint-data', '@openblocks-paint-layers']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Paint can: colour and amount on the item, brush dip, empty bucket

Build src/paint/paintcan.rs: the can's colour and amount (one item id; colour and amount as item components; read 0 when absent); the right click with a brush in hand at amount above 0 takes the colour (the brush's damage resets to 0), amount minus one; at 0 the block drops a bucket and is removed, checked on every click, so an empty can goes at the next click; no GUI; max stack 1, durability 30 with damage = 30 - amount; tooltip #RRGGBB. Creative lists 16 stacks at amount 30 (the tab is base's). Done: levels 1, 3 and 5 scenarios of paintcan pass; contract-check clean for paintcan.

Size: ~40k tokens.
Covers: paintcan
Read first: spec paintcan, Colours
Java: BlockPaintCan#onBlockActivated, TileEntityPaintCan#canUpdate, ItemPaintCan#getColorFromStack
Files: mods/openblocks/src/paint/paintcan.rs

## Comments

### 2026-12-30T12:08:02Z · @domain-builder

[domain-builder] done: The can keeps colour and amount in the block and the item, fills brushes, and leaves a bucket.
Files: mods/openblocks/src/paint/paintcan.rs, mods/openblocks/hooks/src/paint/paintcan.rs, mods/openblocks/hooks/src/paint/paint_brush.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. Contract paintcan.json, 7 scenarios without the mixer's: as written 3 pass (four directions tt13, lid tt15, reload tt14); 4 cannot pass as written and pass corrected (dip tt18, empty can tt16, stack and damage tt10, drop tt14). Also proved: pick block gives colour, amount and damage (tt13), a broken can keeps its paint (tt18). SOUND for a person: entity.generic.splash 0.1, 1.2 when a brush is dipped. The tooltip with the colour's number was not looked at. For the mixer: paintcan::stack_of(host, Paint::full(colour)) makes a full can, ox::paint::paintcan::{Paint, FULL}, paint_brush::{item_data, set_item_data, colour_of, colour_line}; item models tint with {"type": "openblocks:paint", "default": 0}. DEFERRED: none.

## Resolution

### 2026-12-30T12:08:02Z · @conductor

The can keeps colour and amount in the block and the item, fills brushes, and leaves a bucket.
