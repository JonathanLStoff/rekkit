---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# machines: clamp enchanting table target level to 1..30 on the server

changeLevel in the Java takes any int from the client; classic-bug policy says a crash or stall must not be kept, and the port clamps to the slider range.

## Resolution

### 2026-12-29T23:07:56Z · @issuectl

Decided: clamped to 1..30 on the server.
