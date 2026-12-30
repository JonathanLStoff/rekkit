---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: four warnings at the first start in the game

The mod's first start in the game with its own code (2026-12-28) logged these; each fails the harness:
1. "an entity renderer is registered for thaumrust_3:falling_flux_goo, which is no entity type; it is left out" (3 times)
2. "an entity render-state modifier is registered for thaumrust_3:magic_item, which is no entity type; it is left out" (3 times)
   Both are general entities or are made another way: see planning/mods/thaumrust_3.engine/entities.md and render.md for how such an entity is drawn, and register the
   renderer there; if the registration is simply early, move it after the entity types.
3. "refused out-of-phase mod call: mod 'thaumrust_3' called 'create_dynamic_texture' during Setup phase": make the texture when it is first drawn (or in the hook the engine
   names for it), not in `register`/start-up. This one means something is not drawn at all now.
4. "Native entity parts asked off a game thread (horizon-worker-2): a mob built there keeps no mod goals": find which mob (one placed by our structures or worldgen, or a natural
   spawn) and give it its goals when it joins the level.
Write what you learn, in one line each, in the engine reference file concerned.
Done: none of the four can happen any more, `cargo test --locked` passes in mods/thaumrust_3/hooks.

## Comments

### 2026-12-28T15:01:52Z · @hook-engineer

[hook-engineer] partial: Warning 3 (texture made in Setup) is fixed in the hooks, not yet seen in the game. Warnings 1 and 2 will still be logged until three missing content files are added. Warning 4 comes from Horizon's chunk generation and cannot be stopped from the mod.
Files: mods/thaumrust_3/hooks/src/glue/client/ray_texture.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md, planning/mods/thaumrust_3.engine/entities.md
STATUS: blocked for warnings 1, 2 and 4; done for 3.
HOOKS: client_tick_post -> RayTexture::client_tick (glue/client/ray_texture.rs) -> makes the magic item's glow and the crystal core's rays in the first client tick with a player; a refusal is logged once per world. model_baking_completed now only looks up the goo's model. Before, the refusal also skipped the rest of that listener, so the crystal core's texture was never tried at the first bake.
WARNINGS 1, 2: horizon/entity_type/ has no falling_flux_goo.json, magic_item.json or following_item.json, so these are no entity types. The registration is not early. Tickets thaumcraft-3-add-7 and thaumcraft-3-add-8 asked for the files and are marked fixed, but the files are not there. content/data belongs to the content-author, so I did not add them.
WARNING 4: found by reading the engine, not by reproducing it. Generated chunk and structure mobs are built by vanillagen/structure_mobs.rs (spawn_generated: Mob::new), vanilla ones too, and saved into the chunk as NBT. Mob::new asks entity_parts() before it looks at the mob's type, so any mod with an entity_part can trigger it. The mob is built again with its goals when the chunk loads, so no goals should be lost and entity_join_level needs nothing. The golems need their entity parts, so the mod cannot avoid the warning.
GAPS: one horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass. cargo test --locked in hooks: 256 passed. make agent-gate MOD=thaumrust_3 FAILS at its cargo fmt step on mods/thaumrust_3/src/arcane_door.rs, which this ticket did not touch; whatever the gate runs after that has not run. hooks/src/glue/blocks/arcane_door.rs is unformatted too. The files changed here are formatted. Nothing was played in the game.

### 2026-12-28T15:03:28Z · @hook-engineer

[hook-engineer] partial: Warning 3 is fixed in the hooks (not yet seen in the game). Warnings 1 and 2 will still be logged: they need three content files a content-author must add. Warning 4 comes from Horizon's chunk generation and cannot be stopped from the mod.
Files: mods/thaumrust_3/hooks/src/glue/client/ray_texture.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md, planning/mods/thaumrust_3.engine/entities.md
STATUS: blocked for warnings 1, 2 and 4; done for 3.
The code and engine notes were written by the previous agent on this bead. This run changed no code: it checked that the three entity type files are still missing and ran the checks again.
HOOKS: client_tick_post -> RayTexture::client_tick (glue/client/ray_texture.rs) -> makes the magic item's glow and the crystal core's rays in the first client tick with a player, not in Setup.
WARNINGS 1, 2: content/data/thaumrust_3/horizon/entity_type/ has no falling_flux_goo.json, magic_item.json or following_item.json. The hooks register renderers for these ids and summon them, so the registration is not early: the types do not exist, and until they do these entities should not be able to spawn (from the code, not from play). Dropping the registrations would only hide that. The files are content, outside this role's paths, so they were not added.
WARNING 4: found by the previous agent reading the engine source, not reproduced. Chunk generation (vanillagen/structure_mobs.rs) builds a throwaway mob on a worker thread, vanilla ones too, saves it into the chunk, and it is built again with its goals when the chunk loads. So no goals should be lost and entity_join_level needs nothing.
GAPS: one horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 pass (the earlier cargo fmt failure on arcane_door.rs is gone). cargo test --locked in hooks: 256 passed. Nothing was played in the game.

### 2026-12-28T15:03:28Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T15:07:16Z · @conductor

Warning 3 fixed; 1 and 2 are tc3-entity-types; 4 is Horizon's (filed as a horizon issue).
