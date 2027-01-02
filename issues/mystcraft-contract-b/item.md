---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:block_entities-contract-writing-desk-gui-b
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: writing_desk_gui

Write the contract for the writing desk GUI: 8 tile slots, 4 notebook tabs (filtered, x 37, y 14 + i*37) and 4 page slots at (241, 60), (241, 8), (385, 8), (385, 60), and the ink tank gauge (16 x 70 px at window (132, 7), filled to ink/1000), from the Java and the spec's Machines section, with scenarios per attribute at their levels. Do not read the other contract. Done: make contract-check is clean for writing_desk_gui.

Size: ~60k tokens.
Covers: writing_desk_gui
Read first: spec Machines / devices
Files: planning/mods/mystcraft.contract_b/writing_desk_gui.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
