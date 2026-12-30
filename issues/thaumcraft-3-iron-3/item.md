---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-accessories-b-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Iron guardian accessories: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~126k tokens.
Covers: golem_dart_launcher, golem_visor, golem_iron_plating
Read first: spec Golem cores and accessories, Golem base entity, Iron golem guardian entity
Files: planning/mods/thaumrust_3.contract_b/golem_dart_launcher.json, planning/mods/thaumrust_3.contract_b/golem_visor.json, planning/mods/thaumrust_3.contract_b/golem_iron_plating.json

## Comments

### 2026-12-28T01:19:44Z · @test-smith

[test-smith] done: Contract B for the Dart Launcher, Visor and Iron Plating: 3 files, 8 scenarios, every outlined attribute covered. Written from the Java; not yet played in the game.
Files: planning/mods/thaumrust_3.contract_b/golem_dart_launcher.json, planning/mods/thaumrust_3.contract_b/golem_visor.json, planning/mods/thaumrust_3.contract_b/golem_iron_plating.json
STATUS: done
TESTS: 8 scenarios added, none played (the port has no golems yet), so none has been seen to fail or pass. cargo test passes (1 existing test; none added).
E2E: dry-run pass; e2e-gen added nothing new. I did not confirm that the dry run reads contract_b. The covers texts were compared with the outline and match.
UNTESTED: dart rate (first after 15 ticks, then every 30), dart range (12) and spread, the shoot sound, the Visor's player-only loot (only its experience is tested), the armour cap of 20. They are in 'use' where they matter, but have no scenario: the rate and spread need sampling a dart in flight, the loot is random, and the accessories reach only 13 armour.
Choices: 'name' is 'Accessory: <name>' from ItemGolemDecoration#l; 'durability' is left out because it is null. 'Only on an iron guardian' is tested on a straw golem because it opens no screen (EntityGolemStraw#a passes -1). The guardian is placed against a stone that is then removed, since a full block there would block its line of sight. The perception core is set with custom_data={core:3}, the form already used in contract_b.
The walking-speed limits (0.75 to 0.96 around 0.88) are my tolerance, not a Java number.
Java detail: AIDartAttack is built as a field initialiser, before golemType is set, so the speed core's 20-tick rate and the perception core's 16-block range never apply: always 30 ticks and 12 blocks. The perception core's 3.5 spread does apply.
I did not open or see the other contract folder.

## Resolution

### 2026-12-28T01:19:44Z · @conductor

Contract B for the Dart Launcher, Visor and Iron Plating: 3 files, 8 scenarios, every outlined attribute covered. Written from the Java; not yet played in the game.
