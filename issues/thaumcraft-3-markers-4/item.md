---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-markers2-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Markers 2 of 3: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. These differ only in colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~90k tokens.
Covers: pink_marker, gray_marker, light_gray_marker, cyan_marker, purple_marker
Read first: spec Marker block entity
Java: BlockMarker:11-46, BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: planning/mods/thaumrust_3.contract_b/pink_marker.json, planning/mods/thaumrust_3.contract_b/gray_marker.json, planning/mods/thaumrust_3.contract_b/light_gray_marker.json, planning/mods/thaumrust_3.contract_b/cyan_marker.json, planning/mods/thaumrust_3.contract_b/purple_marker.json

## Comments

### 2026-12-28T01:30:55Z · @test-smith

[test-smith] done: Contract B written for the pink, gray, light gray, cyan and purple markers: fields plus one L3 and one L4 scenario each. Not validated by contract-check, which does not read contract_b; no scenario has been played.
Files: planning/mods/thaumrust_3.contract_b/pink_marker.json, planning/mods/thaumrust_3.contract_b/gray_marker.json, planning/mods/thaumrust_3.contract_b/light_gray_marker.json, planning/mods/thaumrust_3.contract_b/cyan_marker.json, planning/mods/thaumrust_3.contract_b/purple_marker.json
STATUS: done. TESTS: 10 scenarios added (2 per block), none played: the blocks do not exist yet, so none has been seen to fail or pass. cargo test passes (1 test, not about markers). E2E: dry-run pass; e2e-gen added nothing new. It does not show that the contract_b scenarios are read. CONTRACT-CHECK: the ticket's 'lists nothing missing in this copy' was NOT shown by the tool. Pointing contract_check.py --contract at the contract_b folder only answers that the outline is missing. Instead I checked that the JSON parses, that each file has the required fields (id, shape, facing, faces, gui, energy, scenarios), and that covers names both outlined attributes. INDEPENDENCE: I never opened or searched the other copy (contract/). I did read contract_b/lime_marker.json, from this same copy, for its layout, and the L4 scenario follows its approach; the colours, golem GUI arrow, carry limit (16), ranges and marker lookup were checked in the Java. DIFFERENCE from the lime sibling: two wrong-colour markers (metadata one below and one above) plus one unmarked barrel, to catch an off-by-one colour. ASSUMPTIONS: the ids stone_golem_worker and stone_golem come from the sibling contract, not from the outline; 600 ticks for one 16-item delivery over about 7 blocks is an estimate, not a Java number. The L4 scenario needs the stone golem, its GUI and the neighbouring colours (lime, blue) built. UNTESTED: the overlay sprite 65 and its tint are only in notes (faces holds one sprite per side); hardness and resistance only in notes; the jar and water lists and the 100-tick renewal are not outlined attributes of these blocks. COMMAND NEEDED: none.

## Resolution

### 2026-12-28T01:30:55Z · @conductor

Contract B written for the pink, gray, light gray, cyan and purple markers: fields plus one L3 and one L4 scenario each. Not validated by contract-check, which does not read contract_b; no scenario ha
