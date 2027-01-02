---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-item-tooltip
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-guide-data', '@openblocks-builder-guide', '@openblocks-guide-block', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Guide block item: tooltip from the stored values

Build src/guide/item.rs and hooks/src/guide/item.rs: the tooltip reads the stored values from the stack (custom_data bridge): the box line (openblocks.misc.box with negX .. negZ and posX .. posZ) when all six are present, else the width and height lines; then the depth line, the colour line and the mode name. Stored values above the cap are shown cut to it. Done: unit test on the line choice passes; contract-check clean for the item's attribute at level 3.

Size: ~40k tokens.
Covers: guide_item
Read first: spec ItemGuide (both blocks' block item), guide
Java: ItemGuide#func_77624_a
Files: mods/openblocks/src/guide/item.rs, mods/openblocks/hooks/src/guide/item.rs

## Resolution

### 2026-12-30T14:09:49Z · @conductor

Tooltip built and seen in the game (qq4): size, colour as %06X, shape.
