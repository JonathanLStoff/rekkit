---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: the golden eye's flight builds up no velocity

EntitySmoothMove 88-92 calls moveEntity(motion + delta * damp) and never stores it in the motion fields: each tick moves half of the way left, at most 2.5. The outline says 'velocity += clamped delta * damp' (Flight, and golden_eye_flight in features.json).

## Resolution

### 2026-12-30T02:34:57Z · @conductor

Corrected in 644d184c (EntitySmoothMove.java 88-92).
