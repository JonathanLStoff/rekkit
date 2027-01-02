---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-placers-b-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem placers: tallow, straw, iron guardian: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. alumentum and iron_golem_guardian are also entities, whose contracts are in <id>_entity.json: write only the item here. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~126k tokens.
Covers: tallow_golem_worker, straw_golem_worker, iron_golem_guardian
Read first: spec Golem placers
Java: ItemGolemPlacer:114-207
Files: planning/mods/thaumrust_3.contract/tallow_golem_worker.json, planning/mods/thaumrust_3.contract/straw_golem_worker.json, planning/mods/thaumrust_3.contract/iron_golem_guardian.json

## Comments

### 2026-12-28T00:53:25Z · @test-smith

[test-smith] done: Contract A for the tallow, straw and iron guardian golem placers: 3 files, 12 scenarios, every outlined attribute covered. Not played: the port has none of these items yet.
Files: planning/mods/thaumrust_3.contract/tallow_golem_worker.json, planning/mods/thaumrust_3.contract/straw_golem_worker.json, planning/mods/thaumrust_3.contract/iron_golem_guardian.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 12 scenarios added (4 per item), none played yet; cargo test passes (no unit tests added)
E2E: dry-run pass. contract-check reports the three items only as missing from the port; test-gaps names none of them.
UNTESTED: the tooltip (Fast, Smart, Perceptive, Strong, accessories in dark green), the core overlay sprite (#196 + core), the random facing, and the creative tab's variants: none is an outlined attribute and I found no scenario step for them. The owner check proves only that a name or id was saved, not that it is this player's.
Cores and accessories are put on the item by reclaiming a golem with thaumrust_3:wand_of_the_apprentice (ItemWandCasting#a:91-130), so no component name is assumed; those three scenarios need that wand working. Golem data is read under the original's saved keys (HomeX/Y/Z, HomeFacing, GolemType, Decoration, Owner), as in the golem entity contracts.
e2e_actions.json: checked the three drafted trigger items, cut their targets to the blocks that matter and removed their draft marks; the other drafts there are not from this ticket.
Did not open the other contract folder. No COMMAND NEEDED.

## Resolution

### 2026-12-28T00:53:25Z · @conductor

Contract A for the tallow, straw and iron guardian golem placers: 3 files, 12 scenarios, every outlined attribute covered. Not played: the port has none of these items yet.
