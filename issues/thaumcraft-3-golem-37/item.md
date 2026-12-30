---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: golem and firebat shadows are twice as wide as the original's

RenderGolemBase.java:19 and RenderFireBat.java:13 give radius 0.25; the eight golem types and firebat.json have no shadow_radius and inherit 0.5 from zombie and blaze. Add "shadow_radius": 0.25 to the nine files.

## Resolution

### 2026-12-29T09:33:21Z · @conductor

tc3-fix-small
