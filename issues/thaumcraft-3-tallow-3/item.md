---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-tallow-essence
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-6', '@thaumcraft-3-tallow-2', '@thaumcraft-3-warded-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Tallow golem: empties the alembic

For an alembic: take essentia, fill jars, else carry phials to marked containers, and fetch glass phials, reusing the provide and supply goals. Done: the alembic scenario passes. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~160k tokens.
Covers: tallow_golem
Read first: spec Engine support, Tallow golem entity
Java: AIEmptyAlembic#a, AIEmptyAlembic#c, AIGotoJar#a, AIPlaceInJar#a, AIPlaceInJar#c
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/essence.rs

## Comments

### 2026-12-28T17:51:11Z · @hook-engineer

[hook-engineer] done: The tallow golem at an alembic fills glass phials from the alembics around its crucible, pours them into marked jars, else puts them in marked containers, and fetches new glass phials. Compiled and unit tested, not played in game.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/essence.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: entity_part (thaumrust_3:tallow_golem) general_entity_tick -> essence::tick -> fills, pours, puts, takes; register_goals -> AtContainer (1), GoToWork (3) -> stand or walk; entity_leave_level -> essence::left -> forgets the golem's note.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; clippy clean; 11 unit tests of essence.rs pass (16 or 32 phials by core, whole phials of 8 only, aspect match, jar order, colours, container room, fetching). The scenarios were NOT played: that is step 8.
Reuse: the order rules (missing_phials, take_supply) and the marker rules are the shared ones of the tc crate. The goals and plans of supply.rs and provide.rs are private and tied to their own notes, so essence.rs has its own walking goal and its own copy of the lid, stands_still and step_aside helpers.
Differences from the Java: among equally suitable jars it goes to the nearest (the original takes the last in hash order); it looks every 5 ticks, so it fills one phial per 5 ticks (the original about every 3); the original's one second pause after pouring is left out.
The thaumcraft.dw sound of a sonic screwdriver in its hands (EntityGolemTallow#updateCarried:134-143) is not in this ticket and was not looked for.

## Resolution

### 2026-12-28T17:51:12Z · @conductor

The tallow golem at an alembic fills glass phials from the alembics around its crucible, pours them into marked jars, else puts them in marked containers, and fetches new glass phials. Compiled and un
