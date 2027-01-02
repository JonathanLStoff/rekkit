---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks maps: decide the cartographer's nearest-chunk distance

doNextChunk compares chunk index with block coordinates (16x); the original does not map the nearest chunk. Decide with the user before the tickets.

## Resolution

### 2026-12-29T23:07:56Z · @issuectl

Decided: the original's order is kept (maps.md, conductor's answers).
