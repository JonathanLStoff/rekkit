---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract bear_trap: 12 scenarios summon in a form the harness cannot read

They write {"summon":[x,y,z,type]}; the harness reads {"summon":type,"at":[x,y,z]}, so nothing appears and all 12 fail.

## Resolution

### 2026-12-30T04:54:21Z · @conductor

All 12 summon steps rewritten to the form the harness reads; the 14 bear trap scenarios pass in the game (run rs1 and rs3).
