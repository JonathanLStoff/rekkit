---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-29
closed_by: conductor
---

# gravity_gun: check that the third person model's negative x scale is not drawn inside out

Unconfirmed risk: the third person pose has scale x -0.9375, which reverses face winding. Some Horizon pipelines cull back faces; I did not establish which one draws held items or whether it allows for a mirrored scale. If faces are missing in the screenshot, this is the likely cause.

## Resolution

### 2026-12-29T05:14:49Z · @conductor

Looked at in the live game from the right, left, front and above, and on a zombie (target/e2e-report/hand): all faces are there and face outward.
