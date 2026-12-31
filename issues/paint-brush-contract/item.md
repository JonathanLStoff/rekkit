---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# paint_brush: contract-check flags a duplicate id with rustpower_2

make contract-check reports '[duplicate -> spec-writer] rustpower_2 already ports paint_brush'. The OpenBlocks item is its own ItemPaintBrush (openblocks:paint_brush, colour in NBT, 24 uses). I added not_shared with that reason in paint_brush.json; the outline owner should confirm the two are different things or rename one.

## Resolution

### 2026-12-30T01:46:47Z · @conductor

Decided: not shared; both files say so.
