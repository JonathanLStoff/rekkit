---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# fragment: facing is not drawn, display entities ignore entity rotation

movers teleport with the yaw and pitch, but a display draws its transformation only; the arrow needs a per-tick left_rotation from yaw/pitch (set_transformation) or the contract's face check fails.
