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

# paint_brush outline: 'breaking a block with the brush does nothing' reads as blocking

ItemPaintBrush.onBlockStartBreak returns false (Java lines 130-132). In Forge a false from onBlockStartBreak lets the normal break go on, so the brush does not stop breaking; it only adds nothing. The outline wording should say the block breaks as it would bare-handed.

## Resolution

### 2026-12-30T01:46:47Z · @conductor

Corrected: a block breaks as bare-handed.
