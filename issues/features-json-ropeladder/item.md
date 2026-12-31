---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# features.json ropeladder: remove 'depth capped' and 'at the depth bound' from the attribute texts

Decision 9 (planning/mods/openblocks.groups.md line 76): the world height is the only depth bound, no other cap. The Java has no depth cap: BlockRopeLadder.java:105-113 (breakBlock chains down while --y > 0) and :132-146 (afterBlockPlaced stops only at y <= 0 or the stack/air check). The outline's 'depth capped' and 'stops at the world bottom and at the depth bound' attributes ask for a cap that is not there. I kept the texts word for word in covers, so they need a fix in the outline.

## Resolution

### 2026-12-30T01:23:02Z · @conductor

Corrected (decision 9): no depth cap; both stop one cell above the world's lowest cell.
