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

# thaumrust_3: contract-check refuses the crucible's block model

contract-check: 'thaumrust_3:block/crucible: a vanilla or unknown model; give the block its own model' [content-author]. models/block/crucible.json has its own elements and textures but the parent minecraft:block/block, which may be what the check objects to. Not a file of this ticket.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
