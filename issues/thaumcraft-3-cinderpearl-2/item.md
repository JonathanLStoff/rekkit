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

# thaumrust_3: cinderpearl patches must stay out of flat worlds

placed_feature/cinderpearl_patch.json starts with minecraft:rarity_filter, which does not know a flat world. The spec and the contract say not on flat worlds, and a flat world of desert with decoration on would probably get them (not tried). Needs a placement modifier of ours, 1 in 30 and not flat, using the FLAT list that is private in glue/worldgen/greatwood.rs, and a unit test. The test cinderpearl_grows_in_one_desert_chunk_in_30 in silverwood.rs checks the rarity_filter and must change with it.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
