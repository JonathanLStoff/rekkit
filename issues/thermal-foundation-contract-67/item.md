---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-oregen-1-a
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: ore generation, first writer

Write the level 1, 3 and 5 scenarios for ore_generation (first writer). Done: make contract-check clean for ore_generation.

Size: ~30k tokens.
Files: planning/mods/thermal_foundation.contract/ore_generation.json

## Comments

### 2026-12-31T20:52:44Z · @test-smith

[test-smith] blocked: Not written in this slice: ore_generation.json (first contract). Out of turn budget after the six ore contracts.
No file changed for this bead. The spec numbers are at planning/mods/thermal_foundation.parts/blocks.md (storage table, world generation table) and mobs.md; the second contract must use a different method from the first.

### 2026-12-31T21:00:30Z · @test-smith

[test-smith] partial: Contract written from the spec (method: second writer = per-scenario saved-before/after values). Harness step names (expect_effect, expect_power, count_ore, craft_3x3, expect_light, expect_gui, expect_weak_power, expect_entity_field) are not yet verified against the live harness.
Files: planning/mods/thermal_foundation.contract/ore_generation.json
Numbers taken from planning/mods/thermal_foundation.parts/*.md. Not in game. Decisions listed inside each file.

### 2026-12-31T21:00:30Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T21:02:35Z · @test-smith

[test-smith] partial: Contract written from the spec (method: second writer = per-scenario saved-before/after values). Harness step names (expect_effect, expect_power, count_ore, craft_3x3, expect_light, expect_gui, expect_weak_power, expect_entity_field) are not yet verified against the live harness.
Files: planning/mods/thermal_foundation.contract/ore_generation.json
Numbers taken from planning/mods/thermal_foundation.parts/*.md. Not in game. Decisions listed inside each file.

### 2026-12-31T21:02:35Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
