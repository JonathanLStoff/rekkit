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

# openblocks: a stone button is not pressed by a click with the wrench in hand

See FAIL (2). Failed in runs g1 and d1; the cause is not known.

## Resolution

### 2026-12-30T07:39:38Z · @conductor

It is pressed. At 60 ticks a second it was let go before the test looked; a copper bulb under it now keeps the press; passes twice (ge81, ge82).
