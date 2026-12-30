---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: research_table contract puts the inkwell at the wrong z (test-smith)

The contract's model fact has inkwell [2,16,11,5,18,14]. ModelResearchTable:55 offsets it by (-6,-2,3) with depth 3, and TileResearchTableRenderer:23 turns the model 180 degrees about x, so z is 8-6=2 to 8-3=5: [2,16,2,5,18,5]. The model follows the Java.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
