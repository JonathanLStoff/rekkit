---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-b-wd
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contract B: writing desk (independent check)

Write the writing desk contract independently from the Java and the spec, in the same fields as the other contract ticket. GUI: 8 tile slots, 4 notebook tabs and 4 page slots at the same positions, plus the ink tank gauge (16 x 70 px, filled to ink/1000). Do not read the other contract. Done: make contract-check is clean for writing_desk.

Size: ~30k tokens.
Covers: writing_desk
Read first: spec Machines / devices, Complete registry, Hazards
Java: BlockWritingDesk#a
Files: planning/mods/mystcraft.contract_b/writing_desk.json

## Comments

### 2026-12-31T10:46:35Z · @test-smith

[test-smith] partial: Wrote B contract for writing_desk. Not run through make contract-check.
Files: planning/mods/mystcraft.contract_b/writing_desk.json
Java matches outline: full box, horizontal facing, hardness 2.5, texture index 35 (asset-map side). GUI tab slots at (37, 14+37i) and page slots (241,60),(241,8),(385,8),(385,60) from ContainerWritingDesk. The 8 tile slots and the ink gauge (16x70) position were not located and are left out; gui size is null. Scenario step forms assumed as for b-2.

### 2026-12-31T10:46:35Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
