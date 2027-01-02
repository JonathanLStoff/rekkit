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

# openblocks: the cannon's contract and outline say targets over 128 blocks are refused

TileEntityCannon#setTarget (183-204) has no bound. 'fx8 fix a target more than 128 blocks away is refused...' replaces the scenario; the statement it covers has to change too.

## Resolution

### 2026-12-31T09:04:21Z · @conductor

Done in 80b451427: the attribute, the outline, its part and the scenario (now: a target 130 blocks away is taken, and the shot lands on it) no longer speak of a bound of 128 blocks; contract-check is clean.
