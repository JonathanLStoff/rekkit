---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-warded2-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Warded stones 2 of 3: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~120k tokens.
Covers: cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone
Read first: spec Warded stones, Owned blocks
Java: BlockWarded:12-60, BlockWarded:62-94, BlockWardedItem:6-11, ItemWandCasting:150-162
Files: planning/mods/thaumrust_3.contract_b/cyan_warded_stone.json, planning/mods/thaumrust_3.contract_b/light_gray_warded_stone.json, planning/mods/thaumrust_3.contract_b/gray_warded_stone.json, planning/mods/thaumrust_3.contract_b/pink_warded_stone.json, planning/mods/thaumrust_3.contract_b/lime_warded_stone.json

## Comments

### 2026-12-28T02:48:43Z · @test-smith

[test-smith] done: Contract B written for the cyan, light gray, gray, pink and lime warded stones: 5 files, 25 scenarios, every outlined attribute covered at its level. Not played in game, and make contract-check was not run on this copy (see notes).
Files: planning/mods/thaumrust_3.contract_b/cyan_warded_stone.json, planning/mods/thaumrust_3.contract_b/light_gray_warded_stone.json, planning/mods/thaumrust_3.contract_b/gray_warded_stone.json, planning/mods/thaumrust_3.contract_b/pink_warded_stone.json, planning/mods/thaumrust_3.contract_b/lime_warded_stone.json
STATUS: done
TESTS: 25 scenarios added (5 per block), none played yet, so none has been seen to fail against a wrong build. cargo test: pass (1 test, none of them new).
E2E: dry-run pass; make e2e-gen: nothing new. I believe both read the main contract folder rather than contract_b, so they say little about these files.
COVERAGE CHECK: make contract-check was NOT run on copy B: it has no make option for it, and staging a temporary copy for --contract needed an approval I could not get. Instead a read-only script compared the five files with the outline: required fields present, id and name equal, all 5 attributes covered at their level, no other colour's id in the file. The control (one scenario removed) was reported as uncovered. It does not compare sprites or shape with the port.
INDEPENDENCE: I never opened thaumrust_3.contract/. But my brief printed the titles of its 25 scenarios for these blocks, and possibly its fields and notes in the merged outline entries. Within copy B, I built these files from black_warded_stone.json (another ticket's file), since the blocks differ only in meta, name and colour; I checked its claims against BlockWarded, BlockWardedItem, ItemWandCasting:150-162, WorldTicker:76-98 and 211-222, and TileOwned:11-43. A misreading shared with the black file would therefore repeat here.
DIFFERENCE FROM BLACK: in the three wand scenarios `clear @s` runs before the wand click, not 20 ticks after it (see follow-up).
UNTESTED in play, for unit tests: a second player's wand on an owned block, the access list, the tooltip line, explosion resistance, wardedStone off. The drawn tint is not read by a scenario.
No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:48:43Z · @conductor

Contract B written for the cyan, light gray, gray, pink and lime warded stones: 5 files, 25 scenarios, every outlined attribute covered at its level. Not played in game, and make contract-check was no
