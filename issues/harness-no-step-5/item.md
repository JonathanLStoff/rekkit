---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# harness: no step reads a block's outline or orientation

The powered board shape (1 by 1 by 0.1) and the rotation (0 or -90 degrees) cannot be checked by any scenario step; only the default shape is checked by placement.

## Resolution

### 2026-12-30T00:42:37Z · @conductor

The harness compares the outline of every variant by itself at level 1; a scenario can tp a player against the open shape. No new step.
