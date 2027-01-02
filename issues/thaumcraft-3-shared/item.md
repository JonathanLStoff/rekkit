---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-goals
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-10', '@thaumcraft-3-golem-4', '@thaumcraft-3-golem-9', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Shared golem goals: home, doors, creepers

Goals the golems share, on engine navigation: return home and face its way, open and close doors, back away from a swelling creeper, and a helper that walks to a target and gives up when it makes no progress. Done: a golem moved away walks home, through a door. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): golem goals must be named golem_.. and include the walk home from beyond five blocks (thaumcraft-3-golem-23); golems play the footstep of the block under them (thaumcraft-3-golems-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem, straw_golem, tallow_golem, iron_golem_guardian
Read first: spec Engine support, Golem base entity
Java: AIReturnHome#a, AIReturnHome#e, AIAvoidCreeperSwell#a, AIDoorInteract#a, AIOpenDoor#d
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/goals_common.rs

## Comments

### 2026-12-28T05:33:07Z · @hook-engineer

[hook-engineer] done: Shared golem goals written, wired and unit tested, not yet played in the game: walk home, doors and gates, fleeing a swelling creeper, swimming, looking about, footsteps, and the Walk helper that gives up without progress.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/goals_common.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: entity_part register_goals -> goals_common::Common -> golem_return_home, golem_flee_creeper (not the stone golems, as in the Java), golem_swim, golem_watch_player, golem_look_around; general_entity_tick -> goals_common::tick -> door navigation flags, opens and closes doors, looks for a swelling creeper, plays the step sound of the block below; entity_leave_level -> goals_common::left -> forgets the golem.
FOR THE WORK GOALS: use priorities 1 to 4, names golem_.., in a second entity_part; Walk::begin/step walks to a target and answers Arrived or GaveUp (100 ticks without entering a new block).
GAPS: the horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 10 unit tests pass; clippy has no warning in goals_common.rs.
NOT PLAYED: no scenario was run, so 'a golem moved away walks home, through a door' is shown only by compiling code and unit tests of its rules.
DIFFERENCES: (1) the ticket says a golem faces its way at home; AIReturnHome does not turn it, so it does not. (2) The path itself cannot be read, so a door is looked for at the next point of the way, one block ahead and in the golem's own block. (3) A creeper's fuse is inferred from its key 'ignited' or its running goal Swell with the target within 7 blocks and in sight. (4) Copper doors in mob_interactable_doors open too. (5) The tallow golem has one set of priorities (home 10) for both its jobs. (6) Worker golems do not refuse water (TCPathNavigate avoidsWater); they keep the engine's usual water cost.
CONTRACT NOTES: the tooltips the placers' notes ask for are not tested here: placer_tooltip is in src/golems/state.rs, which is not this ticket's; I did not check its tests.

## Resolution

### 2026-12-28T05:33:07Z · @conductor

Shared golem goals written, wired and unit tested, not yet played in the game: walk home, doors and gates, fleeing a swelling creeper, swimming, looking about, footsteps, and the Walk helper that give
