---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-minerals-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Cinnabar, amber, tile and arcane wood: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile, arcane_wood_block from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile, arcane_wood_block
Read first: spec Cinnabar Ore and Amber Bearing Stone, Amber Block and Amber Bricks, Obsidian Totem and Obsidian Tile, Arcane Wood Block
Java: BlockCustomOre:62-95, BlockCosmeticOpaque:14-85, BlockCosmeticSolid:10-38, BlockWooden:11-37
Files: planning/mods/thaumrust_3.contract/cinnabar_ore.json, planning/mods/thaumrust_3.contract/amber_bearing_stone.json, planning/mods/thaumrust_3.contract/amber_block.json, planning/mods/thaumrust_3.contract/amber_bricks.json, planning/mods/thaumrust_3.contract/obsidian_tile.json, planning/mods/thaumrust_3.contract/arcane_wood_block.json

## Comments

### 2026-12-27T23:53:15Z · @test-smith

[test-smith] done: Contract A for cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile and arcane_wood_block: all facts, 11 attributes covered by 11 scenarios. None has been played: the blocks do not exist in the port yet.
Files: planning/mods/thaumrust_3.contract/cinnabar_ore.json, planning/mods/thaumrust_3.contract/amber_bearing_stone.json, planning/mods/thaumrust_3.contract/amber_block.json, planning/mods/thaumrust_3.contract/amber_bricks.json, planning/mods/thaumrust_3.contract/obsidian_tile.json, planning/mods/thaumrust_3.contract/arcane_wood_block.json
STATUS: done
TESTS: 11 scenarios added, 0 played (no block of these is in the port yet, so none has been seen to pass or fail). cargo test passes (1 test, not ours). contract-check: the only lines left for these six are 'in the contract, not in the port' (content-author).
E2E: dry-run pass; e2e-gen added nothing new.
COMMAND NEEDED: none.
UNTESTED: hardness and resistance numbers as such, the amber blocks' light opacity 3, see-through drawing and solid sides, the sounds: in the spec, but not outlined attributes. That a bare hand gets nothing from the amber blocks and the tile is not tested either.
Choices to know when a scenario fails: (1) fortune: 12 draws at fortune 3 must give 17-48 amber (1 + nextInt(4) each: mean 30, sd 3.9), so a right port can miss the lower bound very rarely; the range does not tell the original's uniform bonus from the game's ore_drops formula, so the loot table must be checked for a uniform bonus. (2) The silk touch scenario follows the spec: the Java method that allows it was not in the brief and was not read. (3) The TNT scenario uses stone as its control, two blocks from the tile with the TNT between; whether the stone breaks every time is reasoned, not run. (4) The beacon scenario needs open sky over the patch. (5) The hand-mined arcane wood takes about 3 s; whether the break step waits that long was not checked.
The contract_b folder was not opened.

### 2026-12-27T23:53:15Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-27T23:56:01Z · @conductor

Contract A for cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile and arcane_wood_block: all facts, 11 attributes covered by 11 scenarios. None has been played: the blocks do
