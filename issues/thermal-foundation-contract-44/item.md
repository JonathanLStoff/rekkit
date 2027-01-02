---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-rod-2-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: rods and shears 2, second writer

Write the same scenarios for these rod and shear ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/invar_fishing_rod.json, planning/mods/thermal_foundation.contract_b/bronze_fishing_rod.json, planning/mods/thermal_foundation.contract_b/platinum_fishing_rod.json, planning/mods/thermal_foundation.contract_b/copper_shears.json, planning/mods/thermal_foundation.contract_b/tin_shears.json, planning/mods/thermal_foundation.contract_b/silver_shears.json

## Comments

### 2026-12-31T20:51:33Z · @test-smith

[test-smith] partial: Wrote 6 second contracts (sickle/bow/shears/rod) from spec numbers; generator in target/fleet/scratch/tf_tools_gen.py.
Files: planning/mods/thermal_foundation.contract_b/invar_fishing_rod.json, planning/mods/thermal_foundation.contract_b/bronze_fishing_rod.json, planning/mods/thermal_foundation.contract_b/platinum_fishing_rod.json, planning/mods/thermal_foundation.contract_b/copper_shears.json, planning/mods/thermal_foundation.contract_b/tin_shears.json, planning/mods/thermal_foundation.contract_b/silver_shears.json
Spec lacks copper/tin/bronze durability and draw, and vanilla-set durability and arrow damage; those carry a partial field. Step shapes for use-on-entity and summon-with-NBT are unverified until contract-check runs.

### 2026-12-31T20:51:33Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
