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

# thaumrust_3: unit test for the thaumometer needle's angles

The photo scenarios pass for any movement of the needle, also in the wrong direction. HandheldItemRenderer:293-336 gives the angles, the 1/33 step a frame and the return to 0 without a node.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
