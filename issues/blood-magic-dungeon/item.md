---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-loot-fuel
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-lava', '@blood-magic-alchemy', '@blood-magic-contracts-9', '@blood-magic-contracts-10', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Dungeon loot and lava crystal fuel

Dungeon chest entries: standard binding agent 1 to 3, and the three power and three lengthening catalysts 1 each. Weight is the config chance divided by 5 (binding agent 6, mundane power 4, average power 2, greater power 1, mundane lengthening 4, average lengthening 2, greater lengthening 1). Fuel: a lava crystal burns 200 ticks only when hasEnoughEssence is true; every other item burns 0. The demon village pool is in demons-chest, not here. Done: contract-check clean for the loot and fuel entries; the level 1 and 3 scenarios pass.

Size: ~100k tokens.
Covers: lava_crystal, standard_binding_agent, mundane_power_catalyst, average_power_catalyst, greater_power_catalyst, mundane_lengthening_catalyst, average_lengthening_catalyst, greater_lengthening_catalyst
Read first: spec Dungeon loot, Fuel (AlchemicalWizardryFuelHandler#getBurnTime), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: DemonVillageLootRegistry, LavaCrystal
Files: mods/blood_magic/content/data/loot.json, mods/blood_magic/content/data/fuel.json
