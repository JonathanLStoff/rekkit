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

# thaumrust_3 spec: several nodes together can pay for a silverwood

'Magical saplings' says the closest node pays and that without a node that can pay it does not grow. AuraManager.java:302-318 takes what the closest node has and the rest from the next ones, all or nothing, as the spec's own 'Aura node engine' says. The scenario 'two low nodes pay for a silverwood together' follows the Java; correct the section so the builder does too.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
