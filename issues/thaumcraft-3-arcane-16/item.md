---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-door-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane door and nitor: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~150k tokens.
Covers: arcane_door, nitor
Read first: spec Arcane Door block entity, Owned blocks, Nitor block entity
Java: BlockArcaneDoor:28-68, BlockArcaneDoor:110-189, BlockArcaneDoor:250-315, ItemKey:43-138, BlockNitor:11-62
Files: planning/mods/thaumrust_3.contract_b/arcane_door.json, planning/mods/thaumrust_3.contract_b/nitor.json

## Comments

### 2026-12-27T23:30:40Z · @test-smith

[test-smith] done: Contract B for arcane_door (15 scenarios) and nitor (4): all facts and every outlined attribute covered. No scenario has been played: the blocks are not built.
Files: planning/mods/thaumrust_3.contract_b/arcane_door.json, planning/mods/thaumrust_3.contract_b/nitor.json
STATUS: done
TESTS: 19 scenarios added, 0 played (no port code yet), so none has been seen to fail or pass. cargo test passes (1 existing test).
E2E: dry-run pass; e2e-gen added nothing. LIMIT: contract-check said 'matches' before these files existed too, so it does not show that it reads contract_b; I do not know whether the dry run does. A script of mine confirmed that both files parse and that every outlined attribute is in a scenario's covers, with no unknown names. The step syntax is copied from other mods' contracts.
INDEPENDENCE: I did not open the contract/ folder, but the brief printed the 12 scenario titles already in the contract and merged facts (shape, faces, upper_half, sprite, max_stack, light) that features.json does not hold, so they come from the other copy. I checked each fact against the Java: cl=41 and -16 for the upper half, item icon 26 and stack 1 (ItemArcaneDoor), nitor 161, bounds 0.3-0.7, light 1.0F, item icon 208+1 in ss_world. The key name upper_half is taken from the brief. Agreement on these facts is weaker evidence than two blind copies.
HOW A STRANGER IS MADE with one player: /setblock gives a door with an empty owner, whom the player is not (TileOwned.owner = ''; BlockArcaneDoor:166). To be let in by key: the player links a key to his own door, breaks it in creative (safeToRemove, so not restored), /setblock puts an unowned door at the same spot, and the key matches by location only (ItemKey:93). If the port binds a key to more than the location, these scenarios need another look.
ASSUMED: vanilla door property names (open, half, facing, hinge), and that interact hits an open door's thin panel.
UNTESTED:
- A plate's guest moving the door: the Java never matches (BlockArcaneDoor:274 compares plain names with the prefixed list), the spec says the port compares the player. The Java and the spec differ, so I left it out.
- Fail and door sounds: no step reads sounds.
- Blast resistance 999: not tested, a destroyed door would be put back and look the same.
- wardedStone off (hardness 15, normal drops, any wand): no step changes the config.
- Nitor particles and middle-click: no scenario written.
COMMAND NEEDED: none.

## Resolution

### 2026-12-27T23:30:40Z · @conductor

Contract B for arcane_door (15 scenarios) and nitor (4): all facts and every outlined attribute covered. No scenario has been played: the blocks are not built.
