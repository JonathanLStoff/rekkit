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

# content_gen: do not write an item model or creative-tab entry for a block with "item": false

make content-gen MOD=thaumrust_3 NAME=empty_space re-adds items/empty_space.json and thaumrust_3:empty_space in the creative tab although horizon/block/empty_space.json says "item": false and BlockHole#addCreativeItems adds nothing. Every rerun undoes the fix.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
