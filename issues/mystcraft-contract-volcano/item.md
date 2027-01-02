---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:block_entities-contract-volcano-controller-te-a
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract A: volcano_controller_te

Write the contract for the volcano controller tile entity: topOfPipe and an updated pipe, no inventory, sides or gauge, from the Java and the spec's Machines section, with scenarios per attribute at their levels. Do not read the port. Done: make contract-check is clean for volcano_controller_te.

Size: ~60k tokens.
Covers: volcano_controller_te
Read first: spec Machines / devices
Files: planning/mods/mystcraft.contract/volcano_controller_te.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
