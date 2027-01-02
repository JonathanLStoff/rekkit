---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: add the entity type files falling_flux_goo, magic_item and following_item (content-author)

They are missing from mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/ although thaumcraft-3-add-7 and thaumcraft-3-add-8 are marked fixed. Warnings 1 and 2 stay, and none of the three can be summoned or drawn. falling_flux_goo.json: { "template": "minecraft:snowball", "item": "thaumrust_3:flux_goo" }. magic_item.json and following_item.json: { "template": "minecraft:snowball", "item": "thaumrust_3:thaumonomicon" }. horizon/block/flux_goo.json exists but horizon/item/flux_goo.json does not: check that the block gives an item of that id, else name another item.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
