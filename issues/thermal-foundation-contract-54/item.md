---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-fluidact-1-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: active fluids, second writer

Write the same scenarios for these active fluid ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/pyrotheum.json, planning/mods/thermal_foundation.contract_b/cryotheum.json, planning/mods/thermal_foundation.contract_b/aerotheum.json, planning/mods/thermal_foundation.contract_b/petrotheum.json, planning/mods/thermal_foundation.contract_b/mana.json, planning/mods/thermal_foundation.contract_b/steam.json

## Comments

### 2026-12-31T20:52:07Z · @test-smith

[test-smith] blocked: Not written in this slice: fluid contracts (6 files). Out of turn budget after the six ore contracts.
No file changed for this bead. The spec numbers are at planning/mods/thermal_foundation.parts/blocks.md (storage table, world generation table) and mobs.md; the second contract must use a different method from the first.

### 2026-12-31T20:59:50Z · @test-smith

[test-smith] partial: Contract written from the spec (method: second writer = per-scenario saved-before/after values). Harness step names (expect_effect, expect_power, count_ore, craft_3x3, expect_light, expect_gui, expect_weak_power, expect_entity_field) are not yet verified against the live harness.
Files: planning/mods/thermal_foundation.contract_b/pyrotheum.json, planning/mods/thermal_foundation.contract_b/cryotheum.json, planning/mods/thermal_foundation.contract_b/aerotheum.json, planning/mods/thermal_foundation.contract_b/petrotheum.json, planning/mods/thermal_foundation.contract_b/mana.json, planning/mods/thermal_foundation.contract_b/steam.json
Numbers taken from planning/mods/thermal_foundation.parts/*.md. Not in game. Decisions listed inside each file.

### 2026-12-31T20:59:50Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T21:01:54Z · @test-smith

[test-smith] partial: Contract written from the spec (method: second writer = per-scenario saved-before/after values). Harness step names (expect_effect, expect_power, count_ore, craft_3x3, expect_light, expect_gui, expect_weak_power, expect_entity_field) are not yet verified against the live harness.
Files: planning/mods/thermal_foundation.contract_b/pyrotheum.json, planning/mods/thermal_foundation.contract_b/cryotheum.json, planning/mods/thermal_foundation.contract_b/aerotheum.json, planning/mods/thermal_foundation.contract_b/petrotheum.json, planning/mods/thermal_foundation.contract_b/mana.json, planning/mods/thermal_foundation.contract_b/steam.json
Numbers taken from planning/mods/thermal_foundation.parts/*.md. Not in game. Decisions listed inside each file.

### 2026-12-31T21:01:54Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
