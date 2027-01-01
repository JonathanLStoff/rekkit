---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-metal-7-a
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: metal equipment 7, first writer

Write the level 1, 3 and 5 scenarios for these equipment ids (first writer). Done: make contract-check clean for these six ids.

Size: ~40k tokens.
Files: planning/mods/thermal_foundation.contract/nickel_sword.json, planning/mods/thermal_foundation.contract/nickel_shovel.json, planning/mods/thermal_foundation.contract/nickel_pickaxe.json, planning/mods/thermal_foundation.contract/nickel_axe.json, planning/mods/thermal_foundation.contract/nickel_hoe.json, planning/mods/thermal_foundation.contract/nickel_helmet.json

## Comments

### 2026-12-31T21:38:53Z · @test-smith

[test-smith] partial: Not worked as a ticket of its own: the orchestrator session only opened its brief to read the format. The six nickel contract files already have level 1 and 2 scenarios from earlier slices, but no level 3 or 5 scenarios, and contract-check is not clean for them: 10 problems left (harvest level 2 on sword, shovel, axe and hoe; replacement icon not recorded on all six). Nothing was played in game.
Counts from target/fleet/scratch/tf_c11.txt. Harvest level on tools and the icon records are being worked across all metals by slices tf-block-176 and tf-art-177. Keep the ticket open until contract-check is clean for the six ids.

### 2026-12-31T21:38:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
