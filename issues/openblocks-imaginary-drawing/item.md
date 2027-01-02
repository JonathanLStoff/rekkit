---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-drawing
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-imaginary-block-4', '@openblocks-imaginary-block-3', '@openblocks-imaginary-who', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: drawing and fade

fade.rs (pure): visibility moves towards 1 or 0 at 0.45 a second (0.0075 a frame at 60 frames), clamped 0 to 1, independent of the frame rate; unit tests for both directions and the clamp. draw.rs: block_entity_submit draws block = six quads inset 0.001, panel and half panel = a horizontal quad at the height, stairs = two half quads rotated by facing and drawn at lower and upper height; alpha 255 * visibility; pencil white, crayon from Color; translucent pass only, lighting off, cull off, alpha test 0.1. The visibility map is client only, keyed by position, dropped when the block goes or the level unloads. Done: unit tests pass for fade.rs; in the game the blocks fade in and out over 0.45 seconds at any frame rate.

Size: ~100k tokens.
Covers: imaginary_fade
Read first: spec imaginary_fade, imaginary_block_entity
Java: TileEntityImaginaryRenderer
Files: mods/openblocks/src/imaginary/fade.rs, mods/openblocks/hooks/src/imaginary/draw.rs

## Comments

### 2026-12-30T12:07:26Z · @domain-builder

[domain-builder] done: The imaginary blocks are drawn by code: each shape, tinted by the crayon, inverted textures, fading in and out with the glasses.
Files: mods/openblocks/src/imaginary/fade.rs, mods/openblocks/src/imaginary/colours.rs, mods/openblocks/hooks/src/imaginary/draw.rs, mods/openblocks/hooks/src/imaginary/block_entity.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test: pass. PICTURES looked at, run img2, the same twelve blocks with no glasses, pencil, red crayon, blue crayon, technicolor and serious glasses: each shows what the table says (no glasses: only the inverted blocks, the inverted pencil among them; pencil glasses show the plain pencils and hide the inverted one, measured in the pictures; the red and blue glasses their own colour; technicolor and serious all). The right shapes, tints and thin panels are there. The pencil lines on dark stone are very faint: the original texture has alpha 31 of 255; I made them out only in a difference picture. The ticket's 0.45 seconds is wrong: the original adds 0.0075 a frame, that is 0.45 a second at 60 frames, about 2.2 seconds in all; I use the time, not the frame rate. A PERSON: the look of the fade while it moves (only its ends were photographed), and stairs beside the original's. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:28Z · @conductor

The imaginary blocks are drawn by code: each shape, tinted by the crayon, inverted textures, fading in and out with the glasses.
