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

# planning outline openblocks: GeometryUtils is in openmods.utils.render, not openmods.geometry; a sphere in a box with an odd negative sum stands one cell outside it

The outline names openmods.geometry.GeometryUtils (make java-show finds openmods/utils/render/GeometryUtils.java). The port keeps the original's truncation in GeometryUtils 94-96; the outline should say so, so nobody 'fixes' it.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

The guide's outline names the class where it is and says that the truncation in lines 94-96 is kept on purpose.
