---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks features: player_death has two requiresGraveInInv texts (1660 policy 1 and 1662 vanilla drops); keep one

features.json lines 1660 and 1662 describe the same attribute with different port behaviour

## Resolution

### 2026-12-30T02:04:12Z · @conductor

The older of the two texts is taken out; without a grave the stacks drop as vanilla drops (openblocks.parts/death.md, exit 10 and case G).
