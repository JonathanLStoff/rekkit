---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# content-gen: do not write an item, drop or creative tab entry for a block with no item

For empty_space it wrote items/empty_space.json, a loot table dropping itself and a creative tab with it as icon and entry. Running it again for empty_space will likely bring the deleted item model and tab entry back; BlockHole:23-29 and :66 give no pick item, creative entry or drop.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
