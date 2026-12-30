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

# thaumrust_3: check and correct the arcane_alembic (four facings) and crucible (item without aspects) contracts

Owner: content-author. Severity: low, contract only: the port's code is right. Reported by earlier agents; the contract files were not opened in this review, so check whether they still say so. planning/mods/thaumrust_3.contract/arcane_alembic.json: facing must be the four horizontal sides, toward the crucible (BlockCrucibleItem:73-85, BlockCrucible#b:136-138; port hooks/src/glue/blocks/alembic.rs:161-185). planning/mods/thaumrust_3.contract/crucible.json: 'an item without aspects is used up and adds nothing' contradicts the spec's port rule of 2026-12-27; it is thrown back out whole with the pop sound (port hooks/src/glue/blocks/crucible.rs:257-267).

## Resolution

### 2026-12-28T21:20:11Z · @conductor

Filed twice, or done by the conductor (contracts) or in tc3-review-altar / tc3-review-research.
