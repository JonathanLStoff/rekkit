---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks guide: setSize checks negY/negZ for PosY/PosZ

TileEntityGuide.setSize Preconditions use size.negY and size.negZ for the positive values.

## Resolution

### 2026-12-30T13:29:27Z · @conductor

The port has its own size check; the swapped names in the Java's preconditions change nothing a player sees.
