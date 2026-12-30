//! ThaumRust 3 on Horizon 26.4.1 (`mod_api::Hooks`): the one place where the engine reaches the glue modules.
//!
//! How a ticket connects its code (the code itself stays in its glue module):
//! - A part, type, message or key: in your module's own `register`, which is already called from here through
//!   its parent. A new module with a `register` needs a line in its parent's; the test below fails without it.
//! - A hook on one of our blocks, items or entities: a part in your module, not a method here
//!   (`dispense_item`, `use_item`, `general_entity_tick`).
//! - A hook of the whole mod: one line in its method here. If the method is missing, add it, for example:
//!   ```ignore
//!   fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
//!       glue::research::logged_in(host, event);
//!   }
//!   ```
//!
//! Each line must do nothing for what is not its own (check `event.kind`, the id or the owner first), so that
//! the order of the lines never matters. A hook that can cancel joins its lines with `||`, each true to cancel,
//! and one with an answer with `.or_else(|| ..)`: the first that answers ends it.
//!
//! Some hooks stay silent until a second one asks for them. On already: `entity_tick_listened` (for
//! `entity_tick_pre` and `entity_tick_post`) and `hears_projectile_impacts` (for `projectile_impact`). Look for
//! such a flag in the hook's own documentation when you add a method.
//!
//! Ticks and level hooks with a `HostSide` run on the client too: match the side you want.

mod glue;

use glue::entities::falling_goo;
use glue::entities::golems::body as golems;
use glue::entities::golems::darts;
use glue::entities::mobs::firebat;
use glue::entities::mobs::wisp;
use glue::entities::mobs::wisp_look;
use glue::entities::mobs::zombies;
use glue::entities::projectiles;
use glue::entities::special_items;
use mod_api::*;

#[derive(Default)]
pub struct Thaumcraft3Hooks;

/// The answer of a hook that can cancel.
fn cancel_if(cancel: bool) -> Flow {
    if cancel { Flow::Cancel } else { Flow::Continue }
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for Thaumcraft3Hooks {
    // Start.

    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        glue::blocks::register(r);
        glue::items::register(r);
        glue::entities::register(r, ctx);
        glue::worldgen::register(r);
        glue::net::register(r);
        glue::recipe_types::register(r);
        glue::client::register(r);
    }

    /// The first hook with a host, on the client and on a server, and one that may read config files
    /// (`client_setup` may not). Reads ours; it is not one of the engine's own configs, so none is pushed.
    fn register_configs(&self, host: HostSide<'_>, _: &mut RegisterConfigsEvent<'_>) {
        glue::config::current(match &host {
            HostSide::Server(host) => host.config_files(),
            HostSide::Client(host) => host.config_files(),
        });
    }

    fn register_villager_professions(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterVillagerProfessionsEvent<'_>,
    ) {
        glue::worldgen::villager::professions(event);
    }

    fn add_server_reload_listeners(
        &self,
        _: &dyn Host,
        event: &mut AddServerReloadListenersEvent<'_>,
    ) {
        glue::aspect_table::add_listener(event);
        glue::smelting_bonus::add_listeners(event);
    }

    // Data packs: loaded, sent and received.

    fn data_pack_files(&self, _: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        glue::smelting_bonus::data_pack_files(event);
    }

    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn Host,
        event: &mut EditCreativeModeTabContentsEvent<'_>,
    ) {
        glue::smelting_bonus::creative_tab(host, event);
        glue::items::research_items::creative_tab(host, event);
        glue::blocks::warded_stone::creative_tab(host, event);
    }

    fn tags_updated(&self, host: HostSide<'_>, _: &mut TagsUpdatedEvent) {
        match host {
            HostSide::Server(host) => {
                glue::blocks::arcane_bore::data_changed(&*host);
                glue::worldgen::infused::data_changed(host);
            }
            HostSide::Client(host) => glue::blocks::arcane_bore::data_changed(&*host),
        }
        glue::recipe_types::data_changed();
        glue::derived_aspects::forget();
    }

    fn datapack_sync(&self, host: &mut dyn ServerHost, event: &mut DatapackSyncEvent<'_>) {
        glue::recipe_types::sync(event);
        glue::aspect_table::sync(host, event);
        glue::blocks::thaumonomicon_recipes::sync(event);
    }

    fn recipes_received(&self, _: &mut dyn ClientHost, _: &mut RecipesReceivedEvent<'_>) {
        glue::recipe_types::received();
        glue::derived_aspects::forget();
    }

    // Commands. Usages start with `thaumrust_3 `; the glue answers true for its own.

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        glue::commands::register(event);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        cancel_if(glue::commands::run(host, event))
    }

    // Levels.

    fn level_load(&self, host: &mut dyn ServerHost, event: &mut LevelLoadEvent<'_>) {
        glue::aura::level_opened(host, event.dimension);
        glue::worldgen::greatwood::level_opened(host, event.dimension);
        glue::worldgen::tower::level_opened(event.dimension);
        glue::blocks::alembic::level_opened(event.dimension);
        glue::blocks::crucible::level_opened(event.dimension);
        glue::blocks::magic_mirror::level_opened(event.dimension);
    }

    fn world_save_start(&self, host: &mut dyn ServerHost, _: &mut WorldSaveStartEvent) {
        glue::blocks::magic_mirror_errands::save(host);
    }

    /// Also for a level that is saved alone, without `world_save_start`.
    fn level_save(&self, host: &mut dyn ServerHost, _: &mut LevelSaveEvent<'_>) {
        glue::blocks::magic_mirror_errands::save(host);
    }

    fn chunk_load(&self, host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        glue::worldgen::queue::chunk_loaded(host, event);
        glue::worldgen::regen::chunk_loaded(host, event);
    }

    fn chunk_unload(&self, _: &mut dyn ServerHost, event: &mut ChunkUnloadEvent<'_>) {
        glue::worldgen::queue::chunk_unloaded(event);
        glue::worldgen::regen::chunk_unloaded(event);
    }

    // Ticks.

    /// Once per tick of a level, but once for each part of a level that is split into regions, on their threads:
    /// a part holds only its own chunks and entities, and has none of the level's saved data.
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::blocks::research_table_bonus::tick(host, event.level);
            glue::blocks::alembic::tick(host);
            glue::blocks::arcane_ear::tick(host);
            glue::blocks::arcane_worktable::tick(host);
            glue::blocks::brain_jar::tick(host);
            glue::blocks::crucible::tick(host);
            glue::blocks::golem_screens::tick(host);
            glue::blocks::golem_screens_advanced::tick(host);
            glue::blocks::hand_mirror_screen::tick(host);
            glue::blocks::infernal_furnace::tick(host);
            glue::blocks::infused_stone::tick(host);
            glue::blocks::magical_flowers::tick(host);
            glue::blocks::magical_saplings::tick(host);
            glue::blocks::magical_trees::mark(host);
            glue::blocks::magic_mirror::tick(host);
            glue::blocks::magic_mirror_transport::tick(host);
            glue::blocks::warding::tick(host);
            glue::blocks::arcane_pressure_plate::tick(host);
            glue::blocks::arcane_door::tick(host);
            glue::blocks::flux_goo::tick(host);
            glue::items::tools::tick(host);
            glue::items::world_wands::tick(host);
            glue::worldgen::greatwood::tick(host);
            glue::worldgen::hilltop::tick(host);
            glue::worldgen::infused::tick(host);
            glue::worldgen::mound::tick(host);
            glue::worldgen::queue::tick(host);
            glue::worldgen::regen::tick(host);
            glue::worldgen::silverwood::tick(host);
            glue::worldgen::tower::tick(host);
            glue::worldgen::villager::tick(host);
            if let Some(ticked) = glue::aura::tick(host) {
                glue::aura_sync::send(host, ticked.update);
                if let Some(due) = ticked.event {
                    glue::flux_events::run(host, due);
                }
            }
        }
    }

    // The server's end.

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::config::server_stopped();
        glue::aspect_table::stopped();
        glue::aura::stopped();
        glue::blocks::golem_screens::stopped();
        glue::blocks::golem_screens_advanced::stopped();
        glue::blocks::hand_mirror_screen::stopped();
        glue::blocks::arcane_worktable::stopped();
        glue::blocks::infusion_altar::stopped();
        glue::blocks::research_table::stopped();
        glue::blocks::research_table_bonus::stopped();
        glue::blocks::infernal_furnace::stopped();
        glue::blocks::marker::stopped();
        glue::blocks::warding::stopped();
        glue::items::wand_draw::stopped();
        glue::blocks::arcane_pressure_plate::stopped();
        glue::blocks::arcane_door::stopped();
        glue::blocks::flux_goo::stopped();
        glue::blocks::arcane_ear::stopped();
        glue::blocks::brain_jar::stopped();
        glue::blocks::alembic::stopped();
        glue::blocks::magic_mirror::stopped();
        glue::blocks::magic_mirror_transport::stopped();
        glue::blocks::crucible::stopped();
        glue::blocks::infused_stone::stopped();
        glue::blocks::magical_saplings::stopped();
        glue::items::attack_wands::stopped();
        glue::items::tools::stopped();
        glue::items::world_wands::stopped();
        glue::items::worn::stopped();
        glue::worldgen::greatwood::stopped();
        glue::worldgen::hilltop::stopped();
        glue::worldgen::mound::stopped();
        glue::worldgen::queue::stopped();
        glue::worldgen::regen::stopped();
        glue::worldgen::silverwood::stopped();
        glue::worldgen::tower::stopped();
        glue::worldgen::villager::stopped();
        zombies::stopped();
        firebat::stopped();
    }

    // Joining and leaving.

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        glue::net::logged_in(host, event);
        glue::aspect_table::logged_in(host, event);
        glue::research::logged_in(host, event);
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        glue::aspect_table::logged_out(event);
        glue::items::attack_wands::logged_out(event);
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        glue::net::logged_out(host);
        glue::aspect_table::disconnected();
    }

    // A player breaks a block.

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        cancel_if(
            glue::items::tools::breaks(host, event)
                || glue::items::world_wands::breaks(host, event),
        )
    }

    // How fast a player digs, and whether the block gives anything. On both sides.

    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
        glue::items::world_wands::break_speed(&host, event);
        Flow::Continue
    }

    fn player_harvest_check(&self, host: HostSide<'_>, event: &mut PlayerHarvestCheckEvent) {
        glue::items::world_wands::harvests(&host, event);
    }

    // A note block of the game plays.

    fn note_block_play(&self, _: &dyn LevelHost, event: &mut NoteBlockPlayEvent<'_>) -> Flow {
        glue::blocks::arcane_ear::note_block_play(event);
        Flow::Continue
    }

    // What a broken block drops.

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        glue::blocks::crystal_capacitor::block_drops(level, event);
        glue::blocks::warding::block_drops(level, event);
        glue::blocks::arcane_door::block_drops(level, event);
        glue::blocks::infused_stone::block_drops(level, event);
        Flow::Continue
    }

    /// Any change of a block, by whatever made it, commands too. Each line leaves at once when neither the old
    /// nor the new block is its own.
    fn block_changed_by(&self, level: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) {
        glue::blocks::warding::changed(level, event);
        glue::blocks::brain_jar::changed(level, event);
        glue::blocks::alembic::changed(level, event);
        glue::blocks::crucible::changed(level, event);
        glue::blocks::magic_mirror::changed(level, event);
    }

    // Clicks on a block, before its own use. On both sides.

    fn right_click_block(
        &self,
        mut host: HostSide<'_>,
        event: &mut RightClickBlockEvent<'_>,
    ) -> Flow {
        cancel_if(
            glue::blocks::brain_jar::clicked(&mut host, event)
                || glue::blocks::warded_jar::clicked(&mut host, event)
                || glue::blocks::bellows::clicked(&host, event)
                || glue::blocks::magic_mirror::clicked(&host, event)
                || glue::blocks::warding::clicked(&host, event),
        )
    }

    // Containers.

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        glue::blocks::hungry_chest::viewers(host, event);
        glue::blocks::arcane_worktable::viewers(host, event);
        glue::blocks::infusion_altar::viewers(host, event);
    }

    fn menu_slot_take(&self, host: &mut dyn ServerHost, event: &mut MenuSlotTakeEvent<'_>) {
        glue::blocks::arcane_worktable::taken(host, event);
        glue::blocks::infusion_altar::taken(host, event);
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        glue::blocks::golem_screens::closed(host, event);
        glue::blocks::golem_screens_advanced::closed(host, event);
        glue::blocks::hand_mirror_screen::closed(host, event);
        glue::blocks::arcane_worktable::closed(event);
        glue::blocks::infusion_altar::closed(event);
        glue::blocks::research_table::closed(event);
    }

    // Entities.

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        cancel_if(
            projectiles::tick(host, event)
                || darts::tick(host, event)
                || falling_goo::tick(host, event)
                || special_items::tick(host, event),
        )
    }

    fn hears_projectile_impacts(&self, _: &dyn Host, event: &mut HearsProjectileImpactsEvent) {
        event.hears = true;
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        cancel_if(
            projectiles::impact(host, event)
                || darts::impact(event)
                || falling_goo::impact(event)
                || special_items::impact(event),
        )
    }

    /// Only looks: the explosion always goes on.
    fn explosion_start(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionStartEvent<'_>,
    ) -> Flow {
        special_items::blasted(host, event);
        Flow::Continue
    }

    fn potential_spawns(&self, host: &dyn Host, event: &mut PotentialSpawnsEvent<'_>) -> Flow {
        glue::entities::mobs::potential_spawns(host, event);
        Flow::Continue
    }

    fn mob_spawn_placement_check(
        &self,
        host: &dyn Host,
        event: &mut MobSpawnPlacementCheckEvent<'_>,
    ) {
        zombies::may_spawn(host, event);
        firebat::may_spawn(host, event);
    }

    fn finalize_spawn(&self, _: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        cancel_if(zombies::finalize(event) || golems::finalize(event))
    }

    fn entity_size(&self, host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
        zombies::size(host, event);
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        golems::left(event);
        wisp::gone(event);
        zombies::gone(event);
        firebat::gone(event);
        glue::entities::golems::goals_common::left(event);
        glue::entities::golems::gather::left(event);
        glue::entities::golems::harvest::left(event);
        glue::entities::golems::lid::left(host, event);
        glue::entities::golems::supply::left(event);
        glue::entities::golems::provide::left(event);
        glue::entities::golems::water::left(event);
        glue::entities::golems::essence::left(event);
        glue::entities::golems::guard::left(event);
        glue::entities::golems::render::left(event);
        darts::left(event);
    }

    fn entity_interact(
        &self,
        mut host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        glue::worldgen::villager::met(&mut host, event);
        glue::owner_rules::refuses(&mut host, event).or_else(|| golems::interact(host, event))
    }

    fn trade_with_villager(
        &self,
        host: &mut dyn ServerHost,
        event: &mut TradeWithVillagerEvent<'_>,
    ) {
        glue::worldgen::villager::traded(host, event);
    }

    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::items::worn::player_tick(host, event.player);
        }
    }

    fn living_flying_speed(
        &self,
        context: &dyn LoopContext,
        event: &mut LivingFlyingSpeedEvent<'_>,
    ) {
        glue::items::worn::air_speed(context.side(), event);
    }

    fn living_jump(&self, _: &dyn LoopContext, event: &mut LivingJumpEvent<'_>) {
        glue::blocks::research_table_bonus::left_the_ground(event.entity);
    }

    fn player_jump(&self, host: &mut dyn ServerHost, event: &mut PlayerJumpEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            glue::blocks::research_table_bonus::left_the_ground(player.entity().id());
        }
    }

    fn living_knockback(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingKnockbackEvent<'_>,
    ) -> Flow {
        glue::blocks::research_table_bonus::left_the_ground(event.entity.cast_unsigned());
        Flow::Continue
    }

    fn living_fall(&self, _: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        glue::blocks::flux_goo::fall(event);
        cancel_if(golems::never(event.kind))
    }

    fn living_drown(&self, _: &dyn LoopContext, event: &mut LivingDrownEvent<'_>) -> Flow {
        cancel_if(golems::never(event.kind))
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        zombies::joined(host, event);
        firebat::joined(host, event);
        wisp::joined(host, event);
        golems::joined(host, event);
        glue::worldgen::villager::joined(host, event);
        cancel_if(glue::owner_rules::destroys_pearl(host, event))
    }

    fn living_incoming_damage(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        zombies::hurt(level, event);
        firebat::hurt(event);
        wisp::hurt(event);
        cancel_if(golems::hurt(event))
    }

    /// The game's own sweep of a sword.
    fn sweep_attack(&self, host: HostSide<'_>, event: &mut SweepAttackEvent<'_>) -> Flow {
        cancel_if(glue::items::tools::sweeps(host, event))
    }

    fn entity_invulnerability_check(
        &self,
        _: LevelSide<'_>,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        firebat::shrugs_off(event);
        wisp::shrugs_off(event);
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        firebat::drops(host, event);
        wisp::drops(host, event);
        golems::drops(host, event);
        Flow::Continue
    }

    fn living_conversion_pre(
        &self,
        _: &mut dyn ServerHost,
        event: &mut LivingConversionPreEvent<'_>,
    ) -> Flow {
        cancel_if(zombies::stays(event) || golems::never(event.kind))
    }

    // The client's tick, particles and sounds.

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        firebat::client_tick(host);
        wisp_look::client_tick(host);
        glue::client::lightning::client_tick(host);
        projectiles::client_tick(host);
        darts::client_tick(host);
        glue::entities::golems::render::client_tick(host);
        glue::aura_sync::client_tick(host);
        glue::aura_render::client_tick(host);
        glue::client::node_sparks::client_tick(host);
        glue::items::wand_draw::client_tick(host);
        glue::items::worn::client_tick(host);
        glue::research::client_tick(host);
        glue::client::particle_block::client_tick(host);
        glue::client::particle_bore::client_tick(host);
        glue::blocks::render_arcane_bore::client_tick(host);
        glue::blocks::render_crystals::client_tick(host);
        glue::blocks::render_crystals::RAYS.client_tick(host);
        special_items::RAY_TEXTURE.client_tick(host);
        glue::blocks::render_starfield::client_tick(host);
        glue::client::aspect_icon::client_tick(host);
        glue::blocks::thaumonomicon_map::client_tick(host);
        glue::blocks::crucible::client_tick(host);
        glue::items::tools::client_tick(host);
    }

    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        glue::client::goggles_hud::layers(event);
        glue::client::wand_hud::layers(event);
        glue::items::world_wands::layers(event);
    }

    /// Each line draws its own layer only.
    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        glue::client::goggles_hud::draw_layer(host, event);
        glue::client::wand_hud::draw_layer(host, event);
        glue::items::world_wands::draw_layer(host, event);
    }

    /// Over the finished GUI, open screens too.
    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        glue::blocks::research_popup::gui_render_post(host, event);
    }

    /// Over every open screen: each line leaves at once when the screen is not its own.
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        glue::blocks::thaumonomicon_map::draw(host, event);
        glue::blocks::thaumonomicon_pages::draw(host, event);
        glue::client::screen_aspects::draw(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        cancel_if(
            glue::blocks::thaumonomicon_map::mouse_pressed(host, event)
                || glue::blocks::thaumonomicon_pages::mouse_pressed(host, event),
        )
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        cancel_if(glue::blocks::thaumonomicon_map::mouse_dragged(
            host,
            event.screen,
        ))
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        cancel_if(glue::blocks::thaumonomicon_map::mouse_released(host, event))
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        cancel_if(glue::blocks::thaumonomicon_map::key_pressed(host, event))
    }

    /// Up to 1,334 picks a tick: each line leaves at once when the block is not its own.
    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        glue::blocks::tallow_candle::animate(host, event);
        glue::blocks::crucible::animate(host, event);
        glue::blocks::magical_trees::animate(host, event);
        glue::blocks::infernal_furnace::animate(host, event);
        glue::blocks::arcane_levitator::animate(host, event);
        glue::blocks::nitor::animate(host, event);
        glue::blocks::magical_flowers::animate(host, event);
        glue::blocks::crystal_cluster::animate(host, event);
        glue::blocks::crystal_core::animate(host, event);
    }

    fn client_particle_added(
        &self,
        _: &dyn LoopContext,
        event: &mut ClientParticleAddedEvent<'_>,
    ) -> Flow {
        cancel_if(firebat::hides_particle(event) || wisp_look::hides_particle(event))
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        firebat::hush(event);
        wisp_look::hush(event);
    }

    fn register_particle_groups(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterParticleGroupsEvent<'_>,
    ) {
        glue::client::particles::groups(event.groups);
    }

    fn register_particle_providers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        glue::client::particles::providers(event);
    }

    // Drawing.

    /// Once, after the resources first load. `client_resources_reloaded` is for every later time.
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        glue::client::particle_block::resources_loaded(host);
        glue::client::particle_bore::resources_loaded(host);
        glue::blocks::render_arcane_bore::resources_loaded(host);
        glue::blocks::render_crystals::resources_loaded(host);
        glue::blocks::render_starfield::resources_loaded(host);
        glue::client::lightning::resources_loaded(host);
        glue::items::worn_draw::resources_loaded(host);
        glue::aura_render::resources_loaded(host);
        glue::client::node_sparks::resources_loaded(host);
        glue::items::wand_draw::resources_loaded(host);
        wisp_look::resources_loaded(host);
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        glue::client::particle_block::resources_loaded(host);
        glue::client::particle_bore::resources_loaded(host);
        glue::blocks::render_arcane_bore::resources_loaded(host);
        glue::blocks::render_crystals::resources_loaded(host);
        glue::blocks::render_starfield::resources_loaded(host);
        glue::client::lightning::resources_loaded(host);
        glue::items::worn_draw::resources_loaded(host);
        glue::aura_render::resources_loaded(host);
        glue::client::node_sparks::resources_loaded(host);
        glue::items::wand_draw::resources_loaded(host);
        wisp_look::resources_loaded(host);
    }

    /// The colours of blocks in the world; those of items are in their definitions.
    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        glue::block_tints::sources(event.sources);
        glue::blocks::infused_stone::tints(event.sources);
    }

    /// Quads in the chunks' own meshes, for blocks whose shape depends on their neighbours.
    fn add_section_geometry(
        &self,
        _: &RegistrationContext,
        event: &mut AddSectionGeometryEvent<'_>,
    ) {
        glue::blocks::render_flux_goo::surface(event);
    }

    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        glue::client::particle_block::pipelines(event);
        glue::client::particle_bore::pipelines(event);
        glue::blocks::render_arcane_bore::pipelines(event);
        glue::blocks::render_crystals::pipelines(event);
        glue::blocks::render_starfield::pipelines(event);
        glue::client::lightning::pipelines(event);
        glue::items::worn_draw::pipelines(event);
        glue::aura_render::pipelines(event);
        glue::client::node_sparks::pipelines(event);
        glue::items::wand_draw::pipelines(event);
        wisp_look::pipelines(event);
    }

    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        glue::client::particle_block::draw(event);
        glue::client::particle_bore::draw(host, event);
        glue::blocks::render_arcane_bore::draw(host, event);
        glue::blocks::render_crystals::draw(event);
        glue::blocks::render_starfield::draw(host, event);
        glue::client::lightning::draw(host, event);
        glue::items::worn_draw::draw(host, event);
        glue::aura_render::draw(host, event);
        glue::client::node_sparks::draw(host, event);
        glue::items::wand_draw::draw(host, event);
        wisp_look::draw(host, event);
    }

    fn register_special_model_renderer(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterSpecialModelRendererEvent<'_>,
    ) {
        glue::items::essentia_jar::special_models(event);
        glue::blocks::render_devices::special_models(event);
    }

    fn register_select_item_model_property(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterSelectItemModelPropertyEvent<'_>,
    ) {
        glue::items::use_items::model_properties(event);
    }

    fn item_model_select_property(
        &self,
        _: &dyn ClientHost,
        event: &mut ItemModelSelectPropertyEvent<'_>,
    ) {
        glue::items::use_items::model_property(event);
    }

    fn register_runtime_sprites(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRuntimeSpritesEvent<'_>,
    ) {
        glue::entities::golems::render::sprites(event);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        projectiles::renderers(event);
        darts::renderers(event);
        glue::entities::golems::render::renderers(event);
        falling_goo::renderers(event);
        special_items::renderers(event);
        firebat::renderers(event);
        wisp_look::renderers(event);
    }

    fn register_entity_render_state_modifiers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
    ) {
        projectiles::render_states(event);
        darts::render_states(event);
        glue::entities::golems::render::render_states(event);
        falling_goo::render_states(event);
        special_items::render_states(event);
        zombies::render_states(event);
        firebat::render_states(event);
    }

    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        falling_goo::models(event);
    }

    fn model_baking_completed(&self, host: &mut dyn ClientHost, _: &mut ModelBakingCompletedEvent) {
        falling_goo::models_baked(host);
    }

    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityLayersEvent<'_>,
    ) {
        zombies::layers(event);
    }

    /// One of the player's own hands in first person. True leaves out the item's own model.
    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        cancel_if(
            glue::client::held_thaumometer::render_hand(host, event)
                || glue::client::held_notes::render_hand(host, event),
        )
    }

    fn render_living_pre(&self, _: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
        zombies::hide_body(event);
        Flow::Continue
    }

    fn render_worn_equipment(&self, _: &dyn ClientHost, event: &mut RenderWornEquipmentEvent<'_>) {
        zombies::hide_gear(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    /// Registers everything as the game does at start. `block_entity_part` attaches its part to the blocks as well,
    /// so a type that is also given to `block_part` for one of them is refused.
    #[test]
    fn the_engine_refuses_no_part() {
        let mods = || vec![ModEntry::new("thaumrust_3", Box::new(Thaumcraft3Hooks))];
        let installed = mod_api::testing::with_mods(mods().into(), || {
            mod_api::__private::part_tests::install_parts_fixture(&mods())
        });
        assert_eq!(installed, Ok(()));
    }

    /// The code of a file, without its comments and unit tests.
    fn code(path: &Path) -> String {
        let text = fs::read_to_string(path).unwrap();
        let text = text.split("#[cfg(test)]").next().unwrap();
        let lines = text.lines().map(str::trim);
        let lines = lines.filter(|line| !line.starts_with("//"));
        lines.collect::<Vec<_>>().join("\n")
    }

    /// Adds the modules of `dir` whose `register` the code of their parent does not call.
    /// `prefix` is how that parent names them.
    fn uncalled(dir: &Path, parent: &str, prefix: &str, found: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let own = if path.is_dir() {
                let own = code(&path.join("mod.rs"));
                uncalled(&path, &own, "", found);
                own
            } else if name != "mod" && path.extension().is_some_and(|end| end == "rs") {
                code(&path)
            } else {
                continue;
            };
            let call = format!("{prefix}{name}::register(");
            let called = parent.lines().any(|line| line.starts_with(&call));
            if own.contains("fn register(") && !called {
                found.push(path.display().to_string());
            }
        }
    }

    #[test]
    fn every_register_function_is_called() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let hooks = code(&src.join("lib.rs"));
        let mut found = Vec::new();
        uncalled(&src.join("glue"), &hooks, "glue::", &mut found);
        assert!(
            found.is_empty(),
            "register is not called by the parent of: {found:#?}"
        );
        // The check itself: with no call in lib.rs, the four modules it calls are found.
        uncalled(&src.join("glue"), "", "glue::", &mut found);
        assert!(found.len() >= 4, "{found:?}");
    }
}
