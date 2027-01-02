---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# features.json: map_memory recipe says result 2; the Java makes 1

planning/mods/openblocks.features.json map_memory attribute 'recipe rg/rg/rg, result 2'. MetasGeneric.java line 91 is newItemStack(1) and line 92 builds the ShapedOreRecipe with that result, so one map memory per craft. The contracts' covers keep the features text; their scenarios expect 1.

## Resolution

### 2026-12-30T01:21:27Z · @conductor

Corrected: result 1 (MetasGeneric mapMemory, newItemStack(1)).
