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

# outline: sketching_pencil recipe text 'c  / s / s' does not show the Java shape

MetasGeneric.sketchingPencil is new ShapedOreRecipe(result, {"c  ", " s ", "  s", 'c' coal wildcard, 's' stickWood}): the sticks sit on the diagonal (cells 4 and 8), not in one column. The spec table row reads "c  "/" s "/"  s" and is right; the features outline text should match it.

## Resolution

### 2026-12-30T01:06:03Z · @conductor

Corrected in the features file: "c  / s /  s", the sticks on the diagonal (MetasGeneric line 130).
