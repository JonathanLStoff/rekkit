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

# contract golden_eye_entity: "a flying eye is drawn" passes without an eye

It passed in ee1 and ee8 while nothing was drawn (min_changed 50 in a wide region). The "ee3 fix" version has a small region and 1500.

## Resolution

### 2026-12-31T02:49:23Z · @conductor

Corrected in 3414e5ed9: now a photo with the eye is compared with one without; ee13 and ee15 passed, photos looked at.
