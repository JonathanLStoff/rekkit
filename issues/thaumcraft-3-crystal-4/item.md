---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-magnet-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crystal core and capacitor: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for crystal_core, crystal_capacitor from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: crystal_core, crystal_capacitor
Read first: spec Crystal Core block entity, Crystal Capacitor block entity, Node magnet and crystal storage
Java: TileCrystalCore:92-149, TileCrystalCapacitor:23-57, BlockCrystal:19-36, BlockCrystal:100-131
Files: planning/mods/thaumrust_3.contract_b/crystal_core.json, planning/mods/thaumrust_3.contract_b/crystal_capacitor.json

## Comments

### 2026-12-28T00:25:25Z · @test-smith

[test-smith] done: Contract B for crystal_core (13 scenarios) and crystal_capacitor (9) written from the Java; not played, the blocks are not in the port yet.
Files: planning/mods/thaumrust_3.contract_b/crystal_core.json, planning/mods/thaumrust_3.contract_b/crystal_capacitor.json
STATUS: done
TESTS: 22 scenarios added (13 crystal_core, 9 crystal_capacitor). None was played: the port has neither block yet, so none has been seen to fail either. cargo test: 1 passed, none of it about these blocks.
E2E: dry-run pass; e2e-gen added nothing new.
COVERAGE: every outlined attribute has a scenario at its level (checked by a script against the outline). contract-check only says both blocks are not in the port yet; I did not confirm that it reads contract_b.
OTHER COPY: one command of mine counted the .json files in thaumrust_3.contract; I saw the number only and opened nothing.
JAVA FACTS THE OUTLINE LEAVES OUT: a core starts only on obsidian totem but keeps running with obsidian tile (fitNodeMagnet checks the meta, isValidStructure only the id). The 1 vis is paid by the nearest node within base/4, which need not be the pulled one. The capacitor reaches as many blocks as a node's full base level (getAurasWithin), not base/4.
ASSUMED: block NBT names active, speed, storedVis; `node level` answers the nearest node at any distance, with its level as the first number. Three core scenarios tell from that which of two nodes is nearer, as no command gives a node's position.
UNTESTED: beam, runes, sparkles and the rising core; the capacitor's brightness (its crystals always bob, so a photo difference proves nothing); light value 0.4 of the block; the capacitor item's tooltip 'Holds N vis'; the core ignoring locked nodes (no test command locks one); the capacitor acting at once when its first node appears (TileCrystalCapacitor:29-31).
The core's drop scenario has empty covers, as the outline has no attribute for it. The structure itself is tested in scenarios here, not as a `multiblocks` entry: node_magnet is an outline entry of its own.
COMMAND NEEDED: none required; a node's position in the reply of `node info` would make the pull tests direct.

## Resolution

### 2026-12-28T00:25:25Z · @conductor

Contract B for crystal_core (13 scenarios) and crystal_capacitor (9) written from the Java; not played, the blocks are not in the port yet.
