---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-hole-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Empty space: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for empty_space from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~80k tokens.
Covers: empty_space
Read first: spec Empty Space block entity
Java: TileHole:34-106, ItemPortableHole#createHole, ItemPortableHole#onItemUseFirst, BlockHole:11-68
Files: planning/mods/thaumrust_3.contract_b/empty_space.json

## Comments

### 2026-12-28T00:31:19Z · @test-smith

[test-smith] done: Contract B for empty_space written from the Java: all facts and 9 scenarios covering all 5 outlined attributes. The scenarios have not been played: the port has no empty_space yet.
Files: planning/mods/thaumrust_3.contract_b/empty_space.json
STATUS: done
TESTS: 9 scenarios added, none played in a game and none seen to fail yet (block not built). cargo test passes (existing tests only). contract-check has one line for empty_space: 'in the contract, not in the port'; I did not establish whether contract-check reads the contract_b folder, so it is not proof that this copy is complete. I checked by hand that each of the 5 attributes is in a covers. test-gaps exits 1 for the mod and printed no line naming empty_space.
E2E: dry-run pass; e2e-gen added nothing.
UNTESTED: light value 0.7 = level 10 (BlockHole:17), blast resistance 6000000 (BlockHole:14), star field on the walls and edge sparkles (TileHoleRenderer, TileHole:108-215), and digging exactly 1 block a tick (only that 5 deep is open within 20 ticks). None is an outlined attribute; the facts except the sparkles and dig rate are in the contract's notes field. Tunnels are tested from the north, west and top faces, not east, south or bottom.
ASSUMPTIONS to check on the first run: (1) `use` clicks the exposed face: the tunnel scenarios embed the clicked block so only the wanted face is open. (2) The `break` step may itself report a failure on a block that cannot be broken; if so the 'cannot be broken' scenario comes back to the test writer.
FACES: ss_core.png#255 is the index the Java returns (BlockHole:31-37); I did not look at the sheet.
COPY A: I did not open or search the other writer's folder. One search I tried would have included it, but it was refused before it ran.
No COMMAND NEEDED.

## Resolution

### 2026-12-28T00:31:19Z · @conductor

Contract B for empty_space written from the Java: all facts and 9 scenarios covering all 5 outlined attributes. The scenarios have not been played: the port has no empty_space yet.
