---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract bear_trap: a killed mob needs a longer wait

The original lets go when the entity is removed (field_70128_L), after the death animation of 20 ticks; the scenario waits 10. 40 passes.

## Resolution

### 2026-12-30T04:54:21Z · @conductor

Wait raised to 40 ticks, as the original lets go when the dead mob is removed after its 20-tick animation; passes (rs1).
