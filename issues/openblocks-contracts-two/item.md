---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks contracts: two sonicglasses photo checks depend on the world behind them

'a sound before the eyes ...' (max_changed 40) and 'seen from outside ...' (100) fail when the random world has water in the picture. See the report openblocks-sonic-256. A backdrop of blocks would settle them.

## Resolution

### 2026-12-31T17:54:16Z · @conductor

bb9b513ff: a wall stands behind both scenarios; both pass in sg1 and sg2.
