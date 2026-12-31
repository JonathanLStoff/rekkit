---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-markers3-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Markers 3 of 3: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. These differ only in colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~90k tokens.
Covers: blue_marker, brown_marker, green_marker, red_marker, black_marker
Read first: spec Marker block entity
Java: BlockMarker:11-46, BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: planning/mods/thaumrust_3.contract_b/blue_marker.json, planning/mods/thaumrust_3.contract_b/brown_marker.json, planning/mods/thaumrust_3.contract_b/green_marker.json, planning/mods/thaumrust_3.contract_b/red_marker.json, planning/mods/thaumrust_3.contract_b/black_marker.json

## Comments

### 2026-12-28T01:30:55Z · @test-smith

[test-smith] done: Contract B written for the blue, brown, green, red and black markers: all fields and both attributes covered, two scenarios each. The scenarios have not been played, as the port has no markers yet.
Files: planning/mods/thaumrust_3.contract_b/blue_marker.json, planning/mods/thaumrust_3.contract_b/brown_marker.json, planning/mods/thaumrust_3.contract_b/green_marker.json, planning/mods/thaumrust_3.contract_b/red_marker.json, planning/mods/thaumrust_3.contract_b/black_marker.json
STATUS: done
TESTS: 10 scenarios added (2 per marker), none played live and none seen to fail yet; cargo test passes (1 existing test, none added)
E2E: dry-run pass; e2e-gen added nothing new
CONTRACT-CHECK: it reads only <id>.contract, so it was run on a scratch copy of these five files with the outline (target/fleet/markers6). For these five it lists only 'in the contract, not in the port'; no missing field or attribute.
UNTESTED: (1) the tint of ss_core.png#65 over #64: 'faces' holds one sprite per face, so the colour of each marker is only in the notes. (2) hardness 2.5 and resistance 10: in the notes. (3) a furnace (anr) counts only above or below the marker: played by white_marker in this copy, same code for every colour. (4) jars and water beside a marker: not in these blocks' outlined attributes.
METHOD: the layout and the golem scenario follow the marker files already in contract_b (pink, white and yellow were read). The golem numbers were checked in the Java: start colour -1, left arrow at 139,10 (8x8) wrapping -1 to 15, maxCarried 16, match on the marker's metadata. These five use the left arrow (1 to 5 clicks), where pink uses the right one. The 600-tick waits are a chosen allowance taken from those files, not a number from the Java.
The other copy (thaumrust_3.contract) was not opened. No COMMAND NEEDED.

## Resolution

### 2026-12-28T01:30:55Z · @conductor

Contract B written for the blue, brown, green, red and black markers: all fields and both attributes covered, two scenarios each. The scenarios have not been played, as the port has no markers yet.
