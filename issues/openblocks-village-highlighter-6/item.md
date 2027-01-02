---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: village_highlighter in the pickaxe tag

data/minecraft/tags/block/mineable/pickaxe.json has no openblocks:village_highlighter, and the block needs its tool (Material.rock), so a pickaxe breaks it without a drop. Not my file: add the line.

## Resolution

### 2026-12-30T05:20:22Z · @conductor

Checked: the block is in the pickaxe tag.
