---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: add the 16 warded stones to minecraft:mineable/pickaxe

content/data/minecraft/tags/block/mineable/pickaxe.json (a shared file) lists warded_glass but no warded stone. BlockWarded is material rock (BlockWarded:13) and the block data has requires_tool true, so with allow_warded_stone off a pickaxe would not count as the right tool.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-content-loose-5.
