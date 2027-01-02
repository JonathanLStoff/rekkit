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

# thaumrust_3 spec: leaves decay only after a nearby log or leaf is broken

'Magical leaves' says they decay when no log is within 4 blocks. BlockMagicalLeaves.java:97 needs meta bit 8, which only beginLeavesDecay (249-251) sets, called when a log or leaf nearby is broken. A lone leaf placed by a player stays until then. Correct the section, or record the difference as deliberate; the scenarios hold for both.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
