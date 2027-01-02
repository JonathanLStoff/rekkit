---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: a click with /dev/null where its block cannot go may have to open the screen

Unsure. ItemDevNull#func_77648_a (85-102) returns what the block item's own use returns, which can be false; ours always ends the click. Not looked into.

## Resolution

### 2026-12-31T09:41:05Z · @conductor

Settled in 2c83a0710. ItemDevNull#onItemUseFirst already ends the click where the block has no room (read by the lead), so only a player who may not build gets the screen; played so (fx9c, 4 of 4).
