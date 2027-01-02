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

# thaumrust_3: core overlay on a golem placer that also has accessories

The item model selects on custom_data being exactly {core: n}, so a stack with core and deco shows no overlay (ItemGolemPlacer:22-34 draws it). Horizon's component condition only matches enchantments (item_model/component_predicate.rs). Native: register a select item-model property thaumrust_3:golem_core answering the core, then use it in items/{wood,clay,stone}_golem_worker.json; it must be registered first, as an unknown property fails to decode.

## Resolution

### 2026-12-28T05:53:31Z · @conductor

pack_mod.py fixed; the rest is in the tickets it-content-placers-a, it-golem-placer and tc3-content-loose-ends.
