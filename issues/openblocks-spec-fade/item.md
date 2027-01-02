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

# openblocks spec: the fade of imaginary blocks takes about 2.2 seconds, not 0.45

0.0075 per frame at 60 frames is 0.45 per second. Built so.

## Resolution

### 2026-12-30T12:20:42Z · @conductor

The outline already says 0.45 a second (134 frames of 0.0075 at 60 a second, about 2.2 s); the code does that. Nothing to change.
