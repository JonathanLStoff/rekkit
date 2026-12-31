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

# thaumrust_3 spec: a broken research table gives worn Scribing Tools back

The spec (Table and Research Table block entities) says 'the Scribing Tools are not given back'. Utils#dropItems:852-862 drops one itemInkwell with damage getMaxDamage - 1 = 49 whenever a TileResearchTable's contents drop, called for either half by BlockTable:64-67 and :76-84. Contract B follows the Java; the spec needs correcting before the block is built, and contract A may differ.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
