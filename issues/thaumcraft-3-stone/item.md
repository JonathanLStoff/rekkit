---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-stone
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-clay', '@thaumcraft-3-markers-10', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Stone golems: distribute from the home container

Goals to take filtered items from home and put them in marked containers, by one colour or one per slot. Done: both stone golems' scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): golem work goals must call glue::blocks::marker::around (thaumcraft-3-golem-28); marker::stone_slot_color's `carrying` argument means 'has a filter', not 'carries something' (thaumcraft-3-marker-2).

Size: ~160k tokens.
Covers: stone_golem, advanced_stone_golem
Read first: spec Engine support, Stone golem entity, Advanced stone golem entity
Java: AITakeHomeInv#a, AITakeHomeInv#c, AIGotoProvideInv#a, AIPlaceProvideInv#c, AIGotoProvideInvAdv#a
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/provide.rs

## Comments

### 2026-12-28T17:24:15Z · @hook-engineer

[hook-engineer] done: Both stone golems empty their home container into marked containers, by one colour (plain) or one per filter slot (advanced). Compiled and unit tested, not played.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/provide.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. HOOKS: EntityPart::register_goals -> AtProvided (1), GoToProvide (2) -> stand at a used container, walk to the chosen one; EntityPart::general_entity_tick -> provide::tick -> every 5 ticks takes a load at home or puts it in a marked container in reach; Hooks::entity_leave_level -> provide::left -> forgets the golem's note. GAPS: none in horizon. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 FAIL, stopped at a core test of another ticket (arcane_pressure_plate), so its later steps did not run. Run by hand instead: the 14 tests of provide.rs pass; the whole hooks crate has 425 pass, 1 fail (worldgen/hilltop.rs, not ours); clippy with -D warnings fails on 7 places, none in provide.rs or golems/mod.rs; provide.rs is formatted with rustfmt. The 18 contract scenarios were NOT played. Differences from the original: a nearer full container beside the golem does not hide one with room (as in supply.rs); a home slot that gives nothing out is skipped. A load that fits nowhere stays in its hands, as in the original (no AI brings it back home). Colours come from tc::golems::supply::delivery_colors, which already treats stone_slot_color's `carrying` as 'has a filter'; markers from glue::blocks::marker::around. The contracts' notes are covered by a test of health 15, filter slots 1/3/6 and one item a slot; saving is tested in body.rs.

## Resolution

### 2026-12-28T17:24:15Z · @conductor

Both stone golems empty their home container into marked containers, by one colour (plain) or one per filter slot (advanced). Compiled and unit tested, not played.
