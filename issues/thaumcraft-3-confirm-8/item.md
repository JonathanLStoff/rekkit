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

# thaumrust_3: confirm the creative tab's alumentum entry and icon resolve to a registered item

The first check-mods run failed with 'thaumrust_3:alumentum is not one of this mod's items or block items', and horizon/item/ did not exist at the end of this run. The last run stopped on another error, so this may still be open.

## Resolution

### 2026-12-28T21:15:19Z · @conductor

In ticket tc3-unit-tests.
