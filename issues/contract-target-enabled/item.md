---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract target: 'enabled state and board survive a chunk reload' compares the whole picture

The board is the same before and after; clouds and chat are not (201650 pixels against 100 allowed). Give the picture a region.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

The picture check looks only at the board; passes (rs3).
