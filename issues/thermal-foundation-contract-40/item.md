---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:tests-bow-2-b
- mod:thermal_foundation
- role:test-smith
- step:3
- ticket
- needs-split
---

# thermal_foundation: Contract tests: metal bows 2, second writer

Write the same scenarios for these bow ids as a second writer. Done: make contract-check clean for these three ids.

Size: ~30k tokens.
Files: planning/mods/thermal_foundation.contract_b/invar_bow.json, planning/mods/thermal_foundation.contract_b/bronze_bow.json, planning/mods/thermal_foundation.contract_b/platinum_bow.json

## Comments

### 2026-12-31T20:51:22Z · @test-smith

[test-smith] partial: Wrote 3 second contracts (sickle/bow/shears/rod) from spec numbers; generator in target/fleet/scratch/tf_tools_gen.py.
Files: planning/mods/thermal_foundation.contract_b/invar_bow.json, planning/mods/thermal_foundation.contract_b/bronze_bow.json, planning/mods/thermal_foundation.contract_b/platinum_bow.json
Spec lacks copper/tin/bronze durability and draw, and vanilla-set durability and arrow damage; those carry a partial field. Step shapes for use-on-entity and summon-with-NBT are unverified until contract-check runs.

### 2026-12-31T20:51:22Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
