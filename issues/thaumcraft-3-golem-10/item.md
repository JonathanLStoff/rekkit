---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-placers-b-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem placers: tallow, straw, iron guardian: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. alumentum and iron_golem_guardian are also entities, whose contracts are in <id>_entity.json: write only the item here. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~126k tokens.
Covers: tallow_golem_worker, straw_golem_worker, iron_golem_guardian
Read first: spec Golem placers
Java: ItemGolemPlacer:114-207
Files: planning/mods/thaumrust_3.contract_b/tallow_golem_worker.json, planning/mods/thaumrust_3.contract_b/straw_golem_worker.json, planning/mods/thaumrust_3.contract_b/iron_golem_guardian.json

## Comments

### 2026-12-28T00:45:37Z · @test-smith

[test-smith] done: Contract B for the tallow, straw and iron guardian golem placers: 22 scenarios, every outlined attribute covered at its level. Static checks pass; no scenario has been played yet (the items are not built).
Files: planning/mods/thaumrust_3.contract_b/tallow_golem_worker.json, planning/mods/thaumrust_3.contract_b/straw_golem_worker.json, planning/mods/thaumrust_3.contract_b/iron_golem_guardian.json
STATUS: done
TESTS: 22 scenarios added (tallow 8, straw 7, iron 7), none played: the port has none of these items yet, so nobody has seen them fail or pass. JSON parses; covers and levels match the outline. cargo test passes, but it has only 1 test and does not exercise these files.
E2E: dry-run pass. e2e-gen: nothing new.
UNTESTED: the random facing on placement (no outlined attribute; Java nextFloat*360); the core tooltip (Fast/Smart/Perceptive/Strong) and accessory names (no outlined attribute); the core overlay sprite (ss_core.png#196+core over the base sprite: `sprite` names only the base); the iron guardian on a fence (the shared code path is tested on straw).
ASSUMPTIONS: the original keeps the core in item damage and accessories in NBT 'deco'. The spec does not name the port's components. These files use custom_data={core:<0-4>,deco:"<letters>"}; {core:N} is what the golem entity contracts in contract_b already use, 'deco' is the Java's NBT key. Ownership is measured with the Sword of the Zephyr (ItemElementalSword:87) and cores with the Wand of the Apprentice (ItemWandCasting:91-130), so those scenarios also need those two items built. The half-block fence offset is measured with the golem standing on top of the fence.
COMMAND NEEDED: none.
OTHER FOLDER: not opened. A contract-check run listed missing items and paths under thaumrust_3.contract/ (names only, no contents).

## Resolution

### 2026-12-28T00:45:37Z · @conductor

Contract B for the tallow, straw and iron guardian golem placers: 22 scenarios, every outlined attribute covered at its level. Static checks pass; no scenario has been played yet (the items are not bu
