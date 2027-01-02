---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: aura nodes turn about the camera's line in third person, not the player's eye

UtilsFX:106-120 takes the axis from the player's interpolated position to the node; View::turned in glue/aura_render.rs uses event.view.camera. The same in first person, a slightly different tilt in third. host.local_player's position is per tick, so the eye has to be interpolated from the last tick's.

## Resolution

### 2026-12-28T22:19:14Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
