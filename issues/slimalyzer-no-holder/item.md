---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# slimalyzer: 'no holder sets damage 0' has no scenario

the Java branch runs only when inventoryTick gets a null entity, which a player cannot reach in play; decide whether the contract tests it by a ctl or documents it as unreachable

## Resolution

### 2026-12-30T00:42:37Z · @conductor

Not reachable in play: only a null holder. Recorded as left out, the attribute's other part is covered.
