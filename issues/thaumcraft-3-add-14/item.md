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

# thaumrust_3: add the entity types falling_flux_goo, magic_item and following_item

For a content-author. Add content/data/thaumrust_3/horizon/entity_type/{falling_flux_goo,magic_item,following_item}.json on the minecraft:snowball template, in the shape of alumentum.json ({template, item}). The hooks (glue/entities/falling_goo.rs, special_items.rs) already expect them. Which item each should name is open: entities.md says one type per item. The previous agent noted that tickets thaumcraft-3-add-7 and thaumcraft-3-add-8 asked for these and are marked fixed, but the files are not there. Until they are added, warnings 1 and 2 stay and falling goo, the magic item and the following item cannot spawn.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
