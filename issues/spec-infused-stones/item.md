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

# Spec: infused stones reach nodes within the whole base level, not base / 4

The spec's 'Aura node engine' says a node serves a position within base / 4 blocks, and 'Infused stones' only says 'in range'. BlockCustomOre:127 uses AuraManager#getAurasWithin (216-253), whose influence is node.baseLevel undivided. A builder following the engine section would use the wrong range.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
