---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract: wand_of_the_apprentice.json expects 15 health for a straw golem with a Top Hat, the Java gives 13

EntityGolemStraw#aT:51-53 returns super.aT() - 2, and EntityGolemBase#aT:360-369 gives 10 + 5 with the Top Hat, so 13. The scenario 'wand of the apprentice turns golems into items that give back the same core and accessory' checks $hat == 15 and $again == 15, which contradicts straw_golem.json.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
