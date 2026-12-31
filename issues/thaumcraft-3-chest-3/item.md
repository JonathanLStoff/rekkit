---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: chest_loot.json still expects the old, richer dungeon chest

inject/dungeon.json has an empty weight of 951, so a tool comes in 5 of 1026 draws. '120 dungeon chests hold thaumium_ingot, amber, ... thaumium_hoe [b]' (chest_loot.json:8627) wants all four tools from 960 draws: 4.7 of each expected, so at least one is missing about 1 time in 27. '300 rolls of a dungeon chest hold all seven, by their weights' (:365) still rolls 320 chests, which tc3-fix-small estimates fails about 1 time in 10. The loot itself follows Config:2788, 2798, 2810; the scenarios need about five times the rolls, or the sum of the tools. Reported by tc3-fix-small and still open in the file.

## Resolution

### 2026-12-29T20:10:53Z · @conductor

The scenarios of chest_loot.json were corrected (dungeon 951 of the weight) and pass.
