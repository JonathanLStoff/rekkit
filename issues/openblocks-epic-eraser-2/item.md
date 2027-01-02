---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-eraser
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-epic-eraser', '@openblocks-serious-glasses', '@openblocks-serious-glasses-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: epic eraser: container and recipe behaviour

eraser.rs (pure): the container step: damage + 1 while damage < 14 (none at 14); fifteen crafts in all. hooks: crafting_remainder gives the copy; the eraser's glint on; stack 1, max damage 15. Unit tests: the 15th craft consumes it. Done: unit tests pass and in the game the eraser lasts exactly 15 crafts.

Size: ~40k tokens.
Covers: epic_eraser
Read first: spec epic_eraser, epic_eraser_recipe
Java: ItemEpicEraser
Files: mods/openblocks/src/imaginary/eraser.rs, mods/openblocks/hooks/src/imaginary/eraser.rs

## Comments

### 2026-12-30T12:07:12Z · @domain-builder

[domain-builder] done: The epic eraser wears by one a craft and is used up by the fifteenth.
Files: mods/openblocks/src/imaginary/eraser.rs, mods/openblocks/hooks/src/imaginary/eraser.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test: the fifteenth craft uses it up. In the game (img12, img15): new to damage 1, 13 to 14, and at 14 it is gone. NOT PLAYED: fifteen crafts in a row with one eraser. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:12Z · @conductor

The epic eraser wears by one a craft and is used up by the fifteenth.
