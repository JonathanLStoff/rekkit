---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# Cruise launcher NBT: joules not saved after data merge

Block at (2,1,2) after data merge block with joules 800000 and Items: data get block joules reports no such element. Verify the launcher's saved energy key (machine.rs uses joules) and whether the cruise launcher writes a block entity with that key; then re-check the landing scenario.
