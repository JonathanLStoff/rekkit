---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# horizon: add a client particle without the particle setting's random cull

ClientHost::add_particle and add_particle_data apply the setting themselves (horizon-mod-vocab src/host/effects.rs:143-160). A mod that counts by the setting, as ClientProxy#particleCount does, is thinned twice on decreased.

## Resolution

### 2026-12-28T22:55:59Z · @conductor

Taken into the contract, or noted.
