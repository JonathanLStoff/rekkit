---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-tallow-water
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-5', '@thaumcraft-3-straw', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Tallow golem: fills the crucible

Choose the job when placed and save it; for a crucible, fetch water and pour it in through the crucible's own fill function. Done: the crucible scenario passes. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: tallow_golem
Read first: spec Engine support, Tallow golem entity
Java: EntityGolemTallow#setup, AIFillCrucible#a, AIFillCrucible#c, AIGatherWater#a, AIGatherWater#c, AIGotoWater#a
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/water.rs

## Comments

### 2026-12-28T17:45:35Z · @hook-engineer

[hook-engineer] done: A tallow golem placed on a crucible fetches marked water in its bucket and pours it in with the crucible's own fill function. Compiled and unit tested; no scenario was played.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/water.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: EntityPart::register_goals -> water::register -> goal golem_go_to_water, priority 3, walks to marked water. EntityPart::general_entity_tick -> takes a source block or 1000 mB from a marked tank, pours into the crucible (crucible::edit + Crucible::pour_bucket). entity_leave_level -> water::left -> drops the golem's note.
The job is chosen at placing and saved by body.rs, which existed already (job_at, GolemState::tallow_job); water.rs only acts on the crucible job.
GAPS: none in horizon.
CHECK: make check-mods pass, make agent-gate pass, clippy --all-targets clean, cargo test golems:: 70 passed (8 in water.rs).
NOT VERIFIED: the crucible scenarios were not played in the game (step 8).
NOT READ: AIGotoWater#findPossibleWater. My first call for it was cancelled before it printed, and the hook then refused the same call as already shown; I did not work around it. The choice of water uses tc::marker::nearest_water, water_beside and walk_range, which already existed, and was not compared with that method again. The random steps after a walk that got nowhere follow supply.rs, not a reading of AIGotoWater.
DIFFERENCES from the Java: a tank must give a whole bucket (AIGatherWater#c takes any amount); the marker lists only tanks with 1000 mB anyway. Flowing water next to a marker is ignored, as the original takes only the still block.

## Resolution

### 2026-12-28T17:45:35Z · @conductor

A tallow golem placed on a crucible fetches marked water in its bucket and pours it in with the crucible's own fill function. Compiled and unit tested; no scenario was played.
