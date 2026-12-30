---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-8
labels:
- mod:rusty_nether_ores
- role:test-smith
- step:8
- ticket
- key:nether-ores-supplier-drops
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Drops with the mods that supply the ores' items

Write the scenarios that prove the ores' drops when the mods that supply their items are installed. Today's contracts cover only the ore dropping itself without them. Add to planning/mods/rusty_nether_ores.contract/ore_drops.json, each scenario with a "with" list naming exactly the mods it needs (`"with": ["rustpower_2"]`; planning/harness.md, "Scenario steps"), so a session without them skips it.

Items by ore, in the port (mods/rusty_nether_ores/hooks/src/drops.rs, table ORES): uranium inrustrialcraft_2:refined_uranium; nikolite rustpower_2:nikolite; ruby rustpower_2:ruby; peridot rustpower_2:green_sapphire; sapphire rustpower_2:sapphire; sulfur railcraft:sulfur, else thermal_rustpansion:sulfur_dust; saltpeter railcraft:saltpeter, else thermal_rustpansion:niter_dust. All four mods will be loaded in one session, so railcraft wins for sulfur and saltpeter.

Prove for each of these seven ores: mined with an iron pickaxe without Silk Touch it gives the item (count between 1 and the Java's maximum for its drop count) and no ore block; with Silk Touch it gives exactly one ore block and no item. For one gem and one dust: Fortune III stays within the Java's maximum and gives more in all than no Fortune (follow the existing Fortune scenarios' shape and sample size). For one gem: mining gives experience points within the Java's range, and Silk Touch none. An ore no installed mod supplies (salt) still drops itself. Expectations come from the Java and the spec, not from the port's code. Check that the harness item ids exist under mods/<id>/content/assets/<id>/items/.

Set PYTHONUTF8=1 and use `py -3`. Do not build or start the game: the conductor runs the scenarios in a game built with all five mods.

Size: ~80k tokens.
Covers: ore_drops
Read first: spec 2.3 Drops and experience, Drop items from other mods
Java: BlockNetherOres#getDrops, BlockNetherOres#quantityDropped, BlockNetherOres#getExpDrop, Ores#setDropItem
Files: planning/mods/rusty_nether_ores.contract/ore_drops.json

## Comments

### 2026-12-28T01:19:34Z · @test-smith

[test-smith] done: 18 supplier-mod drop scenarios added to ore_drops.json; the required checks pass, but none has been played in a game yet.
Files: planning/mods/rusty_nether_ores.contract/ore_drops.json
TESTS: 18 scenarios added, not played live (the conductor runs them); cargo test passes.
E2E: dry-run pass, e2e-gen nothing new, contract-check clean. The dry run loads rusty_nether_ores alone, so it does not show the 18 running.
UNTESTED: thermal_rustpansion:sulfur_dust and niter_dust as fallbacks (railcraft wins when both are loaded).
Scenarios:
- uranium ore with inrustrialcraft_2: one refined_uranium each, no ore block, no experience
- uranium ore with inrustrialcraft_2: Silk Touch gives one ore block, no refined_uranium, no experience
- nikolite ore with rustpower_2: 1 to 7 nikolite each, no ore block
- nikolite ore with rustpower_2: Silk Touch gives one ore block, no nikolite, no experience
- ruby ore with rustpower_2: 1 to 2 ruby each, no ore block
- ruby ore with rustpower_2: Silk Touch gives one ore block, no ruby, no experience
- peridot ore with rustpower_2: 1 to 2 green_sapphire each, no ore block
- peridot ore with rustpower_2: Silk Touch gives one ore block, no green_sapphire, no experience
- sapphire ore with rustpower_2: 1 to 2 sapphire each, no ore block
- sapphire ore with rustpower_2: Silk Touch gives one ore block, no sapphire, no experience
- sulfur ore with railcraft: 1 to 8 sulfur each, no ore block
- sulfur ore with railcraft: Silk Touch gives one ore block, no sulfur, no experience
- saltpeter ore with railcraft: 1 to 3 saltpeter each, no ore block
- saltpeter ore with railcraft: Silk Touch gives one ore block, no saltpeter, no experience
- ruby ore with rustpower_2: Fortune III gives more ruby, at most 11 each
- saltpeter ore with railcraft: Fortune III gives more saltpeter, at most 15 each
- ruby ore with rustpower_2: 3 to 9 experience each
- salt ore with all four supplier mods: still one ore block each, no experience

## Resolution

### 2026-12-28T01:19:35Z · @conductor

18 supplier-mod drop scenarios added to ore_drops.json; the required checks pass, but none has been played in a game yet.
