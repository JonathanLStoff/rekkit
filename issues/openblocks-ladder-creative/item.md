---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks: ladder creative tab is not observable by a step

BlockLadder calls setCreativeTab(OpenBlocks.tabOpenBlocks). The scenario covers placement only; the tab needs a ctl or creative-menu check.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

The live harness checks every item in the mod's creative tab by itself (stage for tabs), no scenario needed.
