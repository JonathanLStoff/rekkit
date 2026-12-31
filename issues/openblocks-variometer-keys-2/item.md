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

# openblocks: the variometer keys stay when the thermals are off

## Description

## Resolution

### 2026-12-31T09:05:01Z · @conductor

Settled in 80b451427: with thermals off the keys do nothing (game log of fy9t: no variometer line until they are on). They stay in the controls list, since the game reads its keys before the mod's settings; stated in openblocks.differences.md.
