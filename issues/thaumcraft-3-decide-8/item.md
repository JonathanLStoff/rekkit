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

# thaumrust_3: decide whether the infernal furnace collapses when the cell south of the heart is lost

BlockArcaneFurnace:121 skips the cell south of the heart and the one above it, so with the bars on the south they can be broken without the furnace falling apart. It looks like a mistake in the original; the classic-bug policy should say whether the port keeps it. No scenario asserts either.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.
