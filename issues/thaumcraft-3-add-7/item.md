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

# thaumrust_3: add the entity type file of the falling flux goo

Without data/thaumrust_3/horizon/entity_type/falling_flux_goo.json the goo cannot be summoned and no layer falls. Content: { "template": "minecraft:snowball", "item": "thaumrust_3:flux_goo" }, as frost_shard.json. Not checked: whether the item must exist first; no flux_goo file was in horizon/block when looked at.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
