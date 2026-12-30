---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o1-contract-research-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries and notes: contract B

Write the contracts from the Java and the spec: a scenario for each attribute at its level, with the numbers of the section. The Flying Carpet and the Rod of the Nine Hells are deferred: leave them out. Done: make contract-check has no complaint about the shape of these files. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~110k tokens.
Covers: research
Read first: spec Research entries, Research notes in the hand, Research and the Thaumonomicon
Java: ResearchList:15-61, HandheldItemRenderer:140-247
Files: planning/mods/thaumrust_3.contract_b/research.json

## Comments

### 2026-12-28T02:07:31Z · @test-smith

[test-smith] done: Contract B for research written: 85 entries and the screen, press, bonus, popup and hand-note numbers in facts, 10 scenarios covering all 9 attributes. None played: the port's research does not exist yet.
Files: planning/mods/thaumrust_3.contract_b/research.json
STATUS: done
TESTS: 10 scenarios added, none run in a game, so none has been seen to fail or pass; cargo test passes (it tests nothing of research).
E2E: dry-run pass; e2e-gen added nothing. contract-check names only thaumrust_3.contract in its messages and said nothing about this file, so it probably does not read contract_b. I checked myself that the JSON is valid, that every covers text and level matches the outline, and the entry count, the 18 auto-unlocks and the map bounds.
UNTESTED in play (unit tests): values of the 85 entries, main aspect with ties and unknown key, map bounds, order of the bonus blocks, tooltips, sounds. The two level-1 scenarios are thin: one shows a finished key is listed, the other only that notes appear, not their tint. Photo scenarios (map, pages, popup, hand) show that a screen changed or stayed, not what it says; their regions and max_changed 20 are estimates to confirm on the first run.
ASSUMPTIONS: config set base_safe_chance accepts 1000 (the press code does not bound it), which makes presses deterministic; a port that clamps to 100 makes them flaky. research <player> accepts @p; research give queues the popup as finishing does. The bonus block names in facts are deobfuscated by inference; facts.bonus.blocks is not every row of TileResearchTable:324-412. The entry table was parsed from Config#initResearch:2158-2785 by a throwaway script in target/fleet/tmp.
COMMAND NEEDED: read a research entry by key; give research notes of a key at a given progress; read a research table's offered aspects and bonuses.
I did not open thaumrust_3.contract, but contract-check VERBOSE printed lines about it (untested attributes of blocks and items, one multiblock line); none was about this feature.

### 2026-12-28T02:08:03Z · @test-smith

[test-smith] done: Contract B for research written: 85 entries and the screen, press, bonus, popup and hand-note numbers in facts, 10 scenarios covering all 9 attributes. None played: the port's research does not exist yet.
Files: planning/mods/thaumrust_3.contract_b/research.json
CORRECTED REPORT: replaces the one collected at 21:07:30, whose contract file lacked part of the bonus block table. The follow_ups are the same four; do not file them twice.
STATUS: done
TESTS: 10 scenarios added, none run in a game, so none has been seen to fail or pass; cargo test passes (it tests nothing of research).
E2E: dry-run pass; e2e-gen added nothing. contract-check names only thaumrust_3.contract in its messages and said nothing about this file, so it probably does not read contract_b. I checked myself that the JSON is valid, that every covers text and level matches the outline, and the entry count, the 18 auto-unlocks and the map bounds.
UNTESTED in play (unit tests): values of the 85 entries, main aspect with ties and unknown key, map bounds, order of the bonus blocks, tooltips, sounds. The two level-1 scenarios are thin: one shows a finished key is listed, the other only that notes appear, not their tint. Photo scenarios (map, pages, popup, hand) show that a screen changed or stayed, not what it says; their regions and max_changed 20 are estimates to confirm on the first run.
ASSUMPTIONS: config set base_safe_chance accepts 1000 (the press code does not bound it), which makes presses deterministic; a port that clamps to 100 makes them flaky. research <player> accepts @p; research give queues the popup as finishing does. facts.bonus.blocks now has all 44 rows of TileResearchTable:324-412 in order; their names are worked out from obfuscated fields, so confirm them. The entry table was parsed from Config#initResearch:2158-2785 by a throwaway script in target/fleet/tmp.
COMMAND NEEDED: read a research entry by key; give research notes of a key at a given progress; read a research table's offered aspects and bonuses.
I did not open thaumrust_3.contract, but contract-check VERBOSE printed lines about it (untested attributes of blocks and items, one multiblock line); none was about this feature.

### 2026-12-28T02:08:03Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-research-11: Error: validation: issue thaumcraft-3-research-11 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T02:07:31Z · @conductor

Contract B for research written: 85 entries and the screen, press, bonus, popup and hand-note numbers in facts, 10 scenarios covering all 9 attributes. None played: the port's research does not exist
