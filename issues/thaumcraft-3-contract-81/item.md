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

# thaumrust_3: contract-check calls the crucible's and the alembic's own models vanilla or unknown

models/block/crucible.json has its own elements and textures and only the parent minecraft:block/block, so for the crucible this looks like a false alarm of the check. I did not look at arcane_alembic's model. Owner: content-author or the check.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
