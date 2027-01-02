---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:lk-contract-devices-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Wards, devices and node magnet: contract B

Write planning/mods/thaumrust_3.contract_b/<id>.json for the features warding, wooden_devices, node_magnet from the Java: for every attribute the outline gives them at least one scenario at its level that names it in covers. The blocks, items and entities themselves have their own contract files: test only what the feature adds. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~140k tokens.
Covers: warding, wooden_devices, node_magnet
Read first: spec Warded blocks and keys, Owned blocks, Devices, Crystal Core block entity, Crystal Capacitor block entity
Java: TileLifter:19-88, TileCrystalCore:92-170, TileCrystalCapacitor:23-67
Files: planning/mods/thaumrust_3.contract_b/warding.json, planning/mods/thaumrust_3.contract_b/wooden_devices.json, planning/mods/thaumrust_3.contract_b/node_magnet.json

## Comments

### 2026-12-28T02:52:40Z · @test-smith

[test-smith] done: Contract B for warding (4 scenarios), wooden_devices (2) and node_magnet (4): all 7 outlined attributes covered; not played live.
Files: planning/mods/thaumrust_3.contract_b/warding.json, planning/mods/thaumrust_3.contract_b/wooden_devices.json, planning/mods/thaumrust_3.contract_b/node_magnet.json
STATUS: done. TESTS: 10 scenarios added, none played live. cargo test passes (1 existing test, none added). E2E: dry-run pass; e2e-gen added nothing. make contract-check MOD=thaumrust_3 still fails with 214 problems; none names these three files, but I could not confirm that it reads contract_b at all, so I checked separately that covers equals the outline's text, that step kinds are known and that saved names resolve. UNTESTED in play (unit tests, said in the files' notes): a real second player with keys (the scenarios use a door without an owner as the stranger's), saved owner and access list, message style, key sound pitch, the pull's exact 1/20 block and clamp, a node's arrival. The contract_b files of the blocks were read for step style; the other contract folder was not opened. No COMMAND NEEDED. The scenario that sets allow_warded_stone to false sets it back at its end; if it stops half-way, later scenarios in that world run with it off.

## Resolution

### 2026-12-28T02:52:40Z · @conductor

Contract B for warding (4 scenarios), wooden_devices (2) and node_magnet (4): all 7 outlined attributes covered; not played live.
