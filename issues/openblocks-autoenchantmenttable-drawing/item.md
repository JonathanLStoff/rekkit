---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoenchantmenttable-drawing
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-autoenchantmenttable-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoenchantmenttable: drawing (book)

TileEntityAutoEnchantmentTableRenderer draws the vanilla enchanting book (enchanting_table_book.png, ModelBook) above the table at (x + 0.5, y + 0.75, z + 0.5), bobbing with the tick count and turned and spread by the entity's book rotation. Done: L3 scenario for the book position and turn passes.

Size: ~90k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: TileEntityAutoEnchantmentTableRenderer
Files: mods/openblocks/src/machines/autoenchantmenttable_render.rs

## Comments

### 2026-12-30T23:52:28Z · @domain-builder-pro

[domain-builder-pro] done: The floating book in the world and in the side selector, and the letters from the shelves.
Files: mods/openblocks/src/machines/autoenchantmenttable_render.rs, mods/openblocks/hooks/src/machines/autoenchantmenttable_draw.rs
Runs: aeu1, aeu2, aed1 on build 1 (native-050b304-e521a70ecb5d); aed2, aed3, aed4, aed5, aeu3 on build 2 (native-050b304-cbbfb998f36e). My last sources are those of build 2. Build 1 did not draw the book in the world (sprite name with minecraft: is not known there); mended in build 2. Passed: book opens and shuts (aed5), two sides beside the game's own table (aed2), letters (aeu3). Pictures looked at.

## Resolution

### 2026-12-30T23:52:28Z · @conductor

The floating book in the world and in the side selector, and the letters from the shelves.
