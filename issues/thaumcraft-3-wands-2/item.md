---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wands.json scenario 2 makes arcane wood from planks

"a 20 vis arcane craft needs and takes 20 bare, 18 in goggles and robes" puts oak_planks in the grid; Config:852 takes 9 logs (amq.M). block_recipes.json also has both names and should be checked.

## Resolution

### 2026-12-28T23:29:31Z · @conductor

Checked 2026-12-28: features.json says 300 ticks, the wand test uses nine logs, the spec says block position.
