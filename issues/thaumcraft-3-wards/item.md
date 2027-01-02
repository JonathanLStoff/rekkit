---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:lk-contract-devices-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Wards, devices and node magnet: contract A

Write planning/mods/thaumrust_3.contract/<id>.json for the features warding, wooden_devices, node_magnet from the Java: for every attribute the outline gives them at least one scenario at its level that names it in covers. The blocks, items and entities themselves have their own contract files: test only what the feature adds. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~140k tokens.
Covers: warding, wooden_devices, node_magnet
Read first: spec Warded blocks and keys, Owned blocks, Devices, Crystal Core block entity, Crystal Capacitor block entity
Java: TileLifter:19-88, TileCrystalCore:92-170, TileCrystalCapacitor:23-67
Files: planning/mods/thaumrust_3.contract/warding.json, planning/mods/thaumrust_3.contract/wooden_devices.json, planning/mods/thaumrust_3.contract/node_magnet.json

## Comments

### 2026-12-28T02:53:08Z · @test-smith

[test-smith] done: Contracts for the features warding (4 scenarios), node_magnet (3) and wooden_devices (1) written from the Java: all 7 outlined attributes are covered at level 4. Schema and dry run pass; no scenario has been played live.
Files: planning/mods/thaumrust_3.contract/warding.json, planning/mods/thaumrust_3.contract/node_magnet.json, planning/mods/thaumrust_3.contract/wooden_devices.json
STATUS: done. TESTS: 8 contract scenarios added, not played live (the mod is not built yet); cargo test passes (1 existing test, none added). E2E: dry-run pass; e2e-gen added nothing new. contract-check reports nothing for these three files; it still exits 1 on other files' gaps (arcane_alembic, crucible, portable_hole, wand_of_equal_trade, wand_of_excavation), not this ticket's. UNTESTED in play, for unit tests: allow_warded_stone off (the option would stay off for later scenarios if one failed half way), two real players on one block, a rejoin, key tooltip, sounds. The second player is simulated with an ownerless block in the same place. ASSUMPTIONS to check at the first live run: the plate loads `setting` from its block data (TileArcanePressurePlate:20); a player tp'd to a block stands in the middle of a 1x1 glass shaft; `wait` at tick rate 200 passes about that many game ticks (thresholds leave slack). For the builder: BlockArcaneDoor:274, 284 compares the plate's access list (names with a level digit in front) with bare names, so in the original a plate's own guests never match there; only the plate's owner counts. No scenario tests that. The other contract folder was not opened. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:53:08Z · @conductor

Contracts for the features warding (4 scenarios), node_magnet (3) and wooden_devices (1) written from the Java: all 7 outlined attributes are covered at level 4. Schema and dry run pass; no scenario h
