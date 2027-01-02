---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o1-contract-research-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries and notes: contract A

Write the contracts from the Java and the spec: a scenario for each attribute at its level, with the numbers of the section. The Flying Carpet and the Rod of the Nine Hells are deferred: leave them out. Done: make contract-check has no complaint about the shape of these files. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~110k tokens.
Covers: research
Read first: spec Research entries, Research notes in the hand, Research and the Thaumonomicon
Java: ResearchList:15-61, HandheldItemRenderer:140-247
Files: planning/mods/thaumrust_3.contract/research.json

## Comments

### 2026-12-28T02:03:33Z · @test-smith

[test-smith] done: Contract A for research: facts and 12 scenarios covering all 9 attributes; contract-check has no complaint about the file. The scenarios have not been played.
Files: planning/mods/thaumrust_3.contract/research.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 12 scenarios added (0 Rust tests); cargo test passes. None of the 12 has been run in the game, so none has been seen to fail or pass yet.
E2E: dry-run pass
UNTESTED in play, for unit tests: each entry's texts, the unknown key, the map bounds, the main aspect of all entries, tooltip and hover texts, sounds, the 150 ms between presses, the bonus of every block, creature and place but gold blocks, and dragging the map (no documented step does it).
Photo thresholds (min_changed, max_changed) are estimates from the original's sizes. The held-note photos use the middle of the screen, because where 26.x draws a held map is not in the Java. Check them on the first drawn run.
The scenarios need the 854x480 window at GUI scale 2, and `config set` taking effect when the table's contents next change.
The folder contract_b was not opened.
e2e_actions.json: e2e-gen added scribing_tools on a table; checked against the spec (ItemInkwell), draft mark removed. 12 other draft entries belong to other contracts and were left.

## Resolution

### 2026-12-28T02:03:33Z · @conductor

Contract A for research: facts and 12 scenarios covering all 9 attributes; contract-check has no complaint about the file. The scenarios have not been played.
