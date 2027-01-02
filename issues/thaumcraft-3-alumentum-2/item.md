---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-projectiles
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-entity', '@thaumcraft-3-entity-3', '@thaumcraft-3-resources', '@thaumcraft-3-resources-2', '@tc3-gate-engine']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Alumentum and frost shard

Flight and impact of both, with their particles and the shard's renderer. Offer throw functions for the alumentum item, the dispenser and the Wand of Frost. Done: both projectiles' scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~170k tokens.
Covers: alumentum, frost_shard
Read first: spec Engine support, Alumentum projectile, Frost shard projectile
Java: EntityAlumentum#a, EntityAlumentum#j_, EntityFrostShard#j_, RenderFrostShard#renderShard
Files: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs

## Comments

### 2026-12-28T04:38:38Z · @hook-engineer

[hook-engineer] partial: Alumentum and frost shard are written in projectiles.rs (flight, impact, throws, shard renderer) with 13 passing unit tests; stopped by the token budget with two checks left, nothing is wired into lib.rs yet and no scenario has been played.
Files: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs
HOOKS (functions offered, none called yet; lib.rs is not mine): projectile_impact -> projectiles::impact (true = cancel) -> alumentum explodes 1.5 by the mob_griefing rule, the engine's own shard hits are cancelled. entity_tick_pre -> projectiles::tick (true = cancel) -> steers the shard, alumentum trail. dispense_item -> projectiles::dispense_alumentum. Item use -> projectiles::throw_alumentum (caller uses up the item). Wand of Frost -> projectiles::shoot_frost_shard(host, dimension, owner, potency) (caller plays thaumrust_3:ice and damages the wand). register_entity_renderers -> projectiles::renderers. register_entity_render_state_modifiers -> projectiles::render_states. register -> projectiles::register (particle keys).
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test projectiles 13 passed.
LEFT: (1) clippy: I saw only the first 60 lines of its findings for projectiles.rs, all 'never used' because nothing calls the file yet; the rest is unread. (2) Not confirmed in the engine source: that a projectile can be looked up and given a velocity inside entity_tick_pre (the projectile list may be taken out then), and that the engine moves it by exactly (v - 0.03 down) x 0.99, or 0.8 in water. The shard's whole flight rests on both. (3) No scenario played, nothing seen in game, the renderer included.
DIFFERENCES FROM THE JAVA: particles are vanilla dust sent by the server, sized by eye, not the mod's wisps and sparkles; the shard does not fade; the hit ding a player shooter hears on hitting a player is not played; a broken-loose shard starts from rest instead of a fifth or less of its last tiny step; block collision callbacks (onEntityCollided) are not run on a hit.
An unused helper script is left at target/fleet/contract_brief.py.

## Resolution

### 2026-12-28T04:56:41Z · @conductor

Code written and connected in lib.rs; what is left (clippy, undeclared files, the reload listener) is one ticket: tc3-wire-loose-ends.
