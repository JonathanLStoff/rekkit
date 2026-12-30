---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-mirror-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Magic mirror: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~110k tokens.
Covers: magic_mirror
Read first: spec Magic Mirror block entity
Java: BlockMirror:88-115, BlockMirror:215-236, BlockMirrorItem:16-65, TileMirror#transport
Files: planning/mods/thaumrust_3.contract_b/magic_mirror.json

## Comments

### 2026-12-28T01:27:58Z · @test-smith

[test-smith] done: magic_mirror contract B written from the Java: shape, facing, faces, gui and energy null, and 11 scenarios covering all 9 outlined attributes. None has been played yet: the block is not in the port.
Files: planning/mods/thaumrust_3.contract_b/magic_mirror.json
STATUS: done
TESTS: 11 scenarios added, 0 played (block not in the port, so none has been seen to pass or to fail). cargo test of the crate passes, but tests nothing of the mirror.
E2E: dry-run pass; it was not shown to read contract_b. e2e-gen added nothing new.
CHECKS: make contract-check does not check this copy: it reads the main contract, and with --contract on the contract_b folder it only says the outline is missing. Coverage of this copy was checked by comparing its 'covers' with the outline's 9 attributes: none missing, none unknown.
UNTESTED: linking across dimensions, and a target dimension that is not loaded (no single patch can hold both ends); the 'Linked to x,y,z in <dimension>' tooltip and the destination-dimension fix; portal sound, dark motes and the portal surface; the outlines of the five facings other than north (in notes only); no collision; hardness; the linked mirror dropped at the player's feet when the inventory is full.
CHOICES TO COMPARE: shape is the north-facing pane [0,0,15,16,16,16], though bare metadata 0 in the Java is the ceiling one [0,15,0,16,16,16]. faces is sprite 112 on all sides; the renderer lays 113 (unlinked) or 114 (linked) over the front, which is only in notes. The scenarios assume a block state property 'facing' that points away from the support, as the crystal clusters of this copy do.
TIMING: the pickup delay of 20 is proven by counting vis between two floor mirrors over about 400 ticks, with a tolerance of 2 trips and a period of 19 to 22 ticks.
The other writer's folder was not opened. No COMMAND NEEDED. Generator kept in target/fleet/scratch/magic2_gen.py.

## Resolution

### 2026-12-28T01:27:58Z · @conductor

magic_mirror contract B written from the Java: shape, facing, faces, gui and energy null, and 11 scenarios covering all 9 outlined attributes. None has been played yet: the block is not in the port.
