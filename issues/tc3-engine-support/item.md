---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: what Horizon offers for custom entities, carpet, HUD, overlays, aura

## Description

Scout: for each feature the spec's Hooks section lists as uncovered, the engine API that does it, or that none exists.

## Comments

### 2026-12-27T22:30:02Z · @scout

[scout] done: No feature is wholly missing: 2,4,5,6,7,8,9,10 supported; 1 (custom entities) and 3 (steered carpet) partly.
Read from docs and declarations at 241c96ae1f61; nothing was run in game.
1 Custom entities: PARTLY. Two routes. (a) Living type: data/<id>/horizon/entity_type/<name>.json with a vanilla hostile, villager/trader, wolf, cat or parrot template, attributes, box, sounds (horizon/docs/modding/src/how-to/content-mods.md:905-1060). Goals: entity_part + register_goals (horizon/crates/horizon-mod-vocab/src/parts/entities.rs:249, entity/goals.rs:105; native only), remove species goals with mob_remove_goal (horizon/crates/horizon-mod-vocab/src/host/mobs.rs:304). Per-type tick: hooks/general_entity_tick.rs:31. Saved data: attachments. No iron golem or bat template listed. (b) declare_general_entity (horizon/crates/horizon-mod-vocab/src/parts/entity_types.rs:175): free type, saved payload, own tick, but no template AI; the mod moves it. Prior example: none. Fallback: zombie template for golems and brainy zombies, vex/blaze/ghast for wisps and fire bats, species goals removed.
2 Entity rendering: SUPPORTED. register_entity_renderers (horizon/crates/horizon-mod-vocab/src/hooks/register_entity_renderers.rs:81), EntityRenderer::submit (client/entity_renderers.rs:294), drawing cube/block/item/model_part (horizon/crates/horizon-mod-vocab/src/host/draw.rs:671,689,721,843). It replaces the template's model and held items, so draw held items yourself. Covers thrown, living and general types, not boats or minecarts. Prior example: none.
3 Steered carpet: PARTLY. entity_start_riding (horizon/crates/horizon-mod-vocab/src/host/entities.rs:1376), entity_set_velocity :1122, entity_move_self :1131. entity_controlling_passenger answers only for boats and mobs (horizon/crates/horizon-client/src/game/modding/native_entity_riding.rs:345), so a general entity has no built-in steering. Input: movement_input on the client (horizon/crates/horizon-mod-vocab/src/hooks/movement_input.rs) sent by mod packet; the server hook player_input is documented for guests only (hooks/player_input.rs:5), single player unconfirmed. No client prediction for custom entities (client/entity_renderers.rs, EntityRenderState doc), so expect lag. Prior example: none. Fallback: general entity moved in general_entity_tick from the packets, or a worn/held flight item.
4 Projectiles and beams: SUPPORTED. snowball-template entity_type + spawn_projectile_from_rotation (horizon/crates/horizon-mod-vocab/src/host/projectiles.rs:33) + own renderer; world beams/lines/quads: WorldDrawContext (horizon/crates/horizon-mod-vocab/src/host/draw.rs:919; beam :940 is a vertical beacon beam, so wand beams use lines/quads or pipeline_quads). Prior: mods/equivalent_rust_2/hooks/src/glue/projectile.rs (vanilla snowball).
5 HUD and overlays: SUPPORTED. register_gui_layers + gui_layer_draw (horizon/crates/horizon-mod-vocab/src/hooks/register_gui_layers.rs:40, gui_layer_draw.rs:15); in world: render_level_stage (horizon/crates/horizon-mod-vocab/src/hooks/render_level_stage.rs:34), submit_custom_geometry.rs:41. World quads are untextured; textured nodes need pipeline_quads (a mod shader). Prior: mods/not_enough_items/hooks/src/glue/overlays.rs:66 (world), panel.rs (gui_render_post).
6 Particles and sounds: SUPPORTED. assets/<ns>/particles/<path>.json + register_particle_providers (horizon/crates/horizon-mod-vocab/src/hooks/register_particle_providers.rs:65); server send_particles (horizon/crates/horizon-mod-vocab/src/world/types.rs:2086), client add_particle (horizon/crates/horizon-mod-vocab/src/host/effects.rs:146). Sounds: assets/<id>/sounds.json. Prior: sounds in equivalent_rust_2, inrustrialcraft_2, railcraft; particles only vanilla (equivalent_rust_2/hooks/src/glue/harvest.rs:513).
7 Saved data and world ticks: SUPPORTED. AttachmentType<T> on Level, Chunk, Player, Entity; sync and copy_on_death (horizon/crates/horizon-mod-runtime/src/attachments.rs:437; horizon/docs/modding/src/concepts/attachments.md); OwnerAttachmentType for research only its player gets (attachments/owner.rs:18). Tick: level_tick_post (horizon/crates/horizon-mod-vocab/src/hooks/level_tick_post.rs:9). Prior: mods/railcraft/hooks/src/glue/carts.rs:97, mods/buildrust/hooks/src/lib.rs:16.
8 Spawns, structures, trees, villagers: SUPPORTED, partly in code. Features and add_spawns by data/<ns>/neoforge/biome_modifier (horizon/docs/modding/src/how-to/content-mods.md:1331-1346); spawn rule declare_spawn_placement (horizon/crates/horizon-mod-vocab/src/parts/spawn_placements.rs:35); code features register_feature_type (parts/features.rs:28); structures register_structure_type (parts/structures.rs:31). World generation has no Host: an aura node must be registered later, e.g. chunk_load with `new`. Professions: hook register_villager_professions (horizon/crates/horizon-mod-vocab/src/hooks/register_villager_professions.rs:15) plus trade_set/villager_trade data; JSON alone registers none. Prior: six mods have biome_modifier features (e.g. mods/railcraft/content/data/railcraft); none for spawns, structures or professions.
9 Enchantments: SUPPORTED. data/<ns>/enchantment/<name>.json (horizon/docs/modding/src/how-to/content-mods.md:1298); behaviour in ordinary hooks reading the stack, or enchant_effect_v2 (horizon/crates/horizon-mod-vocab/src/hooks/enchant_effect_v2.rs:26, main-hand melee post_attack only). Prior: mods/rustpower_2/content/data/rustpower_2/enchantment/, hooks/src/glue/vorpal.rs.
10 Thaumonomicon: SUPPORTED. mod_screen_open (horizon/crates/horizon-mod-vocab/src/host/screens.rs:120), no inventory slots; draw in screen_render_post, clip with push_clip (horizon/docs/modding/src/how-to/client/screen-clipping.md), clicks/drag/wheel by screen hooks. Pages are the mod's own state. Prior: mods/computercraft/hooks/src/glue/screen.rs:178, printout.rs:97.

## Resolution

### 2026-12-27T22:30:02Z · @conductor

No feature is wholly missing: 2,4,5,6,7,8,9,10 supported; 1 (custom entities) and 3 (steered carpet) partly.
