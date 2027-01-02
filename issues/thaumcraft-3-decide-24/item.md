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

# thaumrust_3: decide whether a marked golem's cracks and tint follow the original's colour reset

Low. ModelGolem.java:99-101 resets the colour after the marker, so body and limb cracks (RenderGolemBase:55) are at full strength on golems with a colour and lose the hit and heal shade. Ours (golems/render.rs:780-787, 841-843) fades and tints all pieces alike. Probably an accident of the original: either copy it or note it as deliberate.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Decided: deliberate; the original's colour reset is an accident.
