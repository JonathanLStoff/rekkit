---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# Spec: a golem's reach per task is not its 16/24 block work range

The section 'Golem base entity' gives 16 blocks, 24 with the perception core, x1.2 with Spectacles. That is EntityGolemBase#getRange:160-167. A wood golem looking for items uses its own numbers, AIGotoItemEntity#a:29-32: 10, 16 with the perception core, x1.2 cut to a whole number (12, 19). A builder using only that section would make it fetch from 16 blocks and fail the spectacles and wood golem scenarios. Seven other AIGoto* classes also test for G themselves; their numbers were not checked.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
