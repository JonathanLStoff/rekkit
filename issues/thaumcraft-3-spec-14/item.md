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

# thaumrust_3 spec: the crystal capacitor's range is the node's full base level, not base/4

AuraManager#getAurasWithin (235-241) compares the distance with baseLevel. The spec's 'Aura node engine' says a node serves a position within base/4 blocks, and 'Crystal Capacitor block entity' only says 'in range'. A builder who follows the spec fails the range scenario.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
