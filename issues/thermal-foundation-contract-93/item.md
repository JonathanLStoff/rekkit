---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-fuel-2-a
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: fuel 2, first writer

Write the level 1, 3 and 5 scenarios for these fuel ids (first writer). Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract/mana_dust.json, planning/mods/thermal_foundation.contract/blizz_rod.json, planning/mods/thermal_foundation.contract/blizz_dust.json, planning/mods/thermal_foundation.contract/blitz_rod.json, planning/mods/thermal_foundation.contract/blitz_dust.json, planning/mods/thermal_foundation.contract/basalz_rod.json

## Comments

### 2026-12-31T20:50:08Z · @test-smith

[test-smith] blocked: Not started: turn cap reached.
First-contract scenarios not written.

### 2026-12-31T20:58:40Z · @test-smith

[test-smith] partial: first contracts for 6 items: mana_dust, blizz_rod, blizz_dust, blitz_rod, blitz_dust, basalz_rod
Files: planning/mods/thermal_foundation.contract/mana_dust.json, planning/mods/thermal_foundation.contract/blizz_rod.json, planning/mods/thermal_foundation.contract/blizz_dust.json, planning/mods/thermal_foundation.contract/blitz_rod.json, planning/mods/thermal_foundation.contract/blitz_dust.json, planning/mods/thermal_foundation.contract/basalz_rod.json
expect_container on the furnace position, the 260-tick smelt wait and the stack/tooltip steps are copied from playing shapes but not seen in game; crafter recipes use the spec's shapes; no TF recipe consumes gears, so gear use is the craft itself; contract-check still reports rarity and ore-dictionary attributes with no scenario (see follow_ups)

### 2026-12-31T20:58:40Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
