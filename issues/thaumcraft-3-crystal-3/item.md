---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-magnet-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crystal core and capacitor: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for crystal_core, crystal_capacitor from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~120k tokens.
Covers: crystal_core, crystal_capacitor
Read first: spec Crystal Core block entity, Crystal Capacitor block entity, Node magnet and crystal storage
Java: TileCrystalCore:92-149, TileCrystalCapacitor:23-57, BlockCrystal:19-36, BlockCrystal:100-131
Files: planning/mods/thaumrust_3.contract/crystal_core.json, planning/mods/thaumrust_3.contract/crystal_capacitor.json

## Comments

### 2026-12-28T00:22:02Z · @test-smith

[test-smith] done: Contract A for crystal_core (7 scenarios) and crystal_capacitor (6 scenarios): all facts and all 8 outlined attributes covered. Not played yet: the port has neither block.
Files: planning/mods/thaumrust_3.contract/crystal_core.json, planning/mods/thaumrust_3.contract/crystal_capacitor.json
STATUS: done
TESTS: 13 contract scenarios added, none run in game (contract written before the code); cargo test passes, no Rust tests added.
E2E: dry-run pass; e2e-gen added nothing new. contract-check lists only 'in the contract, not in the port' for both blocks; test-gaps lists neither.
UNTESTED: the beams, runes, spinning and rising of the core, the capacitor's colour by amount and its 'Holds N vis' tooltip (drawn only; described in each file's notes). That the core skips locked nodes (no command locks one). The rate of 1/20 block per 20 ticks is only bounded: no command reads a node's position, so the pull is seen by which of two nodes is nearest to a probe, and by the core stopping once the node is in it.
COMMAND NEEDED: a node's exact position (e.g. in the answer of 'node info').
What the scenarios assume of the port, from the Java: block entity fields active, speed, storedVis; item data 'amount' in custom_data; research key CRYSTALCORE. Timings assume the capacitor's 5000 ms is 100 ticks (spec) and no natural node above or below its base within reach; the no-node scenario runs 60 blocks up to be clear of ground nodes.
Easy to misread: the capacitor reaches a node within its full base level (AuraManager#getAurasWithin), not base / 4; a running core accepts any cosmetic solid block as a pillar (isValidStructure compares ids only), while building needs obsidian totems (fitNodeMagnet, meta 0).
I did not open or see the other writer's folder.

## Resolution

### 2026-12-28T00:22:02Z · @conductor

Contract A for crystal_core (7 scenarios) and crystal_capacitor (6 scenarios): all facts and all 8 outlined attributes covered. Not played yet: the port has neither block.
