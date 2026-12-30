---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-clay
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-3', '@thaumcraft-3-markers-10', '@thaumcraft-3-wood', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Clay golems: supply the home container

Goals to find a marked container holding what home lacks, take it and bring it home, with one marker colour (clay) or one per slot (advanced). Uses the golem marker block. Done: both clay golems' scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): golem work goals must call glue::blocks::marker::around (thaumcraft-3-golem-28).

Size: ~160k tokens.
Covers: clay_golem, advanced_clay_golem
Read first: spec Engine support, Clay golem entity, Advanced clay golem entity
Java: AIGotoSupplyInv#a, AITakeSupplyInv#a, AIGotoSupplyInvAdv#a, AITakeSupplyInvAdv#a
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/supply.rs

## Comments

### 2026-12-28T17:19:41Z · @hook-engineer

[hook-engineer] done: Both clay golems fetch what their home container lacks from marked containers, by one marker colour (clay) or one per slot (advanced). Compiled and unit tested; the scenarios have not been played.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/supply.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: entity_part (clay_golem, advanced_clay_golem) -> register_goals -> AtContainer 1, AtSupply 2, GoToSupply 3; general_entity_tick -> puts the load home (gather::put_home), takes from a marked container in reach, chooses the next one; entity_leave_level (lib.rs) -> supply::left. Markers come from glue::blocks::marker::around, as thaumcraft-3-golem-28 asks.
GAPS: no horizon gap found.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS and stops at arcane_pressure_plate::tests::the_sprite_follows_the_setting (another ticket's file), so its later steps did not run. Run by hand on the hooks crate instead: clippy has nothing on supply.rs (7 warnings in other files); the full test run had 411 pass and 1 fail (glue/worldgen/hilltop.rs, not this ticket's), the 12 tests of supply.rs pass. The harness dry run was not run.
NOT PLAYED: none of the 19 scenarios was run. Most at risk in play: whether the engine's way to a chest ends within reach (GoToSupply stops at 2.5 squared from its middle, the take reaches 5).
DIFFERENCES from the Java, on purpose: a nearer marked container without the item does not hide one that has it (Utils#getMarkedContainerAdjacentToEntity can leave the golem stuck there); the golem looks every 5 ticks, not every 3; it keeps to the container it is walking to; what is missing is counted again when it takes, not remembered from when it set out.

## Resolution

### 2026-12-28T17:19:41Z · @conductor

Both clay golems fetch what their home container lacks from marked containers, by one marker colour (clay) or one per slot (advanced). Compiled and unit tested; the scenarios have not been played.
