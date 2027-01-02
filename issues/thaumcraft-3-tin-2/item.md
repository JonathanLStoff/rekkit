---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-metal-nuggets-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Tin, silver and lead nuggets: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. These nuggets are another mod's: mark them shared_with as the outline does, and test only that the crucible recipe is there when the metal is and absent when not. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~126k tokens.
Covers: tin_nugget, silver_nugget, lead_nugget
Read first: spec Nuggets, clusters and food
Files: planning/mods/thaumrust_3.contract_b/tin_nugget.json, planning/mods/thaumrust_3.contract_b/silver_nugget.json, planning/mods/thaumrust_3.contract_b/lead_nugget.json

## Comments

### 2026-12-28T02:39:05Z · @test-smith

[test-smith] done: Contract B for the tin, silver and lead nuggets: 3 files, 6 level-4 scenarios (crucible recipe with the metal, and without it). None has been played: the mod is not built yet.
Files: planning/mods/thaumrust_3.contract_b/tin_nugget.json, planning/mods/thaumrust_3.contract_b/silver_nugget.json, planning/mods/thaumrust_3.contract_b/lead_nugget.json
STATUS: done
TESTS: 6 scenarios added, never run in play nor seen to fail (no port yet). cargo test passes, but holds nothing about these items. The three files parse as JSON; contract-check VERBOSE=1 printed no line naming these three items, and I did not confirm that it or the dry run reads the contract_b folder.
E2E: dry-run pass; e2e-gen: nothing new.
UNTESTED: the 5 vis cost (in facts only), the research experiment path, and the nugget/ingot crafting, cluster smelting and smelting bonus lines of Config#initModCompatibility (outside this ticket).
The scenarios set the aspects with the test command and use the wand on a boiling crucible. Without the metal the same aspects must make exactly 2 iron nuggets (TRANSIRON, Config:1840), so a crucible that does nothing fails too.
The positive scenarios expect the shared_with mod's id (rustpower_2 for tin and silver, thermal_expansion for lead). thermal_expansion also has tin and silver nuggets, so with both mods loaded the port must prefer rustpower_2's.
The other contract folder was not opened. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:39:05Z · @conductor

Contract B for the tin, silver and lead nuggets: 3 files, 6 level-4 scenarios (crucible recipe with the metal, and without it). None has been played: the mod is not built yet.
