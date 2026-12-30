---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:lk-contract-mobs-wands-gear-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Mobs, wands and gear: contract B

Write planning/mods/thaumrust_3.contract_b/<id>.json for the features mobs, wands, gear from the Java: for every attribute the outline gives them at least one scenario at its level that names it in covers. The blocks, items and entities themselves have their own contract files: test only what the feature adds. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~140k tokens.
Covers: mobs, wands, gear
Read first: spec Mobs and spawns, Casting wands, Casting wand actions, Repair by vis
Java: Config#initEntitySpawns, WandManager:13-88, ItemWandCasting:61-85, EventHandler:194-241
Files: planning/mods/thaumrust_3.contract_b/mobs.json, planning/mods/thaumrust_3.contract_b/wands.json, planning/mods/thaumrust_3.contract_b/gear.json

## Comments

### 2026-12-28T01:43:26Z · @test-smith

[test-smith] done: Contract B for mobs, wands and gear: 9 scenarios, every outline attribute named in covers at its level. Two attributes are only partly proven in play (config switch off, 50% discount cap). No scenario has been run live.
Files: planning/mods/thaumrust_3.contract_b/mobs.json, planning/mods/thaumrust_3.contract_b/wands.json, planning/mods/thaumrust_3.contract_b/gear.json
STATUS: done
TESTS: 9 scenarios added (mobs 3, wands 3, gear 3), none played, so none has been seen to fail or pass. cargo test: pass (1 test, nothing of these features).
E2E: dry-run pass, but its step count is 61021 with and without these files, so it does not seem to read contract_b and says nothing about them. A separate script checked them: coverage and level of each attribute, saved names, step shapes against the other contract_b files, ids against the outline.
UNTESTED: (1) mobs 'a config switch turns each of the two spawns off': its scenario proves only the defaults (both on); switching off needs a command or a unit test. (2) wands 'worn discounts add up to 50% at most': all wearable discounts total 10, so the scenarios prove the sum and the cap needs a unit test. (3) Spawn weights 6 and 10, group size 1 and Repair periods above level 2 are facts only, for unit tests.
COMMAND NEEDED: turn spawn_angry_zombies and spawn_fire_bats off and on in a running game.
The spawn scenarios are slow (3625, 2165 and 5765 ticks of waiting) and depend on random spawns. The other contract folder was not opened. The generator script target/fleet/progress/thaumcraft-3-mobs-2_gen.py is scratch and can be deleted.

## Resolution

### 2026-12-28T01:43:27Z · @conductor

Contract B for mobs, wands and gear: 9 scenarios, every outline attribute named in covers at its level. Two attributes are only partly proven in play (config switch off, 50% discount cap). No scenario
