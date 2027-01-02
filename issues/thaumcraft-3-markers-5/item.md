---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-markers3-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Markers 3 of 3: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. These differ only in colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~90k tokens.
Covers: blue_marker, brown_marker, green_marker, red_marker, black_marker
Read first: spec Marker block entity
Java: BlockMarker:11-46, BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: planning/mods/thaumrust_3.contract/blue_marker.json, planning/mods/thaumrust_3.contract/brown_marker.json, planning/mods/thaumrust_3.contract/green_marker.json, planning/mods/thaumrust_3.contract/red_marker.json, planning/mods/thaumrust_3.contract/black_marker.json

## Comments

### 2026-12-28T01:31:43Z · @test-smith

[test-smith] done: Contract A written for the blue, brown, green, red and black markers: fields plus one scenario for each of their two attributes (10 scenarios).
Files: planning/mods/thaumrust_3.contract/blue_marker.json, planning/mods/thaumrust_3.contract/brown_marker.json, planning/mods/thaumrust_3.contract/green_marker.json, planning/mods/thaumrust_3.contract/red_marker.json, planning/mods/thaumrust_3.contract/black_marker.json
STATUS: done. TESTS: 10 scenarios added, none played live: the blocks and the stone golem are not in the port yet. cargo test passes (no Rust tests added). E2E: dry-run pass; e2e-gen added nothing. CONTRACT-CHECK: exits 1 for the whole mod because nothing is ported yet; for these five its only line is 'in the contract, not in the port'. UNTESTED: the tinted overlay (sprite 65 in the marker's colour) has no contract field and is only in notes; hardness and resistance are only in notes; jars and water beside a marker are not in these blocks' attributes. The marker stands on a different side of the chest in each file (east, south, west, under, on top). The red one, with its chest a block up on the marker, relies on the golem's path ending next to a raised chest: allowed by the Java's distance limits (squared distance 5 to the chest, under 10 to the marker) but I did not read the path finder. I followed the layout of the sibling cyan and purple marker files in this same copy, checked against the Java; contract_b was not opened. Unlike those siblings, these also check that the home chest is empty after the marker is removed, so a dead or stuck golem cannot pass. target/fleet/progress/gen_markers5.py is a leftover generator that was never run (running it needed approval); it can be deleted.

## Resolution

### 2026-12-28T01:31:43Z · @conductor

Contract A written for the blue, brown, green, red and black markers: fields plus one scenario for each of their two attributes (10 scenarios).
