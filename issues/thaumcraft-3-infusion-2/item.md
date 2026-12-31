---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-altar-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infusion altar and arcane stone: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Include the multiblock: build, trigger, formed, incomplete, broken. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~150k tokens.
Covers: infusion_altar, arcane_stone_block
Read first: spec Infusion Altar block entity, Infusion altar screen, Infusion crafting
Java: BlockInfusionWorkbench:31-84, BlockInfusionWorkbench:145-242, ContainerInfusionWorkbench:13-62, WandManager#fitInfusionWorkbench
Files: planning/mods/thaumrust_3.contract/infusion_altar.json, planning/mods/thaumrust_3.contract/arcane_stone_block.json

## Comments

### 2026-12-28T01:16:31Z · @test-smith

[test-smith] done: Contract A written for arcane_stone_block (7 scenarios) and infusion_altar (20 scenarios and the multiblock). contract-check lists nothing for them except that the port does not have the blocks yet.
Files: planning/mods/thaumrust_3.contract/arcane_stone_block.json, planning/mods/thaumrust_3.contract/infusion_altar.json
STATUS: done
TESTS: 27 scenarios and 1 multiblock added. None has been played or seen to fail: the blocks are not in the port yet. cargo test passes (no Rust test added); test-gaps names neither block; e2e-gen added nothing.
E2E: dry-run pass.
UNTESTED: (1) sources 5 blocks below the altar: the scenario floor is in the way, only +5 and +6 up are tested. (2) Sneak-right-click not opening the screen (BlockInfusionWorkbench#a:201): no step sneaks while clicking. (3) Number keys over the output or wand slot: no step presses a key over a slot. (4) Streams, floating wand, smoke, fizz, and the vis texts and warnings of the screen. The aspect icons are covered by infusion_crafting.json in this folder. (5) The vis discount from worn gear at the altar. (6) Hardness and resistance values.
ASSUMPTIONS TO CHECK WHEN COMPARING: faces of infusion_altar are part 1; I read left as west (52) and right as east (53), as the format does not say which. All four parts by compass side are in facts.part_faces. Menu slot ids: 300 output, 301 wand, 302-310 grid; block container ids 0-8 grid, 9 output, 10 wand, as arcane_worktable.json in this folder uses them.
FROM THE JAVA, NOT IN THE SPEC: a wand shift-clicked from the hotbar goes to the main inventory, not the wand slot; only one from the main inventory goes into the slot (ContainerInfusionWorkbench#b:87-100). Without the north-west stone, the south-west square is tried before the north-east one (WandManager#createInfusionWorkbench:243-245). Right-clicking the output takes the whole result (ContainerInfusionWorkbench#a:121-127). Each of these has a scenario.
No COMMAND NEEDED. I did not open the other contract folder. The generator is target/ts_infusion2/gen.py (not committed).

## Resolution

### 2026-12-28T01:16:31Z · @conductor

Contract A written for arcane_stone_block (7 scenarios) and infusion_altar (20 scenarios and the multiblock). contract-check lists nothing for them except that the port does not have the blocks yet.
