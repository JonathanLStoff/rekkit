---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks imaginary: server and client use different shapes (desync)

BlockImaginary.collisionRayTrace: the client hits only SELECTABLE blocks, the server always hits the full cube (OpenServerProxy.getThePlayer is null). The port uses the same per-player rule on both sides.

## Resolution

### 2026-12-30T22:03:41Z · @conductor

rule.rs is one rule for both sides, asked with the player's helmet. Playing it with two players is openblocks-play-imaginary.
