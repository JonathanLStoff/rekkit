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

# thaumrust_3: burial mound and hilltop stones chests miss the Thaumcraft dungeon loot

content-author: loot_table/chests/burial_mound.json and hilltop_stones.json nest minecraft:chests/simple_dungeon, and loot modifiers do not run on nested tables, so these chests never hold the items Config#initLoot:2788-2810 adds to dungeon loot. If the original fills them from the dungeon chest list (check its Java), add a pool with the entry {type: minecraft:loot_table, value: thaumrust_3:inject/dungeon} and the same rolls as the nested simple_dungeon pool. Not changed here: another ticket's files.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-content-loose-4.
