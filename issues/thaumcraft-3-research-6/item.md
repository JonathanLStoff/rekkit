---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-research-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research items: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: research_notes, discovery, scribing_tools, thaumonomicon
Read first: spec Research items
Java: ItemResearchNotes:28-87, ItemThaumonomicon:30-59
Files: planning/mods/thaumrust_3.contract/research_notes.json, planning/mods/thaumrust_3.contract/discovery.json, planning/mods/thaumrust_3.contract/scribing_tools.json, planning/mods/thaumrust_3.contract/thaumonomicon.json

## Comments

### 2026-12-28T02:13:07Z · @test-smith

[test-smith] done: Contract A for research_notes, discovery, scribing_tools and thaumonomicon: 13 scenarios, all 9 outlined attributes covered. None has been played yet: the items are not built.
Files: planning/mods/thaumrust_3.contract/research_notes.json, planning/mods/thaumrust_3.contract/discovery.json, planning/mods/thaumrust_3.contract/scribing_tools.json, planning/mods/thaumrust_3.contract/thaumonomicon.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 13 contract scenarios added, not run live. cargo test passes but runs 0 tests.
E2E: dry-run pass. e2e-gen added 5 entries to e2e_actions.json (not in git, shared with other tickets); the one for these items, scribing_tools[damage=50] on table, is right by ItemInkwell#onItemUseFirst:26-59. I left its draft mark, and the marks of the other tickets' entries.
contract-check: these four items are only reported as missing from the port, no attribute without a scenario.
UNTESTED in play (unit tests, said in each file's notes): the tooltips' exact texts, sounds, rarity, creative tab. The tooltip scenario only checks by photo that the name line changes at 20% and a progress line appears above a third.
CHECK ON THE FIRST LIVE RUN: photo thresholds and regions were worked out from the vanilla layout at 854 x 480, GUI scale 2, not measured. The tooltip scenario opens the inventory with key e, which no other contract uses, and hovers a slot by picking the notes up and putting them back.
FROM THE JAVA, easy to miss: after 50 uses the Scribing Tools stay as an empty tool at damage 50 and can be refilled (ResearchManager#consumeInk:248-262). That an item breaks only above its maximum damage is vanilla 1.4.7 behaviour I know, not code I read here.
No COMMAND NEEDED: Discoveries are made at the research table with config set and research give/take.
I read research.json, research_progress.json, config.json and a few other files in contract A's own folder for shapes and table steps; I did not open or see contract_b's files.

## Resolution

### 2026-12-28T02:13:07Z · @conductor

Contract A for research_notes, discovery, scribing_tools and thaumonomicon: 13 scenarios, all 9 outlined attributes covered. None has been played yet: the items are not built.
