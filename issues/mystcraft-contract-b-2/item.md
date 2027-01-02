---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:block_entities-contract-page-binder-gui-b
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: page_binder_gui

Write the contract for the page binder GUI: filtered blank-page input at (241, 27), result at (385, 27) that consumes inputs when taken, from the Java and the spec's Machines section, with scenarios per attribute at their levels. Do not read the other contract. Done: make contract-check is clean for page_binder_gui.

Size: ~60k tokens.
Covers: page_binder_gui
Read first: spec Machines / devices
Files: planning/mods/mystcraft.contract_b/page_binder_gui.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
