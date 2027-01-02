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

# openblocks contract trophy.json: the given item's pickup delay is 10, not 40

EntityPlayer.entityDropItem sets 10 ticks; the contract's text says 40.

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Contract's text corrected to 10 ticks.
