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

# thaumrust_3 spec: the research table takes the largest amount of an aspect, not the sum of the five items

The section 'Table and Research Table block entities' says the aspects of the five items are added up. TileResearchTable:158-174 joins them with ObjectTags#merge, which keeps the larger amount (ObjectTags:96-106).

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
