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

# openblocks: balancing big groups of nearly full tanks loses a few mB of fluid

## Description

## Resolution

### 2026-12-31T09:04:51Z · @conductor

Repaired in 80b451427 (src/xp/tank_fluid.rs): what does not fit goes back to the neighbours. Unit tests over five shapes with thresholds 0 and 10 keep the sum; the tank scenarios pass, none plays this exact case.
