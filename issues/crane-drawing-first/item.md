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

# crane_drawing: the first-person line ends 0.6 above the eyes, not the feet

ModelCraneBackpack.drawLineFPP uses player.posY, in 1.7.10 the eye height for the own player; the outline and the feature text say feet.

## Resolution

### 2026-12-31T03:16:42Z · @conductor

Corrected in the outline and the statements.
