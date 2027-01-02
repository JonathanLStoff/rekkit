---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 contract wizard_tower: '32 copies of the chest ..' counts the chests right after the clone

The count read 16 chests of 32, but the next command, fill .. destroy, filled 32 blocks, and all nine loot kinds were then seen with no foreign loot. Probably the reading did not have the last clone yet: a wait before expect_blocks should do (not tried).
