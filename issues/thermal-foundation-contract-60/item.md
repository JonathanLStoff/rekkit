---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-ore-1-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Contract tests: ore blocks, second writer

Write the same scenarios for these ore ids as a second independent writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/tin_ore.json, planning/mods/thermal_foundation.contract_b/silver_ore.json, planning/mods/thermal_foundation.contract_b/lead_ore.json, planning/mods/thermal_foundation.contract_b/nickel_ore.json, planning/mods/thermal_foundation.contract_b/platinum_ore.json, planning/mods/thermal_foundation.contract_b/mithril_ore.json

## Comments

### 2026-12-31T20:52:24Z · @test-smith

[test-smith] done: Second-writer contracts for the six ore blocks written; contract-check reports no problems on these files.
Files: planning/mods/thermal_foundation.contract_b/tin_ore.json, planning/mods/thermal_foundation.contract_b/silver_ore.json, planning/mods/thermal_foundation.contract_b/lead_ore.json, planning/mods/thermal_foundation.contract_b/nickel_ore.json, planning/mods/thermal_foundation.contract_b/platinum_ore.json, planning/mods/thermal_foundation.contract_b/mithril_ore.json
Scenarios: place, wrong-tier (one tier below) gives no drop, right tier drops itself, smelt to ingot, and light falloff for silver/platinum/mithril (light emitted minus 2 at distance 2). Spec agrees with the first contracts on hardness 3.0, harvest levels 1/2/2/2/2/3 and light 4/4/8. The first contracts check the wrong tool with a bare hand; this one uses the tier below. Timed waits are generous, not exact. Ingot names as in first contracts; XP not checked.

## Resolution

### 2026-12-31T20:52:24Z · @conductor

Second-writer contracts for the six ore blocks written; contract-check reports no problems on these files.
