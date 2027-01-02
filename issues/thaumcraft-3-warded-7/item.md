---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-warded2-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Warded stones 2 of 3: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~120k tokens.
Covers: cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone
Read first: spec Warded stones, Owned blocks
Java: BlockWarded:12-60, BlockWarded:62-94, BlockWardedItem:6-11, ItemWandCasting:150-162
Files: planning/mods/thaumrust_3.contract/cyan_warded_stone.json, planning/mods/thaumrust_3.contract/light_gray_warded_stone.json, planning/mods/thaumrust_3.contract/gray_warded_stone.json, planning/mods/thaumrust_3.contract/pink_warded_stone.json, planning/mods/thaumrust_3.contract/lime_warded_stone.json

## Comments

### 2026-12-28T02:46:54Z · @test-smith

[test-smith] done: Contract A written for the cyan, light gray, gray, pink and lime warded stones: 5 files, 5 scenarios each, every outlined attribute covered. The scenarios have not been played: the blocks are not in the port yet.
Files: planning/mods/thaumrust_3.contract/cyan_warded_stone.json, planning/mods/thaumrust_3.contract/light_gray_warded_stone.json, planning/mods/thaumrust_3.contract/gray_warded_stone.json, planning/mods/thaumrust_3.contract/pink_warded_stone.json, planning/mods/thaumrust_3.contract/lime_warded_stone.json
STATUS: done
TESTS: 25 contract scenarios added (5 per block), none played yet; no Rust tests added; cargo test passes (1 existing test).
E2E: dry-run pass; e2e-gen added nothing new.
CONTRACT-CHECK: exits 1 for the mod. For these five blocks its only line each is 'in the contract, not in the port' (content-author), expected before the port exists. test-gaps printed no line for them.
HOW WRITTEN: generated from this copy's black_warded_stone.json, changing only id, metadata, tint, colour and colour name, so any mistake in that file is also in these five. Metadata, tints, names, texture index, hardness, drops, mobility and the wand rule agree with the Java in the brief. NOT CHECKED by me: the inherited citations of TileOwned:11, #a:19-29, #b:31-43 and WorldTicker (#restoreTicks:76-98, RestorableWardedBlock:211-222), and the 599.4 explosion resistance in the notes; a hook refused those java-show calls (see follow_up). The spec section does state the restore on the next world tick, with its owner, and the saved owner and access list.
COMMAND NEEDED: none.
The contract_b folder was not opened.
UNTESTED: in play, left to unit tests: a second player's wand on an owned block, the access list, the colour tooltip line, allow_warded_stone off, explosion resistance. The drawn tint is not read by a scenario.

## Resolution

### 2026-12-28T02:46:54Z · @conductor

Contract A written for the cyan, light gray, gray, pink and lime warded stones: 5 files, 5 scenarios each, every outlined attribute covered. The scenarios have not been played: the blocks are not in t
