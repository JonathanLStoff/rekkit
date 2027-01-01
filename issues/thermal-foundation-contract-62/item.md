---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-storage-1-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: storage blocks 1, second writer

Write the same scenarios for these storage ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/tin_block.json, planning/mods/thermal_foundation.contract_b/silver_block.json, planning/mods/thermal_foundation.contract_b/lead_block.json, planning/mods/thermal_foundation.contract_b/nickel_block.json, planning/mods/thermal_foundation.contract_b/platinum_block.json, planning/mods/thermal_foundation.contract_b/mithril_block.json

## Comments

### 2026-12-31T20:52:29Z · @test-smith

[test-smith] blocked: Not written in this slice: storage block contracts (6 files). Out of turn budget after the six ore contracts.
No file changed for this bead. The spec numbers are at planning/mods/thermal_foundation.parts/blocks.md (storage table, world generation table) and mobs.md; the second contract must use a different method from the first.

### 2026-12-31T21:00:10Z · @test-smith

[test-smith] partial: Contract written from the spec (method: second writer = per-scenario saved-before/after values). Harness step names (expect_effect, expect_power, count_ore, craft_3x3, expect_light, expect_gui, expect_weak_power, expect_entity_field) are not yet verified against the live harness.
Files: planning/mods/thermal_foundation.contract_b/tin_block.json, planning/mods/thermal_foundation.contract_b/silver_block.json, planning/mods/thermal_foundation.contract_b/lead_block.json, planning/mods/thermal_foundation.contract_b/nickel_block.json, planning/mods/thermal_foundation.contract_b/platinum_block.json, planning/mods/thermal_foundation.contract_b/mithril_block.json
Numbers taken from planning/mods/thermal_foundation.parts/*.md. Not in game. Decisions listed inside each file.

### 2026-12-31T21:00:10Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T21:02:15Z · @test-smith

[test-smith] partial: Contract written from the spec (method: second writer = per-scenario saved-before/after values). Harness step names (expect_effect, expect_power, count_ore, craft_3x3, expect_light, expect_gui, expect_weak_power, expect_entity_field) are not yet verified against the live harness.
Files: planning/mods/thermal_foundation.contract_b/tin_block.json, planning/mods/thermal_foundation.contract_b/silver_block.json, planning/mods/thermal_foundation.contract_b/lead_block.json, planning/mods/thermal_foundation.contract_b/nickel_block.json, planning/mods/thermal_foundation.contract_b/platinum_block.json, planning/mods/thermal_foundation.contract_b/mithril_block.json
Numbers taken from planning/mods/thermal_foundation.parts/*.md. Not in game. Decisions listed inside each file.

### 2026-12-31T21:02:15Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
