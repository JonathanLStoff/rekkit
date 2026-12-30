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

# thaumrust_3 crucible contract: the scenarios that throw a stack back need a bigger platform

'a stack without aspects is thrown back whole and adds nothing' has area 4x4 and does tp 1 0 -4: z 1020.5, while the platform starts at z 1022. The player falls to its death (latest.log) and the item steps after it fail. The stack is thrown up to 0.2 sideways (TileCrucible#attemptSmelt:246-250), so it can probably leave the platform as well. Keep the player on the platform, and give it a wide floor or a wall around it. The [b] scenario also does a tp off its platform (z 1019.5).

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
