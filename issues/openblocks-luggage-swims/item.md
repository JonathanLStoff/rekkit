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

# openblocks: the luggage swims through water after its owner and after items; the original never enters it

## Description

## Resolution

### 2026-12-31T09:04:47Z · @conductor

The finding was half right. EntityLuggage 55 uses the game's own follow task, which switches the avoidance of water off, so it does swim after its owner; only for items it stays out. Done so in 80b451427; three river scenarios pass 4 of 4 (fy9aa).
