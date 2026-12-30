---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-phials-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Phials, wisp essence, jar item: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: glass_phial, essentia_phial, wisp_essence, jar_of_essentia
Read first: spec Phials and wisp essence, Jar of Essentia
Java: ItemEssence:67-130, ItemJarFilledItem:22-85
Files: planning/mods/thaumrust_3.contract/glass_phial.json, planning/mods/thaumrust_3.contract/essentia_phial.json, planning/mods/thaumrust_3.contract/wisp_essence.json, planning/mods/thaumrust_3.contract/jar_of_essentia.json

## Comments

### 2026-12-28T01:55:37Z · @test-smith

[test-smith] done: Contract A for glass_phial, essentia_phial, wisp_essence and jar_of_essentia written from the Java: 10 scenarios, every outlined attribute covered at its level. Not played in game: the port has none of these items yet.
Files: planning/mods/thaumrust_3.contract/glass_phial.json, planning/mods/thaumrust_3.contract/essentia_phial.json, planning/mods/thaumrust_3.contract/wisp_essence.json, planning/mods/thaumrust_3.contract/jar_of_essentia.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 10 scenarios added (glass_phial 3, essentia_phial 3, wisp_essence 2, jar_of_essentia 2); none run in game. contract-check reports nothing on the four files except 'in the contract, not in the port'. cargo test passes (it holds none of these items' tests).
E2E: dry-run pass. e2e_actions.json: the drafts of these items checked and unmarked (essentia phial only on a warded jar; jar of essentia not on a warded jar, which takes the click itself, BlockJar#a:136-186); warded_jar added to the glass phial's targets. The other drafts in that file belong to other items and are left marked.
UNTESTED (unit tests needed, said in each file's notes): the 48 tints of the phial overlay and of the wisp essence, so the colour half of both 'exists for each of the 48 aspects' attributes is not proven by their scenarios; tooltips, so the tooltip half of 'shows its aspect and amount in name and tooltip' is not either (the scenario reads the name and the stored aspect and amount); sounds; creative tab entries. No scenario proves that the phial's overlay ss_core.png#177 is drawn: the contract's sprite has room for the base #176 only.
ASSUMPTIONS to look at first if a scenario fails on a correct port: (1) no component name is specified, so filled items are made in play (phial filled at a jar, wisp killed, jar broken) and then clicked with `use` + keep:true, which must pick the stack already in the inventory and not give a new plain one; (2) names are read from the reply of vanilla `/item replace entity ... from entity ...`, which must show the stack's display name; (3) stored aspects are matched as the lower-case EnumTag name in the stack's data, as wisp.json already does.
The contract_b folder was not opened, searched or seen. COMMAND NEEDED: none.

## Resolution

### 2026-12-28T01:55:37Z · @conductor

Contract A for glass_phial, essentia_phial, wisp_essence and jar_of_essentia written from the Java: 10 scenarios, every outlined attribute covered at its level. Not played in game: the port has none o
