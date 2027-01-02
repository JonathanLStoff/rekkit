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

# thaumrust_3 contract: four wizard_tower village scenarios assume weight 15 and cobblestone

The tower's weight in the village pools is now 1, for VillageManager:23-25 (a limit of 0 or 1 per village), so 48 draws from a village's houses find one only about 4 times in 10. 'plains village houses: a tower with its wizard among 48', 'desert village houses: a tower with its wizard among 48', "a plains village's houses include the tower [b]" and "a desert village's houses include the tower [b]" fail in the harness. Draw from the pools thaumrust_3:wizard_tower and thaumrust_3:wizard_tower_desert instead (one placement is enough), and in the desert look for minecraft:chiseled_sandstone, not chiseled_stone_bricks (ComponentWizardTower:102-108).

## Resolution

### 2026-12-28T22:36:07Z · @conductor

Taken into the contract and the spec.
