---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-fuel-3-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: fuel 3, second writer

Write the same scenarios for basalz_dust as a second writer. Done: make contract-check clean for basalz_dust.

Size: ~30k tokens.
Files: planning/mods/thermal_foundation.contract_b/basalz_dust.json

## Comments

### 2026-12-31T20:50:18Z · @test-smith

[test-smith] blocked: Not started: turn cap reached on the ingot bead; ingot bead 78 done first.
Files were not written. Contract_b folder now exists; generator at target/fleet/scratch/thermal-foundation-contract-78/gen.py can be reused.

### 2026-12-31T20:58:53Z · @test-smith

[test-smith] partial: second contracts for 1 items: basalz_dust
Files: planning/mods/thermal_foundation.contract_b/basalz_dust.json
expect_container on the furnace position, the 260-tick smelt wait and the stack/tooltip steps are copied from playing shapes but not seen in game; crafter recipes use the spec's shapes; no TF recipe consumes gears, so gear use is the craft itself; contract-check still reports rarity and ore-dictionary attributes with no scenario (see follow_ups)

### 2026-12-31T20:58:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
