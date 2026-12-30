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

# thaumrust_3 spec: research.xml has no Flying Carpet or Rod of the Nine Hells project

'Research entry table' says those two entries are deferred, but none of the 85 projects in research.xml is theirs; check Config#initResearch, so that no one leaves two of the 85 out.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
