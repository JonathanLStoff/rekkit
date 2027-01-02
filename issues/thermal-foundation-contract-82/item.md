---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-nuggets-1-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Contract tests: nuggets 1, second writer

Write the same scenarios for these nugget ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/tin_nugget.json, planning/mods/thermal_foundation.contract_b/silver_nugget.json, planning/mods/thermal_foundation.contract_b/lead_nugget.json, planning/mods/thermal_foundation.contract_b/nickel_nugget.json, planning/mods/thermal_foundation.contract_b/platinum_nugget.json, planning/mods/thermal_foundation.contract_b/mithril_nugget.json

## Comments

### 2026-12-31T20:49:25Z · @test-smith

[test-smith] blocked: Not started: turn cap reached on the ingot bead; ingot bead 78 done first.
Files were not written. Contract_b folder now exists; generator at target/fleet/scratch/thermal-foundation-contract-78/gen.py can be reused.

### 2026-12-31T20:57:48Z · @test-smith

[test-smith] done: second contracts for 6 items: tin_nugget, silver_nugget, lead_nugget, nickel_nugget, platinum_nugget, mithril_nugget
Files: planning/mods/thermal_foundation.contract_b/tin_nugget.json, planning/mods/thermal_foundation.contract_b/silver_nugget.json, planning/mods/thermal_foundation.contract_b/lead_nugget.json, planning/mods/thermal_foundation.contract_b/nickel_nugget.json, planning/mods/thermal_foundation.contract_b/platinum_nugget.json, planning/mods/thermal_foundation.contract_b/mithril_nugget.json
expect_container on the furnace position, the 260-tick smelt wait and the stack/tooltip steps are copied from playing shapes but not seen in game; crafter recipes use the spec's shapes; no TF recipe consumes gears, so gear use is the craft itself

## Resolution

### 2026-12-31T20:57:48Z · @conductor

second contracts for 6 items: tin_nugget, silver_nugget, lead_nugget, nickel_nugget, platinum_nugget, mithril_nugget
