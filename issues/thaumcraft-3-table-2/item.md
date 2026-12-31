---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-tables-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Table and research table: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Include the multiblock in its four rotations: build, trigger, formed, incomplete, broken. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~150k tokens.
Covers: table, research_table
Read first: spec Table and Research Table block entities, Research table bonuses, Research table screen
Java: BlockTable:43-139, ItemInkwell:26-59, ContainerResearchTable:8-43
Files: planning/mods/thaumrust_3.contract_b/table.json, planning/mods/thaumrust_3.contract_b/research_table.json

## Comments

### 2026-12-28T02:34:29Z · @test-smith

[test-smith] done: Contract B of table (4 scenarios) and research_table (17 scenarios, one multiblock in four rotations) written from the Java; all 12 outlined attributes covered at their level. Not played live: the blocks are not in the port yet.
Files: planning/mods/thaumrust_3.contract_b/table.json, planning/mods/thaumrust_3.contract_b/research_table.json
STATUS: done
TESTS: 21 scenarios + 1 multiblock added; cargo test passes (it does not run scenarios). No scenario has been run or seen to fail: the port has neither block.
E2E: dry-run pass; e2e-gen added nothing new.
CONTRACT-CHECK: for these two blocks it lists only 'in the contract, not in the port'. I did not confirm that it reads contract_b, so I compared this copy's levels and covers with the outline separately: nothing missing.
COMMAND NEEDED: none.
OTHER COPY: planning/mods/thaumrust_3.contract/ was not opened or searched. I did read finished files of contract_b (this copy) for its conventions: notes NBT as custom_data tcr, config option names, chance 1000 = every try succeeds.
ASSUMPTIONS TO CHECK LIVE: the player keeps its position for a 'use' that places a table (placement scenario); expect_data prints the notes' progress as [I; ...]; literal braces in ctl words are doubled, as in hungry_chest.json.
UNTESTED (unit tests): sneaking opens nothing, 8 block range, 150 ms button pause, failed counts, dark/light/height/weather bonuses, potion and other living bonuses, table top solid, sounds, tooltips. Drawn aspects, orbiting notes and parchment need a look at a photo. Hoppers: the partner's side cannot hold one, and what a hopper may put in the notes and paper slots is not settled by the Java (plain inventory, no hoppers in 1.4.7), so not tested.

## Resolution

### 2026-12-28T02:34:29Z · @conductor

Contract B of table (4 scenarios) and research_table (17 scenarios, one multiblock in four rotations) written from the Java; all 12 outlined attributes covered at their level. Not played live: the blo
