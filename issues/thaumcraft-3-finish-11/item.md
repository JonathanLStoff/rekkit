---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: finish tc3-golem-wand: the wand's click on the straw golem is lost, tests and gates missing

The scenario still fails with 'got 1, expected == 0.0': the click on the straw golem never reaches entity_interact, on client or server, while the stone golem's does. Also left: remove the DBGG line in body.rs interact, write the tests, run cargo test, check-mods and agent-gate. Details in this report's notes.

## Resolution

### 2026-12-28T20:13:06Z · @conductor

Done by the second agent on tc3-golem-wand.
