---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: entities part says the default fuel is redstone; it is glowstone dust

TickHandlerServer uses up.aT (glowstone dust) without customFuel and up.aC (redstone) only as customFuelId's default. Wrong in 'Fuel counting' (parts/entities.md) and in the fuel attributes (entities.features.json). Correct before entities-tests-a, entities-tests-b and entities-wiring run, or the contracts will demand redstone.

## Resolution

### 2026-12-28T15:37:04Z · @conductor

Fuel text corrected to glowstone dust in the spec, outline and tickets.
