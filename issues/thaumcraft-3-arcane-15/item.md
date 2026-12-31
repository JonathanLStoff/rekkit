---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-door-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane door and nitor: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~150k tokens.
Covers: arcane_door, nitor
Read first: spec Arcane Door block entity, Owned blocks, Nitor block entity
Java: BlockArcaneDoor:28-68, BlockArcaneDoor:110-189, BlockArcaneDoor:250-315, ItemKey:43-138, BlockNitor:11-62
Files: planning/mods/thaumrust_3.contract/arcane_door.json, planning/mods/thaumrust_3.contract/nitor.json

## Comments

### 2026-12-27T23:25:23Z · @test-smith

[test-smith] done: Contract A of the arcane door and nitor written: 12 scenarios cover all 11 attributes; static checks and dry run pass, not run live (blocks not built yet).
Files: planning/mods/thaumrust_3.contract/arcane_door.json, planning/mods/thaumrust_3.contract/nitor.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 12 contract scenarios added (arcane_door 9, nitor 3), none run live: neither block exists in the port yet. cargo test passes (1 existing test).
E2E: dry-run pass. contract-check lists only 'in the contract, not in the port' for both blocks.
UNTESTED: hinge side beside blocks and doors, solid block needed below, door sounds, resistance 999, nitor's particles and middle-click: not outlined attributes.

How it tests a stranger with one player: a door from /setblock has no owner (TileOwned:11), so the player is a stranger to it. To be let in, he links a key to his own door, takes the door back with the wand, and an ownerless door is set at the same place: ItemKey:60-93 compares only the position. The port must therefore not tie a key to the block entity or to the owner.
Written without seeing it run, check at the first live run:
- 'survival player cannot break': the ctl break step accepts any reply, the door still standing is the check; the creative break after it is the control.
- 'nitor gives light 15': uses an inline location_check predicate; if 26.4.1 names its keys otherwise, the gold block never appears and the scenario fails.
- 'comes back with its owner': waits 60 ticks; I read where the door is queued (WorldTicker:183-193), not the restore tick itself.
- Door states assume vanilla's open and half properties.
nitor faces: ss_core#161 is BlockNitor's texture index, but the block draws no model (render type -1), so it can only be the particle texture.
The planning/mods/thaumrust_3.contract_b folder was not opened.

## Resolution

### 2026-12-27T23:25:23Z · @conductor

Contract A of the arcane door and nitor written: 12 scenarios cover all 11 attributes; static checks and dry run pass, not run live (blocks not built yet).
