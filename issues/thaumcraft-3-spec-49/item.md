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

# thaumrust_3 spec: the tower's foundation covers x 0-4, z 0-11, not the shell

ComponentWizardTower#a:91-96 loops z to 11 and x to 4, so cobblestone also goes down beyond the tower and none goes under the x 5 wall. The spec only says it fills down to the ground. Decide whether the port keeps this.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
