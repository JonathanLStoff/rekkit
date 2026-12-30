---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- step:2
- mod:thaumrust_3
- role:test-smith
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: correct recipes, regeneration tests and draft item uses in the contracts

Second round on the merged contracts, `planning/mods/thaumrust_3.contract/`. Own only `wands.json`, `block_recipes.json`, `ore_veins.json`, `biome_info.json`, `arcane_crafting.json`, `infusion_crafting.json` there, and `mods/thaumrust_3/tests/e2e_actions.json`.
1. Arcane wood is made from 9 greatwood or silverwood logs as Config:852 says, not planks: check `wands.json` (scenario 2), `block_recipes.json`, `arcane_crafting.json`, `infusion_crafting.json` for that and for other ingredients that contradict Config or the other writer's scenario of the same recipe.
2. `ore_veins.json`, `biome_info.json`: `regen_key` must change after the chunk is unloaded and saved, else it is saved with the new key and never regenerated (EventHandler:96-100, 176-191). `generate <x> <z> <step>` (block positions) may serve better.
3. `e2e_actions.json`: 54 entries are marked draft. Check each against the item's `use` in its contract, correct it, take the mark off.
4. `make contract-check` calls 14 '[b]' scenarios placeholders: say why in the report, and correct those in your files.
Done: the dry run passes and no draft entry is left.

## Comments

### 2026-12-28T03:26:04Z · @test-smith

[test-smith] done: Arcane wood ingredient fixed in wands.json (vanilla logs, not the greatwood/silverwood logs the ticket names); regen_key now changes only after the unload; all 54 draft e2e entries settled; dry run passes.
Files: planning/mods/thaumrust_3.contract/wands.json, planning/mods/thaumrust_3.contract/ore_veins.json, planning/mods/thaumrust_3.contract/biome_info.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 0 Rust tests added; cargo test passes (118 + 1, 1 ignored). The changed scenarios were NOT played in a live game, only dry-run.
E2E: dry-run pass; e2e-gen adds nothing more; no draft left.
1. DIFFERS FROM THE TICKET. Config:852 is 9 of amq.M with any metadata, read here as the vanilla log (amq.A beside it is the planks), giving 2 arcane wood. Config:853 is 4 of blockMagicalLog:0 (greatwood) in a 2x2, giving 4. Neither takes silverwood (metadata 1). wands.json scenario 2 used oak planks (36 steps): now oak logs. block_recipes.json already had both recipes right in both writers' scenarios. arcane_crafting.json and infusion_crafting.json do not make arcane wood. Every grid that expects a result in the four files was read against Config:807-1708: no other ingredient contradicts it, so those three files are unchanged. Grids that expect no result were not compared one by one.
2. ore_veins scenarios 0-6 and biome_info 0-4 set the key and the switches before `forceload remove`; they now do it after `execute if loaded` answers Test failed. ore_veins 8, 10 and 12 already had the order right and got that unloaded check. `generate` was not used instead: these scenarios prove the regeneration path itself.
3. Targets removed where they were only scenery or not a use: bottom slab (candles), lava (alembic), fire and netherrack (bucket, apprentice wand), lever (stick), chest (golem accessories), marker and jar (golem placers), crops and farmland (straw golem), farmland, stone and ripe wheat (hoe), short grass (shovel). The apprentice wand gained bookshelf, cauldron and table from its `use`. The infusion altar's hopper entry is kept, purpose no_automation, because its contract says hoppers neither fill nor empty it and e2e-gen re-adds a missing centre; the harness only places neighbours, it does not check a transfer.
4. contract-check now reports 74 placeholders, not 14, and none is in the six files of this ticket, so none was changed. Two messages: (a) 'right-clicks [..], where no step placed a block': in the scenarios read (arcane_door, black_warded_stone) the block was placed by an earlier `use` on the floor, dy -1, which the checker does not count as placing one; (b) 'nothing it reads can change': in the piston scenario read, the block must stay while a stone control beside it is pushed, and the checker does not see that a pushable block would fail it. The other contracts were only counted by message, not read.
UNTESTED: the reordered regeneration scenarios and the wands scenario in a live game.

## Resolution

### 2026-12-28T03:26:04Z · @conductor

Arcane wood ingredient fixed in wands.json (vanilla logs, not the greatwood/silverwood logs the ticket names); regen_key now changes only after the unload; all 54 draft e2e entries settled; dry run pa
