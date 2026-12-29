---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-29
closed_by: conductor
---

# gravity_gun: play the block_look scenarios once the gun and block entity exist, and set their photo limits

They have never been played. Pixel limits, photo regions and the landing cell were worked out from the spec's geometry. Run them drawn, not headless, or the photo checks are skipped.

## Comments

### 2026-12-29T03:57:49Z · @hook-engineer

[hook-engineer] partial: Blocks in flight were not drawn because the engine never calls a renderer for a declared entity on a client; each is now shown by an unsaved block_display. Checks pass, not played.
Files: mods/gravrust_gun/hooks/src/block_look.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: partial (the live proof is the conductor's)
CAUSE (read in the engine's code at the pinned 241c96ae1f, not observed running): the engine never asks a renderer for a declared entity on a client. The server pairs one with the horizon:general_entity payload (lan/entity.rs pairing_bodies); the client's handler (network/remote/general.rs remote_general_entity) fills only remote.general_entities. The draw (modding/native_entity_renderers.rs general_entity_geometry) walks only resident_entities.general.rows, and the only place that adds such a row on a client is spawn_entity_body (network/remote/entities.rs), reached by AddEntity, which is not sent for these. Nothing draws remote.general_entities.
LINKS: (1) the entity reaches the client but entities_in there leaves it out (client_entities_in walks the same empty rows); host.entity(id) should find it. (2) the renderer is never called; no missing declaration on our side. (3) EntityRenderState.id is row.id, the same id. (4) the synced attachment does come: its first snapshot is what makes the entity count as shown.
OTHER MODS: rusty_nether_ores registers a renderer for its declared armed ore the same way, so by this code it is not drawn either; buildrust registers none.
FIX: block_look now follows each block in flight with a minecraft:block_display on the server (summon, set_saved(false), state, moved each level tick, discarded with its block). The engine draws displays, chests with their special model included. The renderer and the client map are gone.
HOOKS: general_entity_tick -> tells block_look of the block; level_tick_post (server, after hold) -> summons, moves, removes displays; server_stopped -> forgets them; client_tick_post and render_non_living_pre -> only the one-time log lines.
LOG LINES, once per game, in order: 'first gravrust_gun:block: entity N is shown by minecraft:block_display M at ...' (server; or a warning '... is not seen: no minecraft:block_display'), '... the client has its minecraft:block_display M', '... the client draws its minecraft:block_display M'. The last two need the window to run its own server.
SIDE EFFECTS: a block_display exists beside each block in flight, so selectors without a type count it; targeting already looks through displays.
CHECK: make check-mods pass; make agent-gate pass; 95 unit tests pass.
VERSION: the tooling moved the mod's version; not edited by hand.

### 2026-12-29T04:10:01Z · @hook-engineer

[hook-engineer] partial: Blocks in flight are shown by an unsaved block_display that the rest of the mod does not see and that goes with its block; checks and unit tests pass, not played.
Files: mods/gravrust_gun/hooks/src/block_look.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/targeting.rs, mods/gravrust_gun/hooks/src/gun.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: partial (the live proof is the conductor's)
CAUSE (read in the engine's code at the pinned 241c96ae1f, not observed running): the engine never asks a renderer for a declared entity on a client. The server pairs one with the horizon:general_entity payload (lan/entity.rs pairing_bodies); the client's handler (network/remote/general.rs remote_general_entity) fills only remote.general_entities. The draw (modding/native_entity_renderers.rs general_entity_geometry) walks only resident_entities.general.rows, and the only place that adds such a row on a client is spawn_entity_body (network/remote/entities.rs), reached by AddEntity, which is not sent for these. Nothing draws remote.general_entities.
LINKS: (1) the entity reaches the client but entities_in there leaves it out (client_entities_in walks the same empty rows); host.entity(id) should find it. (2) the renderer is never called; no missing declaration on our side. (3) EntityRenderState.id is row.id, the same id. (4) the synced attachment does come: its first snapshot is what makes the entity count as shown.
OTHER MODS: rusty_nether_ores registers a renderer for its declared armed ore the same way, so by this code it is not drawn either; buildrust registers none.
FIX: block_look now follows each block in flight with a minecraft:block_display on the server (summon, set_saved(false), state, moved each level tick, discarded with its block). The engine draws displays, chests with their special model included. The renderer and the client map are gone.
HOOKS: general_entity_tick -> tells block_look of the block; level_tick_post (server, after hold) -> summons, moves, removes displays; server_stopped -> forgets them; client_tick_post and render_non_living_pre -> only the one-time log lines.
LOG LINES, once per game, in order: 'first gravrust_gun:block: entity N is shown by minecraft:block_display M at ...' (server; or a warning '... is not seen: no minecraft:block_display'), '... the client has its minecraft:block_display M', '... the client draws its minecraft:block_display M'. The last two need the window to run its own server.
SIDE EFFECTS: a block_display exists beside each block in flight, so selectors without a type count it; targeting already looks through displays.
CHECK: make check-mods pass; make agent-gate pass; 99 unit tests pass.
VERSION: the tooling moved the mod's version; not edited by hand.
DISPLAYS UNSEEN: targeting::border refuses every display kind; grab, launch, pull, zombies (all by look_target) and what a thrown thing hits go through it. can_grab refuses them too, and a mob that rides a display is not grabbed (it would have been the display that is held). Spiders and creepers go by kind, lightning only looks at players.
DISPLAY LIFETIME: each level tick removes the display of a block that is no longer valid in that level, whatever the reason (landed, dropped, fallen out, killed, unloaded, replaced by a crossing or the far teleport), and tries again if the removal fails. A copy gets its own display in the tick it is made. entity_travel_to_dimension keeps ours in their level. Never saved; entity_join_level also keeps out one of ours (tag gravrust_gun.picture) that comes from a save.
UNIT TESTED: the kinds, the tag, one picture per block and level, the old level keeping its display to remove. NOT TESTED: every engine call (summon, discard, set_saved, the two events).

## Resolution

### 2026-12-29T06:45:21Z · @conductor

Played drawn on builds 1161264d2e41 (runs ggi1, ggi4): stone, chest, spawner cage, top slab and different blocks are drawn right; regions and limits set.
