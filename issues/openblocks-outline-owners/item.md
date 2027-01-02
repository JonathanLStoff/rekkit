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

# openblocks outline: on the owner's client the glider's height is taken at the eyes

In 1.7.10 posY of a client's own player is 1.62 over the feet, so getNoise and the drawing offsets start there. The outline says the owner's own glider 'sits at the feet'. The port uses feet + 1.62 for the noise and for the owner's wing.

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Outline corrected: taken 1.62 above the feet on the owner's client.
