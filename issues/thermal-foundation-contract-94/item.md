---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-fuel-2-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: fuel 2, second writer

Write the same scenarios for these fuel ids as a second writer. Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract_b/mana_dust.json, planning/mods/thermal_foundation.contract_b/blizz_rod.json, planning/mods/thermal_foundation.contract_b/blizz_dust.json, planning/mods/thermal_foundation.contract_b/blitz_rod.json, planning/mods/thermal_foundation.contract_b/blitz_dust.json, planning/mods/thermal_foundation.contract_b/basalz_rod.json

## Comments

### 2026-12-31T20:50:13Z · @test-smith

[test-smith] blocked: Not started: turn cap reached on the ingot bead; ingot bead 78 done first.
Files were not written. Contract_b folder now exists; generator at target/fleet/scratch/thermal-foundation-contract-78/gen.py can be reused.

### 2026-12-31T20:58:47Z · @test-smith

[test-smith] partial: second contracts for 6 items: mana_dust, blizz_rod, blizz_dust, blitz_rod, blitz_dust, basalz_rod
Files: planning/mods/thermal_foundation.contract_b/mana_dust.json, planning/mods/thermal_foundation.contract_b/blizz_rod.json, planning/mods/thermal_foundation.contract_b/blizz_dust.json, planning/mods/thermal_foundation.contract_b/blitz_rod.json, planning/mods/thermal_foundation.contract_b/blitz_dust.json, planning/mods/thermal_foundation.contract_b/basalz_rod.json
expect_container on the furnace position, the 260-tick smelt wait and the stack/tooltip steps are copied from playing shapes but not seen in game; crafter recipes use the spec's shapes; no TF recipe consumes gears, so gear use is the craft itself; contract-check still reports rarity and ore-dictionary attributes with no scenario (see follow_ups)

### 2026-12-31T20:58:47Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
