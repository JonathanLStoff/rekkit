---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: table trigger asks for scribing tools the game refuses to give

# thaumrust_3: table trigger asks for scribing tools the game refuses to give

`mods/thaumrust_3/tests/e2e_actions.json:635` has the trigger item `thaumrust_3:scribing_tools[damage=50]` for the block `table`. The game refuses it ("Item stack damage 50 was equal to or greater than maximum: 50"), so the harness's `3_select_trigger` fails on every run.

Do:
1. Remove that one trigger from `tests/e2e_actions.json` (keep the others of `table`).
2. What it meant to check is empty scribing tools used on a table. If no scenario in `planning/mods/thaumrust_3.contract/research_table.json` or `table.json` does that, add one there: two tables side by side, put the tools in a hotbar slot, empty them with `item modify entity @s container.<n> {"type":"minecraft:set_damage","damage":0.0}` (see the scenario "empty tools make no note [b]" in `scribing_tools.json`), use them on the table, and expect what the original does (read it: `make java-find DIR=assets/decompiled/Thaumcraft TEXT=itemInkwell`, then the method that turns two tables into a research table). Every scenario needs "level" (1-6) and "java".

Nothing can be played here: the conductor plays it.

Acceptance:
- [ ] no trigger in tests/e2e_actions.json gives an item with damage equal to its maximum
- [ ] empty tools on a table are covered by a scenario that names its Java lines
- [ ] `make contract-check MOD=thaumrust_3` and `make agent-gate MOD=thaumrust_3` pass

owns: mods/thaumrust_3/tests/e2e_actions.json, planning/mods/thaumrust_3.contract/research_table.json, planning/mods/thaumrust_3.contract/table.json

## Comments

### 2026-12-30T01:46:13Z · @test-smith

[test-smith] done: Removed the scribing_tools[damage=50] trigger from e2e_actions.json; added a table.json scenario for empty tools used on two tables. All checks pass; the scenario has not been played.
Files: mods/thaumrust_3/tests/e2e_actions.json, planning/mods/thaumrust_3.contract/table.json
STATUS: done
TESTS: 1 scenario added (not played); cargo test passes (20 passed, 1 ignored)
E2E: dry-run pass; e2e-gen adds nothing back; contract-check and agent-gate pass
UNTESTED: the new scenario in the game.

Play: python scripts/qa/try.py thaumrust_3 <run> '"table"', scenario 'empty scribing tools still make a research table of two tables, and are used up' (level 3). Java: ItemInkwell#onItemUseFirst:29-53 never reads the stack's damage, so empty tools make the research table and line 52 takes them. The scenario first asserts the tools are at damage 50, so it cannot pass with full tools.

Overlap: scribing_tools.json already has 'empty tools still form a research table' (level 4), nearly the same but without the damage assertion. The ticket only asked about table.json and research_table.json, neither of which had one, so I added it to table.json as told.

The other [damage=...] triggers (elemental tools, highest 1481) are below their maximum of 1500.

Neither edited file is tracked by git (git ls-files and git log show nothing for them), so git diff does not show these edits; add the files when committing.

## Resolution

### 2026-12-30T01:46:13Z · @conductor

Removed the scribing_tools[damage=50] trigger from e2e_actions.json; added a table.json scenario for empty tools used on two tables. All checks pass; the scenario has not been played.
