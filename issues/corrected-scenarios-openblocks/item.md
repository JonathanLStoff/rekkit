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

# corrected scenarios: 'openblocks:spawn_graves off' and 'requiresGraveInInv on, no grave item carried'

The drops of a dead player fly off the plot, and the respawned player picks them up: glass around the plot, the player a spectator. Both passed in deG. In zz_death.json after 'zzq '.

## Resolution

### 2026-12-30T20:08:05Z · @conductor

in grave.json, pass
