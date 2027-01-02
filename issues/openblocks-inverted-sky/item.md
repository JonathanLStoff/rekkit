---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# openblocks: an inverted sky block from crafting is not the same stack as one from the creative tab

Seen in gta9: the recipe gives inverted: 1 (int); the tab writes small numbers as bytes (seen for the maps). Write true instead of 1 in recipe/sky_inverted.json, and in loot_table/blocks/sky.json after a test there; Tag::Byte in clone_item_stack of hooks/src/decor/sky.rs; the scenarios with {inverted:1} need 1b.

## Resolution

### 2026-12-31T09:04:34Z · @conductor

Repaired in 80b451427. Played: crafted, broken and given ones are one stack (fx8e), and the one of the creative tab too (fx8g).
