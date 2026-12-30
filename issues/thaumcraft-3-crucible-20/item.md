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

# thaumrust_3 crucible contract: the [b] throw-back scenario never fills the crucible

In 'crucible: an item without aspects lies in a cold one; a boiling one throws the whole stack back and gains nothing [b]' a click failed with 'no face of block [164, 102, 1024] is visible from here: minecraft:stone at [164, 101, 1023] is in the way'. That is the crucible's block. Without water it cannot boil, so the shard stays in it and the scenario proves nothing about the throw. Click from a place that sees the crucible.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
