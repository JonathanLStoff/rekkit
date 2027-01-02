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

# thaumrust_3: stone pressure plate has a Mechanism aspect the original does not give it

Owner: content-author. Severity: low. Port: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_complex.json, entry minecraft:stone_pressure_plate (complex, mechanism 1). Java: Config#initTags:1997 registers the detector rail first; working out its aspects looks up its ingredient, the stone plate, and generateTags stores that as a plain entry (ThaumcraftCraftingManager:616-625). When Config:2001 then registers the plate with Mechanism 1, ThaumcraftApi#registerComplexObjectTag:324-331 finds an entry and merges only the old amounts, so Mechanism is lost and the plate has just its recipe's aspects (Rock 3). The wooden plate (Config:2000) is not an ingredient of an earlier entry and keeps Mechanism 1. Fix: remove the stone_pressure_plate entry, so that its aspects come from the recipe. Found by reading; it relies on the 1.4.7 detector rail recipe using the stone plate.

## Resolution

### 2026-12-28T21:46:12Z · @conductor

In tc3-aspect-points.
