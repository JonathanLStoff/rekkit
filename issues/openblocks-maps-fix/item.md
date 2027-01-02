---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks maps: fix the cone UV line in maps.md (projector cone section)

The UV corner pairs written there are swapped against BlockProjectorRenderer's renderNorthFace; correct to top (maxU,minV),(minU,minV), bottom (maxU,maxV),(minU,maxV).

## Resolution

### 2026-12-29T23:07:57Z · @issuectl

Corrected in maps.md.
