---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: scenario for a wizard who joins with his last offer used up

For the test-smith, in wizard_villager.json: summon a level 1 wizard with two offers, the last with uses 7 of maxUses 7, trade nothing, wait 80 ticks, and expect the last offer's maxUses from 9 to 19 and a third offer. This proves villager::joined in the game; the unit test covers only the timer.

## Resolution

### 2026-12-29T09:33:21Z · @conductor

tc3-fix-small
