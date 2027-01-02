---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-mirror-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Magic mirror: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~110k tokens.
Covers: magic_mirror
Read first: spec Magic Mirror block entity
Java: BlockMirror:88-115, BlockMirror:215-236, BlockMirrorItem:16-65, TileMirror#transport
Files: planning/mods/thaumrust_3.contract/magic_mirror.json

## Comments

### 2026-12-28T01:24:53Z · @test-smith

[test-smith] done: Contract A of magic_mirror written: shape, facing, faces, no GUI, no energy, and 10 scenarios covering all 9 attributes at their levels. No scenario has been played: the block is not built yet.
Files: planning/mods/thaumrust_3.contract/magic_mirror.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 10 contract scenarios added, none run in a game (the port has no magic_mirror; contract-check lists only that for it). cargo test passes, but it covers nothing of the mirror yet.
E2E: dry-run pass (it validates, it does not play). e2e-gen drafted one entry for magic_mirror; checked and its draft mark removed.
UNTESTED: links across dimensions and an unloaded dimension (a scenario runs on one patch of one dimension); the 20 tick pickup delay and the 0.15 speed (too short to read reliably between steps; only the landing place north of the mirror is checked); the tooltip 'Linked to x,y,z in <dimension>' and the destination's name on the dropped mirror (tooltips are not read by a scenario); portal sound and motes; sprites 113/114/115 and the portal field (the faces field takes one sprite a face; described in notes).
ASSUMPTIONS to check on the first run: the state property is `facing` = the side clicked, default facing=down (metadata 0); `use` takes the linked mirror from the inventory when it is the only mirror there; items summoned with NoGravity stay in the mirror's space; `give` fills hotbar slot 0 first.
Did not see contract_b. The generator used to write the file is target/fleet/magic_mirror_gen.py (scratch, not to be committed).

## Resolution

### 2026-12-28T01:24:53Z · @conductor

Contract A of magic_mirror written: shape, facing, faces, no GUI, no energy, and 10 scenarios covering all 9 attributes at their levels. No scenario has been played: the block is not built yet.
