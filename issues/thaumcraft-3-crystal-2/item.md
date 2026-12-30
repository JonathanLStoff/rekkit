---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-clusters-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crystal clusters: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for air_crystal_cluster, fire_crystal_cluster, water_crystal_cluster, earth_crystal_cluster, vis_crystal_cluster, mixed_crystal_cluster from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~110k tokens.
Covers: air_crystal_cluster, fire_crystal_cluster, water_crystal_cluster, earth_crystal_cluster, vis_crystal_cluster, mixed_crystal_cluster
Read first: spec Crystal cluster block entities
Java: TileCrystal:19-40, BlockCrystal:100-229
Files: planning/mods/thaumrust_3.contract_b/air_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/fire_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/water_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/earth_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/vis_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/mixed_crystal_cluster.json

## Comments

### 2026-12-28T00:21:20Z · @test-smith

[test-smith] done: Contract B written for the six crystal clusters: all facts and 6 scenarios each (36), every outlined attribute covered. Checked statically only; no scenario has run in a game.
Files: planning/mods/thaumrust_3.contract_b/air_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/fire_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/water_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/earth_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/vis_crystal_cluster.json, planning/mods/thaumrust_3.contract_b/mixed_crystal_cluster.json
STATUS: done
TESTS: 36 contract scenarios added (6 per cluster), none run in a game: the blocks do not exist yet, so none has been seen to fail either. contract_check.py --contract on each of the six files: exit 0. cargo test: pass (1 test, not about these blocks).
E2E: dry-run pass, but it does not show that it reads contract_b; e2e-gen added nothing new.
UNTESTED: light level 6, hardness 0.7 and mining by hand (in the notes field only, no outlined attribute); the look and tint of the five crystals (no photo step); the random first delay, only bounded (one gift in the first 6100 ticks).

INDEPENDENCE: I did not open thaumrust_3.contract/, but the brief showed me the merged contract entry (shape, facing, faces, renderer notes) and the names of 30 scenarios that look like the other writer's. I checked facing, renderer, tints and all numbers against the Java; the scenarios' steps are my own. Agreement between A and B on shape, faces and tint is weaker evidence than usual. I also ran contract-compare once, piped to a count, so I saw no difference text.

ASSUMPTIONS to check at the first run: (1) the block state property is `facing`, the side the cluster points to, away from its support (orientation = side clicked). (2) `node level` replies with the level as the number that `save` picks up. (3) In the by-hand scenario, `use` clicks from where the test stood the player, so the face hit is north, top, then underside. (4) The rate scenario waits 2 x 6100 ticks and the lowest-node one 6100: about 10 and 5 minutes at 20 ticks a second, so use a higher --rate. The rate window allows 4 to 5 gifts from 4 clusters; more than one cluster giving twice within 100 extra ticks is about a 0.2% chance.

## Resolution

### 2026-12-28T00:21:20Z · @conductor

Contract B written for the six crystal clusters: all facts and 6 scenarios each (36), every outlined attribute covered. Checked statically only; no scenario has run in a game.
