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

# features: crayon_glasses worn/visibility attribute omits inverted pencils

ItemImaginationGlasses.java line 114: Type.CRAYON.checkBlock = (!te.isPencil() && colour == te.color) ^ te.isInverted(), so crayon glasses also show an inverted pencil (pencil XOR inverted is true). The outline says 'helmet shows crayons of its colour (not inverted) and inverted crayons of other colours'; the spec table row 'pencil, inverted | crayon glasses | x x x' agrees with the Java, so the outline attribute should say inverted pencils too.

## Resolution

### 2026-12-30T01:48:40Z · @conductor

Corrected: crayon glasses also show every inverted pencil (checkBlock is an exclusive or with isInverted).
