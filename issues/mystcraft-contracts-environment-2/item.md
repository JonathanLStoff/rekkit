---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-environment-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
- needs-split
---

# mystcraft: Contracts A: environment symbols (second)

Write the second, independent contract of each pair for the same five features, from the part spec alone and without copying other_b2-contracts-environment-a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: env_accel, env_explosions, env_lightning, env_meteor, env_scorch
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/env_accel.json, planning/mods/mystcraft.contract_b/env_explosions.json, planning/mods/mystcraft.contract_b/env_lightning.json, planning/mods/mystcraft.contract_b/env_meteor.json, planning/mods/mystcraft.contract_b/env_scorch.json

## Comments

### 2026-12-31T20:41:49Z · @test-smith

[test-smith] partial: Wrote 5 contract_b env symbol files, one scenario each; make contract-check MOD=mystcraft reports 0 problems.
Files: planning/mods/mystcraft.contract_b/env_accel.json, planning/mods/mystcraft.contract_b/env_explosions.json, planning/mods/mystcraft.contract_b/env_lightning.json, planning/mods/mystcraft.contract_b/env_meteor.json, planning/mods/mystcraft.contract_b/env_scorch.json
Scenarios only check the age symbol is listed via a command and expect_message; rarity and instability values are not measured by a scenario and the expect_message keywords are unverified in game. Not checkable here: L4 effects (extra ticks, blasts, bolts, meteors, scorch) need a long tick sprint and are not scenario-checked. No existing contract_b env_ files; environment_effects.json covers the L4 effects.

### 2026-12-31T20:41:49Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
