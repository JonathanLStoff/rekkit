---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-falling-goo
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-11', '@thaumcraft-3-contract-12', '@thaumcraft-3-entity', '@tc3-gate-contracts-merged', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Falling flux goo

A general entity for one falling layer of flux goo, drawn as goo, that lands by adding a layer. Offer drop_goo for the flux goo block. It lands only in goo of fewer than 8 layers or above a cell goo can fall into; anywhere else the layer is lost. Done: the falling goo scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: falling_flux_goo
Read first: spec Engine support, Falling flux goo
Java: EntityFallingFluxGoo#j_, EntityFallingFluxGooRenderer#renderEntityAt
Files: mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs

## Comments

### 2026-12-28T05:06:23Z · @hook-engineer

[hook-engineer] partial: The falling goo's rules, drop_goo and drawing are written, wired and compile (10 unit tests pass), but the goo will not fall in the game: the engine has no way to move a general entity inside its level. It must be switched to a thrown type.
Files: mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: partial (stopped by the token budget).
HOOKS: declare_general_entity + general_entity_tick -> falling_goo::tick -> takes a layer, falls, lands; register_entity_renderers, register_entity_render_state_modifiers, standalone_models, model_baking_completed -> falling_goo -> goo square facing the camera at 0.8 alpha, by terrain_model_colored on the block model thaumrust_3:block/flux_goo.
CHECK: `cargo test falling_goo` 10 of 10 pass. NOT RUN: make check-mods, make agent-gate, clippy, cargo fmt. No scenario played, nothing seen in the game.

WHY IT DOES NOT WORK (read in the engine's code, not run): EntityRef::teleport_to and move_by end in place_teleport_in_level, where `Target::General(_) => {}` does nothing (horizon-client/src/game/administration/commands/mod.rs, about 1745); entity_move_self calls move_unridden_entity, which refuses General (game/blocks/piston_push.rs:655); set_velocity is stored but general/tick.rs never applies it. teleport_to still answers true, so nothing reports the failure. As written, the entity takes its layer, hangs in its start cell and goes after 300 ticks.

WHAT IS LEFT:
1. Move the entity to a thrown type, a change from the ticket's 'general entity': data/thaumrust_3/horizon/entity_type/falling_flux_goo.json with template minecraft:snowball and item thaumrust_3:flux_goo (as frost_shard.json; not checked whether the item must be registered first). Remove declare_general_entity and the part; call falling_goo::tick from entity_tick_pre and an impact line from projectile_impact in lib.rs, both returning early for other kinds. drop_goo then uses host.summon (spawn_entity cannot make thrown types; level.dimension() gives the key).
2. Choose how it moves. (a) Return true from Pre (cancel) and teleport_to: exact, but teleport also sets `previous`, so it probably looks stepped at 20 a second. (b) set_no_gravity and velocity = step / 0.99 (0.8 in water): smooth, but the engine stops it at an entity it meets even when the impact is cancelled, where the original passes through, and it seems to apply a cobweb's slowing itself, so do not apply it twice.
3. The rules (Cell, Fall, lands, landed, sweep) do not depend on this choice and can stay.
4. Run fmt, clippy, check-mods and agent-gate. Correct planning/mods/thaumrust_3.engine/entities.md: it offers general entities for falling goo and lists teleport_to without this limit (not corrected yet).

For the flux goo block: call falling_goo::drop_goo(host, level, pos) from its tick when falling_goo::can_fall_into(host, level, cell below) is true. Both give a dead-code warning until then. drop_goo's signature should survive the change.

Fidelity: the fall state is not saved, as in the original, whose fallTime is not saved either. The original's world limits of y 1 and 256 became the level's own.

Leftover scratch file of mine: target/fleet/progress/goo_test.txt.

### 2026-12-28T05:09:40Z · @hook-engineer

[hook-engineer] done: The falling goo's code is complete as a thrown type that the mod steers, and 11 unit tests pass. It cannot appear in the game yet: its entity type JSON and the goo block's call are in files this role does not own. Nothing has been played.
Files: mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done (own files). No scenario played, nothing seen in the game.
HOOKS: entity_tick_pre -> falling_goo::tick -> takes a layer from its start goo, works out the fall and the landing, and gives the engine the velocity of the step. projectile_impact -> falling_goo::impact -> cancels the engine's hits. register_entity_renderers, register_entity_render_state_modifiers, standalone_models, model_baking_completed -> camera-facing goo square at 0.8 alpha.
GAPS: horizon: a general entity cannot be moved within its level.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; cargo test falling_goo 11 of 11; clippy finishes, and on this file warns only that drop_goo, drop_point and can_fall_into are unused, until the goo block calls them.

CHANGE FROM THE TICKET: a thrown type, not a general entity, because the engine cannot move a general one (read in its code by the earlier agent). declare_general_entity and falling_goo::register are gone, with their line in entities/mod.rs.
FOR THE GOO BLOCK: call falling_goo::drop_goo(host, level, pos) when falling_goo::can_fall_into(host, level, cell below) is true. The entity takes the layer itself in its first tick. drop_goo answers None while the entity type JSON is missing.
TO WATCH IN GAME (from reading the engine, not tried): the engine stops a thrown entity at a creature even when the impact is cancelled, so the fall counts from its own stored position and the entity is teleported back to it when it is off; that may look like a jerk.
FIDELITY: the fall state is not saved, as in the original. The original's limits of y 1 and 256 became the level's own.
entities.md: corrected (general types cannot be moved) and trimmed to 8,977 characters.

## Resolution

### 2026-12-28T05:09:40Z · @conductor

The falling goo's code is complete as a thrown type that the mod steers, and 11 unit tests pass. It cannot appear in the game yet: its entity type JSON and the goo block's call are in files this role
