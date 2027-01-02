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

# thaumrust_3: hungry chest should count golems and players as viewers together

hooks/src/glue/blocks/hungry_chest.rs `viewers` sets the lid's count to the players alone. When a player opens or closes the chest while a golem holds it open, the golem is forgotten and the lid may shut up to 5 ticks early. The original has one counter for both (TileChestHungry:145-153). Fix there: keep the golems' count beside the players'. The file is outside this ticket's paths.

## Resolution

### 2026-12-28T22:19:12Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
