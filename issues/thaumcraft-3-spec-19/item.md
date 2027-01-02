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

# thaumrust_3: spec wording of the magic mirror's vis check

The spec section 'Magic Mirror block entity' says the closest node must have the vis. AuraManager#decreaseClosestAura:302-318 adds up the serving nodes, nearest first, all or nothing, as the spec's 'Aura node engine' says. The builder should use the shared draw.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
