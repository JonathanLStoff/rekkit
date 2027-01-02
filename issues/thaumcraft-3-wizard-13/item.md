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

# thaumrust_3: the wizard tower is cobblestone in desert villages, the original's is sandstone

Medium. content-author, with hook-engineer for tower.rs. content/data/thaumrust_3/worldgen/template_pool/village_houses.json adds the same tower to minecraft:village/desert/houses. ComponentWizardTower:102-108 turns the chiseled stone bricks into chiseled sandstone in a desert and passes the rest to the vanilla village piece, which (1.4.7, from memory: not in the archive) makes cobblestone sandstone, planks smooth sandstone and the cobblestone stair a sandstone stair. Fix: a pool element of its own for the desert pool with a processor that swaps these blocks; hooks/src/glue/worldgen/tower.rs finish() must then use sandstone for the foundation and know the sandstone stair.

## Resolution

### 2026-12-28T21:49:23Z · @conductor

In tc3-tower-desert.
