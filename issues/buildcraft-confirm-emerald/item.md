---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm emerald pipe logic extends wood (liquid and item emerald refusals)

emerald refusal of wood and wood refusal of emerald are inferred from the table note, not read in the Java

## Comments

### 2026-12-24T23:37:00Z · @conductor

Read in the Java 2026-12-24: PipeLogicEmerald extends PipeLogicWood, which refuses every PipeLogicWood neighbour. The port does the same.
