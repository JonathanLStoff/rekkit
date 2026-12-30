---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane alembic can only be placed beside a crucible, missing from the outline

BlockCrucibleItem#a:25-91 places it only on a crucible's side (or in a replaceable block beside one) and turns it to the crucible. The outline has no attribute for it. The scenario 'placed by hand it goes beside a crucible and turns to it, never on another block' tests it, but the harness's own placement by a player on plain ground would fail on a faithful port.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
