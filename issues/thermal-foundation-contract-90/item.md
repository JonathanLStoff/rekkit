---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-gears-3-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Contract tests: gears 3, second writer

Write the same scenarios for these gear ids as a second writer. Done: make contract-check clean for these three ids.

Size: ~30k tokens.
Files: planning/mods/thermal_foundation.contract_b/signalum_gear.json, planning/mods/thermal_foundation.contract_b/lumium_gear.json, planning/mods/thermal_foundation.contract_b/enderium_gear.json

## Comments

### 2026-12-31T20:49:51Z · @test-smith

[test-smith] blocked: Not started: turn cap reached on the ingot bead; ingot bead 78 done first.
Files were not written. Contract_b folder now exists; generator at target/fleet/scratch/thermal-foundation-contract-78/gen.py can be reused.

### 2026-12-31T20:58:21Z · @test-smith

[test-smith] done: second contracts for 3 items: signalum_gear, lumium_gear, enderium_gear
Files: planning/mods/thermal_foundation.contract_b/signalum_gear.json, planning/mods/thermal_foundation.contract_b/lumium_gear.json, planning/mods/thermal_foundation.contract_b/enderium_gear.json
expect_container on the furnace position, the 260-tick smelt wait and the stack/tooltip steps are copied from playing shapes but not seen in game; crafter recipes use the spec's shapes; no TF recipe consumes gears, so gear use is the craft itself

## Resolution

### 2026-12-31T20:58:21Z · @conductor

second contracts for 3 items: signalum_gear, lumium_gear, enderium_gear
