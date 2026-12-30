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

# thaumrust_3 spec: a broken research table does give Scribing Tools back, with one use left

The spec section 'Table and Research Table block entities' says the Scribing Tools are not given back. Utils#dropItems:852-862 drops itemInkwell with damage max - 1 (49 of 50) whenever the block entity is a TileResearchTable, reached from BlockTable:64-67 (contents half broken) and BlockTable:81 (other half broken). The contract tests the Java's behaviour, so a builder following the spec would fail it.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
