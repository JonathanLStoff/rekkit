---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-accessories-b-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Iron guardian accessories: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~126k tokens.
Covers: golem_dart_launcher, golem_visor, golem_iron_plating
Read first: spec Golem cores and accessories, Golem base entity, Iron golem guardian entity
Files: planning/mods/thaumrust_3.contract/golem_dart_launcher.json, planning/mods/thaumrust_3.contract/golem_visor.json, planning/mods/thaumrust_3.contract/golem_iron_plating.json

## Comments

### 2026-12-28T01:20:47Z · @test-smith

[test-smith] done: Contract A of the Dart Launcher, Visor and Iron Plating: 18 scenarios, every outlined attribute covered at level 4. Not played in the game: the items are not built yet.
Files: planning/mods/thaumrust_3.contract/golem_dart_launcher.json, planning/mods/thaumrust_3.contract/golem_visor.json, planning/mods/thaumrust_3.contract/golem_iron_plating.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done. TESTS: 18 scenarios added (6 per item); none has been run live or seen to fail, as the port has no such items yet. contract-check still exits 1 for the mod; for these three items its only finding is 'in the contract, not in the port'. cargo test passes (no Rust test added). E2E: dry-run pass (run before the draft marks of the three new stage 3 entries were removed; ItemGolemDecoration has no use on a block, so clicking stone does nothing). UNTESTED: the worn look (golem_decoration.png), the sound golemironshoot, the item's name and the Visor's player-only loot (only experience is checked). Bounds that are mine, not the Java's: the walk ratio with Iron Plating passes from 0.7 to 0.95 (Java 0.88; same reasoning as golem_bowtie.json), and the damage test uses today's armour rule. The scenarios rely on the original's saved keys Decoration and HomeX/HomeY/HomeZ, as the other golem contracts do. Did not open the contract_b folder. The files were written by target/fleet/progress/thaumcraft-3-iron-2.gen.py, a throwaway script.

## Resolution

### 2026-12-28T01:20:47Z · @conductor

Contract A of the Dart Launcher, Visor and Iron Plating: 18 scenarios, every outlined attribute covered at level 4. Not played in the game: the items are not built yet.
