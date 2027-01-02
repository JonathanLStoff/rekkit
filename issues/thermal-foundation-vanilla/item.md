---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:equipment-vanilla-content
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-tool-2', '@thermal-foundation-contract-27', '@thermal-foundation-contract-28', '@thermal-foundation-contract-29', '@thermal-foundation-contract-30', '@thermal-foundation-contract-31', '@thermal-foundation-contract-32']
---

# thermal_foundation: Vanilla-set tool content: 17 sickles, bows, rods and shears

Item contracts, models, tags and recipes for the seventeen vanilla-material sickles, bows, fishing rods and shears, with the vanilla tiers. Behaviour of these items is in the hook tickets. Done: make contract-check clean for these 17 ids; their level 1, 3 and 5 scenarios pass.

Size: ~110k tokens.
Covers: wood_shears, wood_sickle, stone_shears, stone_fishing_rod, stone_sickle, stone_bow, iron_fishing_rod, iron_sickle, iron_bow, diamond_shears, diamond_fishing_rod, diamond_sickle, diamond_bow, gold_shears, gold_fishing_rod, gold_sickle, gold_bow
Read first: spec VanillaEquipment (vanilla material sets, `VanillaEquipment` enum), Recipe shapes (CoFHCore `ItemHelper`), Disabled equipment, Unnamed recipe fields
Java: VanillaEquipment
Files: mods/thermal_foundation/content/assets/thermal_foundation/items/wood_sickle.json, planning/mods/thermal_foundation.contract/wood_sickle.json
