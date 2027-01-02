---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the wizard tower's chest can roll 9 stacks, the original's at most 8

Low. content-author. content/data/thaumrust_3/loot_table/chests/wizard_tower.json has rolls 4 to 9. ComponentWizardTower:82-83 uses ChestGenHooks(4, 9).getCount, which is min + nextInt(max - min), so 4 to 8 (Forge code, from memory: not in the archive). Fix: max 8, and the spec line '4 to 9 stacks'.

## Resolution

### 2026-12-28T21:49:23Z · @conductor

In tc3-tower-desert.
