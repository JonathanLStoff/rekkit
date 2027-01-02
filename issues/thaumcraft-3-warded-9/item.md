---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-warded3-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Warded stones 3 of 3: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. The files differ only in id, name and colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~120k tokens.
Covers: yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone
Read first: spec Warded stones, Owned blocks
Java: BlockWarded:12-60, BlockWarded:62-94, BlockWardedItem:6-11, ItemWandCasting:150-162
Files: planning/mods/thaumrust_3.contract/yellow_warded_stone.json, planning/mods/thaumrust_3.contract/light_blue_warded_stone.json, planning/mods/thaumrust_3.contract/magenta_warded_stone.json, planning/mods/thaumrust_3.contract/orange_warded_stone.json, planning/mods/thaumrust_3.contract/white_warded_stone.json

## Comments

### 2026-12-28T02:48:04Z · @test-smith

[test-smith] done: Contract A written for the yellow, light blue, magenta, orange and white warded stones; contract-check lists nothing for them but the blocks not being in the port yet.
Files: planning/mods/thaumrust_3.contract/yellow_warded_stone.json, planning/mods/thaumrust_3.contract/light_blue_warded_stone.json, planning/mods/thaumrust_3.contract/magenta_warded_stone.json, planning/mods/thaumrust_3.contract/orange_warded_stone.json, planning/mods/thaumrust_3.contract/white_warded_stone.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 25 scenarios added (5 per block, one per attribute); cargo test passes (this ticket added no Rust tests). The scenarios have not been played: the blocks are not in the port yet, so none has been seen to pass or fail.
E2E: dry-run pass
UNTESTED (need unit tests, named in each file's notes): wardedStone off (hardness 10, own drop, any player's wand, not in the tab); explosion resistance 599.4; a second player's wand on an owned block; the access list; the tooltip colour line. The drawn tint is not read by a scenario.
METHOD: the five files were generated from this copy's black_warded_stone.json, changing id, colour, meta, tint and tooltip name, after comparing it with the Java in the brief and WorldTicker:70-98, 183-193. A mistake in the black file would be in these five too. The other copy was not opened.
CONTRACT-CHECK: still exits 1 for the mod (214 problems). For these five it lists only 'in the contract, not in the port' (content-author); no missing field or attribute.
E2E-GEN: added 4 stage_3_interactions to mods/thaumrust_3/tests/e2e_actions.json. That file has entries marked draft (tallow candles, arcane alembic and others); I did not review them, they belong to other tickets' items.
COMMAND NEEDED: none.

### 2026-12-28T02:48:21Z · @test-smith

[test-smith] done: Contract A written for the yellow, light blue, magenta, orange and white warded stones; contract-check lists nothing for them but the blocks not being in the port yet.
Files: planning/mods/thaumrust_3.contract/yellow_warded_stone.json, planning/mods/thaumrust_3.contract/light_blue_warded_stone.json, planning/mods/thaumrust_3.contract/magenta_warded_stone.json, planning/mods/thaumrust_3.contract/orange_warded_stone.json, planning/mods/thaumrust_3.contract/white_warded_stone.json, mods/thaumrust_3/tests/e2e_actions.json
Replaces an earlier report for this bead, which was wrong about the e2e drafts and is gone from the inbox (I did not remove it).
STATUS: done
TESTS: 25 scenarios added (5 per block, one per attribute); cargo test passes (this ticket added no Rust tests). The scenarios have not been played: the blocks are not in the port yet, so none has been seen to pass or fail.
E2E: dry-run pass
UNTESTED (need unit tests, named in each file's notes): wardedStone off (hardness 10, own drop, any player's wand, not in the tab); explosion resistance 599.4; a second player's wand on an owned block; the access list; the tooltip colour line. The drawn tint is not read by a scenario.
METHOD: the five files were generated from this copy's black_warded_stone.json, changing id, colour, meta, tint and tooltip name, after comparing it with the Java in the brief and WorldTicker:70-98, 183-193. A mistake in the black file would be in these five too. The other copy was not opened.
CONTRACT-CHECK: still exits 1 for the mod (214 problems). For these five it lists only 'in the contract, not in the port' (content-author); no missing field or attribute.
E2E-GEN: added 4 stage_3_interactions (yellow, light blue, magenta, orange warded stone: placed against dirt, stone and itself); checked, draft marks removed. White already had an entry. Drafts of other tickets' items, the other warded colours included, were left as they are.
COMMAND NEEDED: none.

### 2026-12-28T02:48:21Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-warded-9: Error: validation: issue thaumcraft-3-warded-9 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T02:48:04Z · @conductor

Contract A written for the yellow, light blue, magenta, orange and white warded stones; contract-check lists nothing for them but the blocks not being in the port yet.
