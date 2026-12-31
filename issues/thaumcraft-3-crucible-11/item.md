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

# thaumrust_3 crucible contract: 'an item without aspects is used up and adds nothing' contradicts the port rule

The spec's port rule of 2026-12-27 (Crucible block entity) throws such an item back whole. crucible.json still expects it swallowed, and contract-check lists 'throws back items that have no aspects' as untested.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
