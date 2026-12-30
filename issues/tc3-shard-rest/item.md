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
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a frost shard at rest keeps sinking on the client and jumps back

# thaumrust_3: a frost shard at rest keeps sinking on the client and jumps back

Seen in the game (photos every 2 ticks, a shard summoned with Motion [0,-0.3,0.6] over a floor): the shard lands, then the
client's copy sinks through the floor for about 10 ticks until only a tip shows, jumps back to where it landed and sinks again,
for all the 200 ticks it lies there. The server's position is right and does not change (`data get entity ... Pos`: 0.05 above the
floor). So the client's copy still falls (gravity or a velocity it was left with) after `meet_block` lets it rest
(`hooks/src/glue/entities/projectiles.rs`, `settles`, `landing`, `LYING_SINCE`; the renderer is `Crystals` in the same file).

In the original (EntityFrostShard#j_:143-159) a shard in the ground does not move at all: it stays 0.05 before the point it hit and
only the drawing sinks it, by 0.2 blocks over 200 ticks (RenderFrostShard#renderShard:20), while it fades.

Find why the copy moves and stop it: e.g. zero velocity and no gravity for the engine's own copy from the tick it rests (and gravity
again when the block under it goes, #j_:151-157). If the engine moves the copy whatever the server says, let the renderer hold the
place where it landed. Then check in the code whether a resting golem dart (`golems/darts.rs`) and the alumentum have the same
fault, and mend those too if they do.

Test: a hook test that a shard at rest has no velocity (and no gravity, if that is the cure) and that it falls again once its block is gone.

Acceptance
- [ ] The client's copy of a resting shard stays where it landed (say in the report what moved it).
- [ ] It falls again when the block it lies on is taken away.
- [ ] Golem dart and alumentum checked.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/shard_fade.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs, mods/thaumrust_3/hooks/tests

## Comments

### 2026-12-29T07:09:30Z · @hook-engineer

[hook-engineer] done: A resting frost shard and golem dart are now drawn, and lit, at the place they landed, whatever the client's copy does. The engine never sends a thrown entity's no-gravity flag, so that copy still falls underneath; the cure is in the renderer. Gate passes; not yet seen in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs
STATUS: done (code and unit tests; NOT checked in the running game, please repeat the photos every 2 ticks for shard and dart).

WHAT MOVED IT: the server side was already right: `lie` set zero velocity and no gravity every tick. But horizon neither sends nor applies NoGravity (metadata 5) for thrown entities: lan_entities.rs `lan_projectile_states` pushes no index 5 for K::Thrown, and remote_projectiles.rs `remote_projectile_data` applies index 5 to ProjectileKind::Arrow only. The client ticks its own copy (projectiles.rs `tick_remote`: gravity 0.03, drag 0.99, passes through blocks), so from rest it falls over a block in 10 ticks, until the server's next update puts it back. The mod cannot set the client copy's velocity or flag (entity_set_velocity refuses on a client).

HOOKS: ProjectileImpact is unchanged. entity_tick_pre -> projectiles::tick / darts::tick -> on landing, the synced attachment (frost_shard_lying, golem_dart_stuck) now also holds the landing place. register_entity_render_state_modifiers -> Sinking / Pointing -> pass on the place and the light there. register_entity_renderers -> Crystals / Look -> draw_at_rest moves the drawing from the copy's interpolated position to the landing place and sets that place's light (the copy is inside the floor, where it is dark). The original's own 0.2 block sinking and the fade are unchanged.

FALLS AGAIN: once the block's state changes the server gives the leftover speed and gravity back and removes the attachment, so the renderer follows the copy again. The rule is now `grounded`, unit tested. mod_api's FakeHost has no velocity, gravity or block-state-string support, so `lie` itself is not run in a test.

DART: had the same fault (same template, same missing flag); mended the same way. ALUMENTUM: not affected, it never rests, it is discarded and explodes on impact.

LIMITS: the engine still culls by the fallen copy's box, so a shard could vanish at the edge of the view or behind occluders for some ticks; hitboxes (F3+B) also still show the fall. A shard or dart already at rest in a save made before this change has no place stored: its attachment fails to decode, so until it despawns it is drawn without its rest data (a shard does not fade, a dart loses its stuck direction).

GAPS: see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; new tests a_shard_at_rest_has_no_speed_or_gravity_until_its_block_is_gone, a_shard_at_rest_is_drawn_where_it_landed_however_far_its_copy_fell, a_place_of_rest_saves_and_loads pass.

## Resolution

### 2026-12-29T07:09:30Z · @conductor

A resting frost shard and golem dart are now drawn, and lit, at the place they landed, whatever the client's copy does. The engine never sends a thrown entity's no-gravity flag, so that copy still fal
