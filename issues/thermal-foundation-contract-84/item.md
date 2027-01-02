---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-nuggets-2-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Contract tests: nuggets 2, second writer

Write the same scenarios for these nugget ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/electrum_nugget.json, planning/mods/thermal_foundation.contract_b/invar_nugget.json, planning/mods/thermal_foundation.contract_b/bronze_nugget.json, planning/mods/thermal_foundation.contract_b/signalum_nugget.json, planning/mods/thermal_foundation.contract_b/lumium_nugget.json, planning/mods/thermal_foundation.contract_b/enderium_nugget.json

## Comments

### 2026-12-31T20:49:35Z · @test-smith

[test-smith] blocked: Not started: turn cap reached on the ingot bead; ingot bead 78 done first.
Files were not written. Contract_b folder now exists; generator at target/fleet/scratch/thermal-foundation-contract-78/gen.py can be reused.

### 2026-12-31T20:58:02Z · @test-smith

[test-smith] done: second contracts for 6 items: electrum_nugget, invar_nugget, bronze_nugget, signalum_nugget, lumium_nugget, enderium_nugget
Files: planning/mods/thermal_foundation.contract_b/electrum_nugget.json, planning/mods/thermal_foundation.contract_b/invar_nugget.json, planning/mods/thermal_foundation.contract_b/bronze_nugget.json, planning/mods/thermal_foundation.contract_b/signalum_nugget.json, planning/mods/thermal_foundation.contract_b/lumium_nugget.json, planning/mods/thermal_foundation.contract_b/enderium_nugget.json
expect_container on the furnace position, the 260-tick smelt wait and the stack/tooltip steps are copied from playing shapes but not seen in game; crafter recipes use the spec's shapes; no TF recipe consumes gears, so gear use is the craft itself

## Resolution

### 2026-12-31T20:58:02Z · @conductor

second contracts for 6 items: electrum_nugget, invar_nugget, bronze_nugget, signalum_nugget, lumium_nugget, enderium_nugget
