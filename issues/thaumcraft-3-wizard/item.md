---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:sg-test-wizard-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Wizard villager and tower: contract A

Write one contract file per id from the Java: for every outlined attribute at least one scenario at its level that names it in covers. World generation is tested by placing the feature, template or structure and expecting its blocks. Take every number from the spec sections and Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~110k tokens.
Covers: wizard_villager, wizard_tower
Read first: spec Wizard tower structure, Wizard villager trades, Wizard villager look
Java: ComponentWizardTower#a, VillageManager#manipulateTradesForVillager
Files: planning/mods/thaumrust_3.contract/wizard_villager.json, planning/mods/thaumrust_3.contract/wizard_tower.json

## Comments

### 2026-12-28T02:54:40Z · @test-smith

[test-smith] done: Contract A for wizard_villager and wizard_tower: 11 scenarios, every attribute covered; checks and dry run pass, not run live.
Files: planning/mods/thaumrust_3.contract/wizard_villager.json, planning/mods/thaumrust_3.contract/wizard_tower.json
TESTS: 11 scenarios added (contract only, no unit tests). None has run in a live world, so none has been seen to fail or pass. cargo test passes; contract-check names no problem with either file (its 214 problems are in other entries); every outlined attribute has a scenario at its level.
E2E: dry-run pass; e2e-gen: nothing new.
UNTESTED: foundation, clearing and stair on uneven ground; pool weight 15 and the limit per village; the chicken nugget offer being twice as likely; wizard.png pixel for pixel; one offer at first and more as he trades (vanilla 1.4.7 code, not in the archive).
COMMAND NEEDED: place the tower as a village piece on uneven ground.
Ids chosen by the test writer, as the Java has none: template thaumrust_3:wizard_tower, table thaumrust_3:chests/wizard_tower, profession thaumrust_3:wizard.
From memory, not from the archive: the names of the five vanilla loot items (by field order from the emerald) and that Forge's getCount excludes the upper end.
planning/mods/thaumrust_3.contract_b was not opened.

## Resolution

### 2026-12-28T02:54:40Z · @conductor

Contract A for wizard_villager and wizard_tower: 11 scenarios, every attribute covered; checks and dry run pass, not run live.
