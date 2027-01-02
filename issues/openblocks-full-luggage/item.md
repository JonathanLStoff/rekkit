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

# openblocks: a full luggage beside lying items costs the server much time (slow per-tick work)

## Description

## Resolution

### 2026-12-31T09:04:45Z · @conductor

Repaired in 80b451427. Measured with 54 full stacks and 60 items around: 26 ms a tick before (fy9d), 3.0 to 3.3 after (fy9c), 3.5 to 3.9 without a luggage. The later change for swimming left that code alone; not measured again.
