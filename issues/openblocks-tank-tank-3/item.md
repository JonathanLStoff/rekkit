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

# openblocks tank and tank_item contracts: names and tooltips cannot be read with ctl inventory

Its reply has item, count and components only. Three scenarios (Liquid XP Tank, 16000 mB (100%), 1000 mB (6%)) need another way, such as a photo of the hovered slot.

## Resolution

### 2026-12-30T22:03:41Z · @conductor

Name and tooltip are read from photos of the hovered slot; passed in xq2 and xr2.
