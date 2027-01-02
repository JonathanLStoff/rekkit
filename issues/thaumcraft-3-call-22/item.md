---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call bonus::with_bonus in the crucible, research table and hover display

getBonusTags is applied to the stack itself in these three places, not to ingredients. Nothing calls with_bonus yet, so the L3 scenarios of derived_aspects (enchanted swords) cannot pass. Pass bonus::gear(id), or a Gear made from the game's numbers for other mods' items.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
