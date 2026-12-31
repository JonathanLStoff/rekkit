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

# thaumrust_3 spec: the wizard tower's foundation and clearing miss the wall at x 5

ComponentWizardTower#a:91-96 fills and clears x 0-4, z 0-11, while the shell is x 1-5, z 1-5; the spec only says cobblestone fills down below y -1. Decide whether the port keeps the offset.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
