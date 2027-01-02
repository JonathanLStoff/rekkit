---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:sg-villager-profession
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-site', '@thaumcraft-3-wizard', '@thaumcraft-3-wizard-2', '@tc3-gate-contracts-merged', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wizard villager profession

Register the profession thaumrust_3:wizard with register_villager_professions, without a work block, and keep a wizard from losing it (give him experience or a level when he is made, or stop the reset). Give a function that spawns a wizard, for the tower. Done: a summoned wizard keeps his profession after a day and a chunk reload. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): the tower needs the wizard profession and three loot items registered (thaumcraft-3-tower). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: wizard_villager
Read first: spec Engine support, Wizard villager trades
Java: Thaumcraft#load
Files: mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs

## Comments

### 2026-12-28T15:33:58Z · @hook-engineer

[hook-engineer] done: Profession thaumrust_3:wizard is registered without a work block, wizards get 1 xp on joining the level so the engine does not reset them, and spawn_wizard is there for the tower. Compiled and unit tested, not played. Until thaumcraft-3-wizard-5 writes trade_set/wizard.json, the engine's source says worlds are refused with this mod.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done. HOOKS: register_villager_professions -> villager::professions -> declares thaumrust_3:wizard, no POI, trade set thaumrust_3:wizard at levels 1 to 5; entity_join_level -> villager::joined -> a minecraft:villager with our profession and xp 0 gets xp 1 (new or loaded). FUNCTION: glue::worldgen::villager::spawn_wizard(host, level, at) -> Option<EntityRef>, no caller yet, so rustc warns dead_code until the tower ticket uses it. ENGINE (source): mobs/villager_jobs.rs can_reset_profession resets only at xp 0 and level <= 1; game/world/villager_professions.rs prepare_professions returns an error for an unknown trade set. GAPS: none in horizon. CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS, at its first step, cargo fmt on src/render/lightning.rs (not this ticket's), so its later steps did not run; run by hand instead: clippy on the hooks crate finishes with warnings (in villager.rs only the unused spawn_wizard), hooks tests 289 pass and 1 fails (every_register_function_is_called, for wisp_look.rs, not this ticket's). NOT SHOWN: no scenario was played, so keeping the profession after a day and a chunk reload rests on the source and the unit tests. Contract notes left to others: the nugget offer's double weight (trade data, wizard-5) and wizard.png pixel for pixel (wizard-6) have no unit test here.

## Resolution

### 2026-12-28T15:33:58Z · @conductor

Profession thaumrust_3:wizard is registered without a work block, wizards get 1 xp on joining the level so the engine does not reset them, and spawn_wizard is there for the tower. Compiled and unit t
