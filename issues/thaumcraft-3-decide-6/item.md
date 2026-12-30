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

# thaumrust_3: decide whether the Axe of the Stream follows logs of another vanilla wood

ItemElementalAxe#findBlocks compares only the block id, and all four 1.4.7 vanilla woods shared one id, so oak and birch counted as connected. The spec says 'of the same kind'. No scenario tests this.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
