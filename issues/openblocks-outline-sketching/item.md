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

# openblocks outline: sketching_pencil recipe text does not match the Java

The features attribute reads recipe "c  / s / s", but MetasGeneric.java:130 is ShapedOreRecipe("c  ", " s ", "  s") (c top-left, sticks in the middle and bottom-right). The contract follows the Java; the outline text should be corrected.

## Resolution

### 2026-12-30T01:07:02Z · @conductor

Already corrected in the features file (sticks on the diagonal).
