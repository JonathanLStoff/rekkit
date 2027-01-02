---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-environment-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: environment symbols (first)

Write the first contract of each pair: env_accel (rarity 0.35, flat instability +250), env_explosions (rarity 0.46, -25 for the first 3 of its kind, 0 after), env_lightning (rarity 0.42, -25 for the first 3, takes the popped gradient or colour), env_meteor (rarity 0.07, -125 for the first 3), env_scorch (rarity 0.4, -75 for the first 3), instability_tuning (the symbol costs 250, -25, -125, -25, -75 and the per-effect stability and minimum threshold table, missing-part values sun 25, moon 25, biome 25, controller 50). Observe only what the tests can see; anything else stays open. instability_tuning is written by other2_a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: env_accel, env_explosions, env_lightning, env_meteor, env_scorch
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract/env_accel.json, planning/mods/mystcraft.contract/env_explosions.json, planning/mods/mystcraft.contract/env_lightning.json, planning/mods/mystcraft.contract/env_meteor.json, planning/mods/mystcraft.contract/env_scorch.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
