---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: the documentation of GuiEntityLook::Turned has the yaw's sign the wrong way round

horizon-mod-vocab/src/client/gui_entity.rs says yaw turns counterclockwise seen from above, but turn() in horizon-client/src/game/interface/gui_entity.rs makes the body yaw 180 + yaw, which is clockwise (its At look, for a cursor left of the centre, also raises the yaw). We pass -30 to turn to the viewer's right; if the code is changed to match the documentation, our sign must change too.

## Resolution

### 2026-12-28T22:19:17Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
