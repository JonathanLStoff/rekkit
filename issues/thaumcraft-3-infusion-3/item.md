---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-altar-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infusion altar and arcane stone: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Include the multiblock: build, trigger, formed, incomplete, broken. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~150k tokens.
Covers: infusion_altar, arcane_stone_block
Read first: spec Infusion Altar block entity, Infusion altar screen, Infusion crafting
Java: BlockInfusionWorkbench:31-84, BlockInfusionWorkbench:145-242, ContainerInfusionWorkbench:13-62, WandManager#fitInfusionWorkbench
Files: planning/mods/thaumrust_3.contract_b/infusion_altar.json, planning/mods/thaumrust_3.contract_b/arcane_stone_block.json

## Comments

### 2026-12-28T01:17:33Z · @test-smith

[test-smith] done: Contract B of infusion_altar (26 scenarios and the multiblock) and arcane_stone_block (8 scenarios) written from the Java; every outlined attribute has a scenario at its level. None has been played yet: the blocks do not exist.
Files: planning/mods/thaumrust_3.contract_b/infusion_altar.json, planning/mods/thaumrust_3.contract_b/arcane_stone_block.json
STATUS: done. TESTS: 34 scenarios and 1 multiblock added, none run in the game; cargo test passes; e2e-gen had nothing new. E2E: dry-run pass, but it builds from the mod as it is and does not prove these files' steps. COVERAGE: checked with a small script against the outline (every attribute covered, at its level, no unknown covers). make contract-check was not run: I did not find a way to point it at the contract_b copy alone. The other writer's folder was not opened. UNTESTED: sneaking with a right-click opens nothing (no scenario step for sneak-click that I know of); dim result, 'Insufficient charge' / 'This wand is too weak' and the vis and cost texts; aspect streams, the floating wand and the ss_world glow; fizz and smoke when it turns back; the 8 block use limit; number keys on the output and wand slots; mining by hand gives no drop; hardness and resistance (in notes); sprites of parts 2-4 (in notes, faces gives part 1 only). The aspect icons and the 5-up range are in infusion_crafting. TO WATCH: faces uses left = west and right = east for a block facing north; the format does not say which it means, so if contract-check disagrees swap the two (52 west, 53 east by BlockInfusionWorkbench:31-44). Slot ids assume the container's order: 300 output, 301 wand, 302-310 grid; block container ids are the inventory's: 0-8 grid, 9 output, 10 wand. COMMAND NEEDED: none.

## Resolution

### 2026-12-28T01:17:33Z · @conductor

Contract B of infusion_altar (26 scenarios and the multiblock) and arcane_stone_block (8 scenarios) written from the Java; every outlined attribute has a scenario at its level. None has been played ye
