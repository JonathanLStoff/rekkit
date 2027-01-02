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

# thaumrust_3: Haste on the Boots of the Traveller gives too much speed

EventHandler:260-266: on these boots Haste adds only 0.007 a level walking and 0.007 * 0.66 in the air (0.231 of the game's 0.02), not 0.015 and 0.495. The enchantment file adds the full amount to any boots, so with Haste III walking is 0.200 instead of 0.176 and air speed 3.135 times normal instead of 2.343. The walking part was there before this ticket. Fix in hooks/src/glue/items/worn.rs: while the boots work, lower the boots' modifiers by 0.008 (walking) and 0.264 (air) per Haste level.

## Resolution

### 2026-12-28T22:19:09Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
