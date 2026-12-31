---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-worktable-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane worktable: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for arcane_worktable from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~100k tokens.
Covers: arcane_worktable
Read first: spec Arcane Worktable block entity, Arcane crafting
Java: ContainerArcaneWorkbench:12-117, GuiArcaneWorkbench:27-92, BlockTable:101-139, BlockTable:43-50
Files: planning/mods/thaumrust_3.contract_b/arcane_worktable.json

## Comments

### 2026-12-27T23:37:56Z · @test-smith

[test-smith] done: Contract B for arcane_worktable written from the Java: shape, facing, faces, GUI, energy and 20 scenarios; every outlined attribute has at least one at its level. No scenario has been played: the block does not exist yet.
Files: planning/mods/thaumrust_3.contract_b/arcane_worktable.json
STATUS: done
TESTS: 20 scenarios added, none run in game or seen to fail (block not built). cargo test passes (1 existing test).
E2E: dry-run pass, but it does not cover this file: it counted 6078 steps both before and after the file existed. e2e-gen added nothing. contract-check names only 'in the contract, not in the port' for arcane_worktable; I did not confirm that it reads contract_b, so I counted scenarios per attribute and level against features.json myself: all 7 covered.
SLOT ORDER: gui.slots and menu ids follow the inventory index (grid 0-8 = 300-308, output 9 = 309, wand 10 = 310), not the order ContainerArcaneWorkbench adds them (output, wand, grid). This assumes menu id 300+n is container.n, as in rustpower_2's project_table contract. One scenario clicks by pixel position instead.
SCENARIOS BEYOND THE OUTLINE, from the Java: hoppers move nothing on any side (TileMagicWorkbench getSizeInventorySide = 0); a wand used on a table makes the worktable and opens its screen (ItemWandCasting#onItemUseFirst returns false); shift-click moves a hotbar wand only to the main inventory (ContainerArcaneWorkbench:77-90); a creative player needs the vis but keeps it (WandManager#spendCharge).
UNTESTED: the drawn texts ('n vis', the cost, 'Insufficient charge', 'This wand is too weak'), the dimmed result and the wand lying on the block: drawing only, I knew no step that reads them. That a dropped wand keeps its vis (Utils#dropItems copies NBT). That the output item also drops on breaking, see the follow_up.
OTHER WRITER: I did not open or search thaumrust_3.contract/ for this block. contract-check output, which may be built from that folder, showed only problem lines, none of its contents.
Generator kept at tmp/qa/gen_worktable_b.py.

## Resolution

### 2026-12-27T23:37:57Z · @conductor

Contract B for arcane_worktable written from the Java: shape, facing, faces, GUI, energy and 20 scenarios; every outlined attribute has at least one at its level. No scenario has been played: the bloc
