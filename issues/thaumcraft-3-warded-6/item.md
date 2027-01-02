---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-warded1-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Warded stones 1 of 3: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for black_warded_stone, red_warded_stone, green_warded_stone, brown_warded_stone, blue_warded_stone, purple_warded_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~120k tokens.
Covers: black_warded_stone, red_warded_stone, green_warded_stone, brown_warded_stone, blue_warded_stone, purple_warded_stone
Read first: spec Warded stones, Owned blocks
Java: BlockWarded:12-60, BlockWarded:62-94, BlockWardedItem:6-11, ItemWandCasting:150-162
Files: planning/mods/thaumrust_3.contract_b/black_warded_stone.json, planning/mods/thaumrust_3.contract_b/red_warded_stone.json, planning/mods/thaumrust_3.contract_b/green_warded_stone.json, planning/mods/thaumrust_3.contract_b/brown_warded_stone.json, planning/mods/thaumrust_3.contract_b/blue_warded_stone.json, planning/mods/thaumrust_3.contract_b/purple_warded_stone.json

## Comments

### 2026-12-28T02:47:36Z · @test-smith

[test-smith] done: Contract B written for the black, red, green, brown, blue and purple warded stones: all facts and 5 scenarios each (30), one per outlined attribute at its level. Not played: the blocks are not built yet.
Files: planning/mods/thaumrust_3.contract_b/black_warded_stone.json, planning/mods/thaumrust_3.contract_b/red_warded_stone.json, planning/mods/thaumrust_3.contract_b/green_warded_stone.json, planning/mods/thaumrust_3.contract_b/brown_warded_stone.json, planning/mods/thaumrust_3.contract_b/blue_warded_stone.json, planning/mods/thaumrust_3.contract_b/purple_warded_stone.json
STATUS: done
TESTS: 30 scenarios added (5 a block), none played, so none has been seen to fail yet. cargo test passes, with no new Rust tests.
E2E: dry-run pass; e2e-gen added nothing new. Neither shows anything about these files: as far as I could tell contract-check and the dry run read the merged contract (.contract/), not contract_b. Coverage of this copy was checked by my own generator (target/fleet/work/warded6.py): each outlined attribute has a scenario at its level, and name, java, shape, facing, faces, gui, energy and colour equal the outline's.
UNTESTED in scenarios, named in each file's notes as unit tests: a second player's wand on an owned block; the saved access list; setResistance(999); the tooltip's colour line; every rule with wardedStone off. The drawn tint is read by no scenario.
INDEPENDENCE: I opened no file of thaumrust_3.contract/. But the brief printed the names of writer A's 30 scenarios for these blocks, and one contract-compare run, before my files existed, said only that writer A had written them. My scenarios are the same five ideas, one per attribute, so agreement between the copies is weaker evidence than usual. For step idioms I read lines 1-187 of contract_b/warded_glass.json, on my own side.
BEYOND THE ATTRIBUTES: the L4 restore scenario also checks that a block with no owner comes back and still ignores the wand (WorldTicker:76-98, TileOwned:11). Scenarios end with a creative break, since /setblock air cannot clear a warded block.
No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:47:36Z · @conductor

Contract B written for the black, red, green, brown, blue and purple warded stones: all facts and 5 scenarios each (30), one per outlined attribute at its level. Not played: the blocks are not built y
