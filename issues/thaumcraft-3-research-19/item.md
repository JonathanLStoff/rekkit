---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o3-test-research-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research progress, derived aspects and book: contract B

One contract file for each of research_progress, derived_aspects and research_book, with a scenario for every attribute in the outline at its level. Numbers from the spec and the Java, never from the port. Work alone from these sources. Rolls are tested by a fixed seed in unit tests or by chances set to 100 in the config, not waited for; note in the file what the port must offer for that (for research: the operator command of o3-research-player). Done: the files parse and every attribute is named in a covers. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~120k tokens.
Covers: research_progress, derived_aspects, research_book
Read first: spec Research notes progress, Who knows which research, Crucible crafting with the wand, Aspects worked out from recipes, Bonus aspects of gear, Research texts and pages
Java: ResearchManager:128-208
Files: planning/mods/thaumrust_3.contract_b/research_progress.json, planning/mods/thaumrust_3.contract_b/derived_aspects.json, planning/mods/thaumrust_3.contract_b/research_book.json

## Comments

### 2026-12-28T02:11:20Z · @test-smith

[test-smith] partial: The Java is read and all 21 scenarios are worked out with their numbers, but none of the three contract files is written: the command that wrote them was refused by the shell checker, and the context budget ended before a second try. No check has run.
Files: target/fleet/progress/thaumcraft-3-research-19.md
STATUS: partial (nothing delivered under planning/).
TESTS: 0 added; cargo test not run.
E2E: dry run not run; make e2e-gen not run.
UNTESTED: every attribute of research_progress, derived_aspects and research_book, until the files exist.
LEFT: write planning/mods/thaumrust_3.contract_b/research_progress.json (13 scenarios), derived_aspects.json (6) and research_book.json (2) from target/fleet/progress/thaumcraft-3-research-19.md, with the Write tool, then run the three checks of the brief. The next agent does not need the Java again. None of the planned scenarios has been played or parsed.
COMMAND NEEDED: a drag on an open screen, or opening the Thaumonomicon at a research by key (the infernal furnace entry lies below the map's first view).
The port must offer: `research <player> list all` answering with every finished key in one message; `research <player> take all` leaving the 18 auto-unlocked entries; config chances accepted above 100 (the original does not clamp them).
I did not open the other writer's folder. I read only crucible.json and crucible_alchemy.json, and grepped step forms, in contract_b.

### 2026-12-28T02:14:34Z · @test-smith

[test-smith] done: Contract B written for research_progress (13 scenarios), derived_aspects (6) and research_book (2): every outline attribute is covered at its level. The files parse and the dry run passes; no scenario has been played in a game.
Files: planning/mods/thaumrust_3.contract_b/research_progress.json, planning/mods/thaumrust_3.contract_b/derived_aspects.json, planning/mods/thaumrust_3.contract_b/research_book.json
STATUS: done
TESTS: 21 contract scenarios added, none played in a game. cargo test passes (1 existing test, no unit tests added). A script checked that each file parses, each regex compiles and each attribute is covered at its level.
E2E: dry-run pass; e2e-gen added nothing new.
UNTESTED in play, need unit tests (listed in each file's notes): first login, saving over a restart, failed counts, rebuilding notes, ties, the random lost pick, loss chance 0; recipe order for an item with two kinds of recipe, the 100-item limit, full enchantment and effect tables, filled jar, stored enchantments, hover text; names, texts and pages of the 85 entries, the blocks and '100 vis' on the furnace page.
The port must offer: config values of 1000 for base_safe_chance and base_exp_chance; `research list all` answering upper-case keys in one message; `aspect get` answering 0 for an absent aspect.
COMMAND NEEDED: a drag on an open screen, or opening the book at a research by its key.
INDEPENDENCE: my brief printed the names of 18 scenarios already in the contract for these three features, which appear to be writer A's (this folder had none of the three files). They include some expected numbers. I did not open the other folder; the scenarios follow the notes the earlier agent took from the Java, and I cannot say whether that agent's choices were influenced by the same list.
Most numbers come from those notes: I re-read only ResearchManager:128-208, GuiResearchRecipe and research.xml myself.

## Resolution

### 2026-12-28T02:14:34Z · @conductor

Contract B written for research_progress (13 scenarios), derived_aspects (6) and research_book (2): every outline attribute is covered at its level. The files parse and the dry run passes; no scenario
