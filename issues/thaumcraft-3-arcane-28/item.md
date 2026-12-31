---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane_alembic contract says facing none but the block has four facings

BlockCrucibleItem:84 stores meta 1-4 from the crucible's side and TileAlembicRenderer:22-33 rotates by it; the contract's own L4 placement scenario expects facing south. The facing field in planning/mods/thaumrust_3.contract/arcane_alembic.json and in the outline should say horizontal. Owner: test-smith.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
