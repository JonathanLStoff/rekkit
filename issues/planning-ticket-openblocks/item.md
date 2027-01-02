---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# planning ticket openblocks-guide-shapes-2: 'every cell lies inside the box' holds only for equal half axes

ShapeEquilateral2dGenerator 60 and 129-152 mirror around the origin and swap x and z, so an octagon with posX 64 and posZ 8 is 64 long in z too. The port does as the Java; the test checks equal half axes.

## Resolution

### 2026-12-30T13:29:28Z · @conductor

True for equal half axes only, as in ShapeEquilateral2dGenerator 60 and 129-152; the test says so.
