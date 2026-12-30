---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-metal-nuggets-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Tin, silver and lead nuggets: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. These nuggets are another mod's: mark them shared_with as the outline does, and test only that the crucible recipe is there when the metal is and absent when not. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~126k tokens.
Covers: tin_nugget, silver_nugget, lead_nugget
Read first: spec Nuggets, clusters and food
Files: planning/mods/thaumrust_3.contract/tin_nugget.json, planning/mods/thaumrust_3.contract/silver_nugget.json, planning/mods/thaumrust_3.contract/lead_nugget.json

## Comments

### 2026-12-28T02:38:37Z · @test-smith

[test-smith] done: Contract A for the tin, silver and lead nuggets: 3 files, 6 scenarios; written and schema-checked, not yet played live (the port has no crucible yet).
Files: planning/mods/thaumrust_3.contract/tin_nugget.json, planning/mods/thaumrust_3.contract/silver_nugget.json, planning/mods/thaumrust_3.contract/lead_nugget.json
STATUS: done. TESTS: 6 scenarios added (2 per nugget), none run live. cargo test passes (1 existing test, none of mine). E2E: the dry run printed its [OK] audit line; e2e-gen added nothing. contract-check MOD=thaumrust_3 exits 1: its output names none of these three items; what I saw of it is content not yet in the port and four multiblocks reported with 'build'. Recipes from Config:1828-1838: 3 nuggets for 3 metal + 1 crystal (tin) / exchange (silver) / void (lead), 5 vis. Metal present: 6 metal + 2 of the other aspect give 6 nuggets and no iron nuggets, run 'with' rustpower_2 (tin, silver) or thermal_expansion (lead). Metal absent: 3 metal + 1 falls to TRANSIRON (Config:1840) and gives 2 iron nuggets. UNTESTED / limits: scenarios have 'with' but the documented format has no way to require a mod to be missing, so the absent scenario accepts iron or the metal's nugget; it proves absence only where no loaded mod supplies the metal (thaumrust_3 alone). The vis cost is not measured (creative does not spend it, WandManager:40). ASSUMPTIONS to check on the first live run: research keys are given as in the Java (TRANSTIN, TRANSSILVER, TRANSLEAD); @p reaches the test player; the cleared inventory puts the picked-up nuggets in slot 0. COMMAND NEEDED: none. I did not open the other contract folder. While looking up the shared ids I searched planning/mods and read thermal_expansion's lead_nugget contract.

## Resolution

### 2026-12-28T02:38:38Z · @conductor

Contract A for the tin, silver and lead nuggets: 3 files, 6 scenarios; written and schema-checked, not yet played live (the port has no crucible yet).
