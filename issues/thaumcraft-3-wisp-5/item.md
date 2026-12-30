---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the wisp must cast no shadow

RenderWisp's constructor sets the shadow size to 0. data/thaumrust_3/horizon/entity_type/wisp.json names no shadow_radius, so it probably has the phantom's. Add "shadow_radius": 0.0; the file is not this role's.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-wire-4.
