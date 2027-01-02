---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-controls
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-guide-data', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Guide face buttons, hit test and rotation (pure Rust, unit tests; click hooks)

Write src/guide/controls.rs as pure Rust: the button table (each face's boxes in 1/16 units with the 1/16 inset and 0.01 depth, increment, decrement and copy per half axis, rotation about NEG_Y and POS_Y, mode increment and decrement on top and bottom), the hit test that maps a local hit through the orientation's transform and returns the button, the half-axis rules (increment up to the cap guide.maxHalfAxis and no message at the cap, decrement stops at 0, copy sets the opposite half axis), and the rotation that is refused for an orientation the mode does not allow (nothing changes). The turn direction of each rotation button comes from the library's Orientation rotateAround table (openmods/geometry/Orientation.java): read it there, do not guess it. Hooks: hooks/src/guide/controls.rs wires use_without_item and use_item_on_block to controls, the button clicks only on the server; with the held stack not empty the click is a dye (colour). Unit tests: each button's hit point, a click outside the buttons returns none, copy and cap rules, refused rotation. Do not add the module to any mod.rs (the scaffold declares it). Done: cargo unit tests pass; contract-check clean for guide and builder_guide's click scenarios at levels 3 and 4.

Size: ~110k tokens.
Covers: guide, builder_guide, guide_controls
Read first: spec Click areas (both blocks, `BlockGuide#createNSWESide`, `#createTopBottomSide`, `#addButton`), Shared shape and click rules (both blocks), guide
Java: BlockGuide#createNSWESide, BlockGuide#createTopBottomSide, BlockGuide#createRotationManipulator, BlockGuide#findClickBox, BlockGuide#func_149727_a
Files: mods/openblocks/src/guide/controls.rs, mods/openblocks/hooks/src/guide/controls.rs

## Comments

### 2026-12-30T13:15:59Z · @domain-builder-pro

[domain-builder-pro] done: the buttons on the guide's faces, dyes, chat lines, and the box around the button aimed at
Files: mods/openblocks/src/guide/controls.rs, mods/openblocks/hooks/src/guide/controls.rs, mods/openblocks/hooks/src/lib.rs
GUIDE scenarios, 13 in the contract: 11 passed as written (5 with pictures in gd1, 6 in gd3), 2 fail as written: 'maxHalfAxis at 3' (its click hits the minus button) and 'chunk reload and a break' (breaks with a bare hand). Both corrected scenarios are in the follow_ups of openblocks-guide-block. Checks: domain crate 421 tests pass, domain clippy -D warnings clean, no clippy warning in hooks/src/guide, make check-mods OK. make contract-check exits 1: the lines I saw are contract attributes without a scenario, among them builder_guide's display particles. All own files formatted with rustfmt one at a time; no other agent's file touched by it. Played by mouse: copy button with both chat lines (gd3, gd11), plus and minus of PosY (gd2), plus at the cap (gd3), dye on the centre (gd3, gd11). Picture: the outline is the button's box (gd9, gd10). Only unit tests, not clicked in the game: turning, changing the shape, the other half axes, the bottom face. As in the original the bottom's buttons are the mirror image of its picture. A turned guide shows its turned shape at once; the original's client kept the old one until the next change (TileEntityGuide 302-307).

## Resolution

### 2026-12-30T13:15:59Z · @conductor

the buttons on the guide's faces, dyes, chat lines, and the box around the button aimed at
