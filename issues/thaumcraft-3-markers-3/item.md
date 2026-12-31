---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-markers2-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Markers 2 of 3: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. These differ only in colour. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~90k tokens.
Covers: pink_marker, gray_marker, light_gray_marker, cyan_marker, purple_marker
Read first: spec Marker block entity
Java: BlockMarker:11-46, BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: planning/mods/thaumrust_3.contract/pink_marker.json, planning/mods/thaumrust_3.contract/gray_marker.json, planning/mods/thaumrust_3.contract/light_gray_marker.json, planning/mods/thaumrust_3.contract/cyan_marker.json, planning/mods/thaumrust_3.contract/purple_marker.json

## Comments

### 2026-12-28T01:29:12Z · @test-smith

[test-smith] done: Contract A written for the pink, gray, light gray, cyan and purple markers: block facts and two scenarios each (L3 drop, L4 golem of its colour).
Files: planning/mods/thaumrust_3.contract/pink_marker.json, planning/mods/thaumrust_3.contract/gray_marker.json, planning/mods/thaumrust_3.contract/light_gray_marker.json, planning/mods/thaumrust_3.contract/cyan_marker.json, planning/mods/thaumrust_3.contract/purple_marker.json
STATUS: done. TESTS: 10 scenarios added, none played: the blocks, the stone golem and its screen are not in the port yet. cargo test passes (no Rust test added); e2e-gen added nothing new. E2E: dry-run pass. contract-check: its only line for each of the five is 'in the contract, not in the port' (content-author), no missing field or attribute. L4: a stone golem set to the colour through its screen must fill only the chest with that marker (decoys: a chest with the next colour's marker, a chest with none), and nothing more once the marker is removed. The marker sits on top (pink, purple), south (gray), east (light gray), north (cyan) of its chest; cyan and purple pick the colour with the minus button, which also tests the wrap from -1 to 15. Layout follows yellow_marker.json of this same folder, without its default 'energy': null. The scenarios read the golem's NBT path 'Color', the name yellow_marker.json uses; I did not check it in the Java myself. contract_b was not opened. No COMMAND NEEDED. UNTESTED: the tinted overlay (sprite 65), as faces has no field for it (colour value in each file's notes); a marker below its chest; hardness and resistance; the jar and water lists of TileMarker and the furnace top/bottom rule, which are not in these blocks' outlined attributes.

## Resolution

### 2026-12-28T01:29:12Z · @conductor

Contract A written for the pink, gray, light gray, cyan and purple markers: block facts and two scenarios each (L3 drop, L4 golem of its colour).
