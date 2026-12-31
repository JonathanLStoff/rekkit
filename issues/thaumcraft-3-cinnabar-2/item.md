---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-minerals-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Cinnabar, amber, tile and arcane wood: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile, arcane_wood_block from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile, arcane_wood_block
Read first: spec Cinnabar Ore and Amber Bearing Stone, Amber Block and Amber Bricks, Obsidian Totem and Obsidian Tile, Arcane Wood Block
Java: BlockCustomOre:62-95, BlockCosmeticOpaque:14-85, BlockCosmeticSolid:10-38, BlockWooden:11-37
Files: planning/mods/thaumrust_3.contract_b/cinnabar_ore.json, planning/mods/thaumrust_3.contract_b/amber_bearing_stone.json, planning/mods/thaumrust_3.contract_b/amber_block.json, planning/mods/thaumrust_3.contract_b/amber_bricks.json, planning/mods/thaumrust_3.contract_b/obsidian_tile.json, planning/mods/thaumrust_3.contract_b/arcane_wood_block.json

## Comments

### 2026-12-27T23:55:45Z · @test-smith

[test-smith] done: Contract B written for cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile and arcane_wood_block: all fields and 11 scenarios covering every outlined attribute. Not yet played: the blocks do not exist.
Files: planning/mods/thaumrust_3.contract_b/cinnabar_ore.json, planning/mods/thaumrust_3.contract_b/amber_bearing_stone.json, planning/mods/thaumrust_3.contract_b/amber_block.json, planning/mods/thaumrust_3.contract_b/amber_bricks.json, planning/mods/thaumrust_3.contract_b/obsidian_tile.json, planning/mods/thaumrust_3.contract_b/arcane_wood_block.json
STATUS: done
TESTS: 11 scenarios added, none played (no port code yet), so none has been seen to fail or pass. cargo test on the crate passes (no tests added there). e2e-gen: nothing new.
E2E: dry-run pass, but the dry-run uses thaumrust_3.contract, so it did not exercise these copy B files.
CONTRACT-CHECK: make contract-check only reads <id>.contract, so I ran scripts/contract_check.py --contract on a staged copy (target/fleet/cinnabar_b: the outline plus these six files). For the six blocks it lists only 'in the contract, not in the port'; no missing field or attribute.
INDEPENDENCE: I did not open thaumrust_3.contract, but the brief itself showed me writer A's work: the merged shape/facing/faces/gui/energy of all six blocks (the outline has none of these) and the names of A's 11 scenarios, with their numbers. I took the faces from the Java sprite indices and wrote the scenarios from the Java, but the design of mine is close to A's and agreement between the copies is weaker evidence than it should be here.
JAVA: sprites from BlockCustomOre:62-68, BlockCosmeticOpaque:63-65, BlockCosmeticSolid:36-38, BlockWooden:23-29. Iron pickaxe: CommonProxy:97-98 (level 2, meta 0 and 7 only; none for the cosmetic blocks, so a wooden pickaxe works). Amber 1 + nextInt(fortune + 1): BlockCustomOre:85.
FORTUNE BOUNDS: 20 draws each; fortune 1 needs 21-40 (all ones: about 1 in a million), fortune 3 needs 28-80 (mean 50, sd 5).
UNTESTED: light opacity 3, see-through rendering and solid sides of amber block and bricks (not outlined attributes); exact hardness and resistance numbers (only the TNT result); the exact fortune distribution (vanilla's ore_drops formula also falls inside the bounds, so it needs a loot table unit test).
COMMAND NEEDED: none.
Scratch left: target/fleet/cinnabar_b/, target/fleet/progress/cinnabar_b_gen.py and cb.txt.

## Resolution

### 2026-12-27T23:55:45Z · @conductor

Contract B written for cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile and arcane_wood_block: all fields and 11 scenarios covering every outlined attribute. Not yet played:
