---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-research-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research items: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: research_notes, discovery, scribing_tools, thaumonomicon
Read first: spec Research items
Java: ItemResearchNotes:28-87, ItemThaumonomicon:30-59
Files: planning/mods/thaumrust_3.contract_b/research_notes.json, planning/mods/thaumrust_3.contract_b/discovery.json, planning/mods/thaumrust_3.contract_b/scribing_tools.json, planning/mods/thaumrust_3.contract_b/thaumonomicon.json

## Comments

### 2026-12-28T02:15:01Z · @test-smith

[test-smith] done: Contract B for research_notes, discovery, scribing_tools and thaumonomicon: 20 scenarios, all 9 outlined attributes named at their level. The notes tooltip is only half proven (see UNTESTED), and no scenario has been played.
Files: planning/mods/thaumrust_3.contract_b/research_notes.json, planning/mods/thaumrust_3.contract_b/discovery.json, planning/mods/thaumrust_3.contract_b/scribing_tools.json, planning/mods/thaumrust_3.contract_b/thaumonomicon.json
STATUS: done
TESTS: 20 scenarios added (research_notes 3, discovery 4, scribing_tools 9, thaumonomicon 4), none played: the items are not built. cargo test passes (1 existing test; I added no Rust tests). My own script checked that every attribute has a scenario of its level; `make contract-check` was run only with SCHEMA=1, which prints the format and validates no file.
E2E: dry-run pass; I did not check whether it reads contract_b. e2e-gen: nothing new.
UNTESTED: the notes' tooltip text (its scenario only proves the stack carries the key and progress), the Discovery and Cheat Sheet tooltips, the learn and page sounds, rarity colours: unit tests, said in each file's notes.
COMMAND NEEDED: a way to give notes or a Discovery of a given research and progress, and a way to give the cheat sheet. Until then the scenarios use forms I chose: the original NBT in custom_data (tcr: project, tags, progress, failed) and custom_data={cheat_sheet:1b}.
ASSUMED: `research @s list all` is a valid form and answers with the bare research keys; `ui` answers "screen": "playing" when no screen is open.
The scribing-tools use scenarios also depend on the crucible, the apprentice wand and the aspect, vis and config commands.
The contract format, scenario steps and some Java were not in the brief, so I looked them up, including step examples in other mods' contracts. My searches excluded the thaumrust_3 contract folders; I did not see the other writer's files.
Generator (scratch): target/fleet/gen_research_contract_b.py.

## Resolution

### 2026-12-28T02:15:02Z · @conductor

Contract B for research_notes, discovery, scribing_tools and thaumonomicon: 20 scenarios, all 9 outlined attributes named at their level. The notes tooltip is only half proven (see UNTESTED), and no s
