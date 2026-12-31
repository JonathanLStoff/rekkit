---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-warded3-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Warded stones 3 of 3: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~120k tokens.
Covers: yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone
Read first: spec Warded stones, Owned blocks
Java: BlockWarded:12-60, BlockWarded:62-94, BlockWardedItem:6-11, ItemWandCasting:150-162
Files: planning/mods/thaumrust_3.contract_b/yellow_warded_stone.json, planning/mods/thaumrust_3.contract_b/light_blue_warded_stone.json, planning/mods/thaumrust_3.contract_b/magenta_warded_stone.json, planning/mods/thaumrust_3.contract_b/orange_warded_stone.json, planning/mods/thaumrust_3.contract_b/white_warded_stone.json

## Comments

### 2026-12-28T02:45:19Z · @test-smith

[test-smith] done: Contract B written for the yellow, light blue, magenta, orange and white warded stones: 6 scenarios each, all 5 outlined attributes covered. No scenario has been played: the blocks do not exist yet.
Files: planning/mods/thaumrust_3.contract_b/yellow_warded_stone.json, planning/mods/thaumrust_3.contract_b/light_blue_warded_stone.json, planning/mods/thaumrust_3.contract_b/magenta_warded_stone.json, planning/mods/thaumrust_3.contract_b/orange_warded_stone.json, planning/mods/thaumrust_3.contract_b/white_warded_stone.json
STATUS: done
TESTS: 30 scenarios added (6 per block), none played in game; cargo test passes (1 existing test, none of it about these blocks).
E2E: dry-run pass, but it reads only thaumrust_3.contract, so it did not exercise these files. e2e-gen: nothing new.
CONTRACT-CHECK: make contract-check also reads only thaumrust_3.contract, where it still lists these five blocks as untested. Run on a scratch copy holding the outline and these five files (target/fleet/warded10_check), it lists no missing field or attribute for them, only 'in the contract, not in the port'; black_warded_stone, left out of the copy, is still reported there.
UNTESTED in play (unit tests): a second player's wand being refused (a block with no owner stands in for it), the colour tooltip line, keys having no use on the block, hardness 10 and no creative tab entry with wardedStone off (the Java reads the option for these only in the constructor).
COMMAND NEEDED: none.
TO WATCH on the first run: the break step on an unbreakable block may itself report a failure, I could not confirm how the harness treats that. The last scenario sets wardedStone to false and back to true at its end; if it stops midway the option stays off for later scenarios.
OTHER WRITER'S COPY: I did not open it for these blocks. One of my searches, for an example of the break step, covered planning/mods/*.contract and printed 10 lines from thaumrust_3.contract/air_infused_stone.json and amber_bearing_stone.json, all bare {"break": [0, 0, 0]} steps. make contract-compare, run with ARGS=--help, ran the comparison instead of printing help and showed me summary lines on which proofs and attributes each copy tests for other blocks (output cut off before any warded stone). Nothing about warded stones was seen or used.
The files are generated by target/fleet/gen_warded10.py (scratch).

## Resolution

### 2026-12-28T02:45:19Z · @conductor

Contract B written for the yellow, light blue, magenta, orange and white warded stones: 6 scenarios each, all 5 outlined attributes covered. No scenario has been played: the blocks do not exist yet.
