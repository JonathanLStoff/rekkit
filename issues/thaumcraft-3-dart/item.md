---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-darts
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-10', '@thaumcraft-3-golem-9', '@thaumcraft-3-iron', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Dart Launcher and golem darts

The ranged goal the Dart Launcher adds, the dart with its damage, and its renderer. Done: the dart scenarios of both entities pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): Frost shard and golem dart carrier items must not be throwable by players (frost-shard-golem); Renderers for frost_shard, golem_dart and alumentum projectiles (renderers-frost-shard). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: iron_golem_guardian, golem_dart
Read first: spec Engine support, Iron golem guardian entity, Golem dart entity
Java: AIDartAttack#a, AIDartAttack#e, EntityGolemWarrior#attackEntityWithRangedAttack, EntityDart#EntityDart, RenderDart#renderArrow
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs

## Comments

### 2026-12-28T18:09:28Z · @hook-engineer

[hook-engineer] done: Dart Launcher goal, golem dart (flight, damage, sticking, no pickup) and its renderer written and wired; compiled and unit tested, not played.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md, planning/mods/thaumrust_3.engine/render.md
STATUS: done. No scenario was played: the contract scenarios of golem_dart and iron_golem_guardian are still to run in step 8.
HOOKS: EntityPart register_goals (priority 2, before the melee goal's 3) -> golem_shoot -> walks, looks, first dart after 15 ticks in sight, then every 30, within 12 blocks, not started nearer than sqrt(10). EntityPart general_entity_tick -> summons the dart (speed 1.6, spread 7 or 3.5, damage 0.4 x strength), sets its owner, plays golemironshoot. entity_tick_pre -> the arrow's flight, hits (ceil(speed x damage)), sticking in blocks for 1200 ticks. projectile_impact -> cancels the engine's own hits. entity_leave_level -> forgets the shooter. client_tick_post -> five smoke particles. register_entity_renderers and register_entity_render_state_modifiers -> RenderDart's model with vanilla's arrow texture. ItemPart use_item -> the golem_dart carrier item cannot be thrown.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; clippy clean; unit tests pass.
DIFFERENCES from the original: the goal asks for a new path every 5 ticks, not every tick; it stops at once when its target dies; a dart loosened by a changed block falls from rest without the small random push; the count of arrows stuck in a victim is not raised; the smoke's spread is a triangular draw, not a gaussian one. The guardian swings its off hand for the original's left arm timer.
TO WATCH IN PLAY: that a thrown type keeps the summoned `damage` key until its first tick (from the reference), the dart's direction and texture, and the hand-over from darts to blows.

## Resolution

### 2026-12-28T18:09:28Z · @conductor

Dart Launcher goal, golem dart (flight, damage, sticking, no pickup) and its renderer written and wired; compiled and unit tested, not played.
