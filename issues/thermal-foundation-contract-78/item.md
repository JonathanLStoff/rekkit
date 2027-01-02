---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-ingots-1-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Contract tests: ingots 1, second writer

Write the same scenarios for these ingot ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/tin_ingot.json, planning/mods/thermal_foundation.contract_b/silver_ingot.json, planning/mods/thermal_foundation.contract_b/lead_ingot.json, planning/mods/thermal_foundation.contract_b/nickel_ingot.json, planning/mods/thermal_foundation.contract_b/platinum_ingot.json, planning/mods/thermal_foundation.contract_b/mithril_ingot.json

## Comments

### 2026-12-31T20:49:05Z · @test-smith

[test-smith] done: Six ingot contracts written by generator (tin, silver, lead, nickel, platinum, mithril): one two-way nine-nugget scenario each, level 2, tags c:ingots/<metal>.
Files: planning/mods/thermal_foundation.contract_b/tin_ingot.json, planning/mods/thermal_foundation.contract_b/silver_ingot.json, planning/mods/thermal_foundation.contract_b/lead_ingot.json, planning/mods/thermal_foundation.contract_b/nickel_ingot.json, planning/mods/thermal_foundation.contract_b/platinum_ingot.json, planning/mods/thermal_foundation.contract_b/mithril_ingot.json
make contract-check MOD=thermal_foundation shows no problems for these files. Spec conflicts: nickel ingot display name 'Ferrous Ingot' from the spec table (used as-is); spec 'Smelting' line says 'ingot to dust' for 14 metals while the ore smelting line says ore to ingot; storage 3x3 shape is assumed (CoFHCore not read), so the crafter-based scenario may fail until confirmed. Scenario uses crafter/chest steps in the harness convention; not seen in game.

## Resolution

### 2026-12-31T20:49:05Z · @conductor

Six ingot contracts written by generator (tin, silver, lead, nickel, platinum, mithril): one two-way nine-nugget scenario each, level 2, tags c:ingots/<metal>.
