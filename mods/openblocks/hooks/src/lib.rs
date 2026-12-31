//! OpenBlocks on the engine, run by the group modules' rules.
//!
//! Each hook only forwards to the group that owns it; the behaviour goes there.

mod base;
mod crane;
mod death;
mod decor;
mod egg;
mod enchant;
mod eye;
mod gadgets;
mod glider;
mod guide;
mod imaginary;
mod luggage;
mod machines;
mod maps;
mod paint;
mod redstone;
mod simple;
mod sleep;
mod transport;
mod world;
mod xp;

use mod_api::*;
use ox::base::config;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct OpenBlocks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for OpenBlocks {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        // Without this and `write_down`, no `log::` line of the mod reaches the game's log.
        logging::register();
        base::blacklist::register(r, ctx);
        base::game_rules::register(r, ctx);
        base::pointer::register(r, ctx);
        base::radio_villager::register(r, ctx);
        base::turning::register(r, ctx);
        crane::backpack::register(r, ctx);
        crane::carried::register(r, ctx);
        crane::control::register(r, ctx);
        crane::magnet::register(r, ctx);
        death::command::register(r, ctx);
        death::draw::register(r, ctx);
        death::grave::register(r, ctx);
        decor::donation_station::register(r, ctx);
        decor::donation_station_screen::register(r, ctx);
        decor::flag::register(r, ctx);
        decor::sky::register(r, ctx);
        decor::sky_draw::register(r, ctx);
        decor::trophy::register(r, ctx);
        decor::trophy_behaviour_creeper_skeleton::register(r, ctx);
        decor::trophy_behaviour_drop::register(r, ctx);
        decor::trophy_behaviour_enderman::register(r, ctx);
        decor::trophy_behaviour_fire_potions::register(r, ctx);
        decor::trophy_behaviour_world_placement::register(r, ctx);
        decor::trophy_draw::register(r, ctx);
        decor::trophy_drop::register(r, ctx);
        egg::golden_egg::register(r, ctx);
        egg::golden_egg_draw::register(r, ctx);
        egg::golden_egg_lift::register(r, ctx);
        egg::mini_me::register(r, ctx);
        egg::mini_me_ai::register(r, ctx);
        egg::mini_me_skin::register(r, ctx);
        enchant::commands::register(r, ctx);
        enchant::explosive::register(r, ctx);
        enchant::last_stand::register(r, ctx);
        enchant::luck::register(r, ctx);
        enchant::registry::register(r, ctx);
        eye::golden_eye::register(r, ctx);
        eye::golden_eye_entity::register(r, ctx);
        eye::golden_eye_render::register(r, ctx);
        eye::recharge::register(r, ctx);
        gadgets::brick_key::register(r, ctx);
        gadgets::bricks::register(r, ctx);
        gadgets::cursor::register(r, ctx);
        gadgets::devnull::register(r, ctx);
        gadgets::devnull_screen::register(r, ctx);
        gadgets::info_book::register(r, ctx);
        gadgets::info_book_join::register(r, ctx);
        gadgets::info_book_screen::register(r, ctx);
        gadgets::pedometer::register(r, ctx);
        gadgets::pedometer_tracker::register(r, ctx);
        gadgets::slimalyzer::register(r, ctx);
        gadgets::sonicglasses::register(r, ctx);
        gadgets::sound_events::register(r, ctx);
        gadgets::tasty_clay::register(r, ctx);
        gadgets::wrench::register(r, ctx);
        glider::audio::register(r, ctx);
        glider::entity::register(r, ctx);
        glider::hand::register(r, ctx);
        glider::item::register(r, ctx);
        glider::keys::register(r, ctx);
        glider::pose::register(r, ctx);
        glider::render::register(r, ctx);
        guide::block_entity::register(r, ctx);
        guide::block_model::register(r, ctx);
        guide::builder::register(r, ctx);
        guide::builder_orbit::register(r, ctx);
        guide::controls::register(r, ctx);
        guide::item::register(r, ctx);
        guide::shape_draw::register(r, ctx);
        imaginary::block_entity::register(r, ctx);
        imaginary::draw::register(r, ctx);
        imaginary::eraser::register(r, ctx);
        imaginary::glasses::register(r, ctx);
        imaginary::item::register(r, ctx);
        imaginary::loot::register(r, ctx);
        imaginary::recipes::register(r, ctx);
        imaginary::targeting::register(r, ctx);
        imaginary::walk::register(r, ctx);
        luggage::interact::register(r, ctx);
        luggage::item::register(r, ctx);
        luggage::mob::register(r, ctx);
        luggage::screen::register(r, ctx);
        machines::autoanvil::register(r, ctx);
        machines::autoenchantmenttable::register(r, ctx);
        machines::sprinkler::register(r, ctx);
        machines::vacuumhopper::register(r, ctx);
        machines::xpbottler::register(r, ctx);
        maps::builder::register(r, ctx);
        maps::cartographer::register(r, ctx);
        maps::cartographer_draw::register(r, ctx);
        maps::data::register(r, ctx);
        maps::hologram::register(r, ctx);
        maps::items::register(r, ctx);
        maps::mapping::register(r, ctx);
        maps::projector::register(r, ctx);
        maps::projector_draw::register(r, ctx);
        maps::projector_screen::register(r, ctx);
        maps::recipes::register(r, ctx);
        paint::canvas::register(r, ctx);
        paint::canvas_draw::register(r, ctx);
        paint::drawing_table_screen::register(r, ctx);
        paint::mixer::register(r, ctx);
        paint::mixer_screen::register(r, ctx);
        paint::paint_brush::register(r, ctx);
        paint::paintcan::register(r, ctx);
        paint::squeegee::register(r, ctx);
        paint::stencil::register(r, ctx);
        redstone::bear_trap::register(r, ctx);
        redstone::bigbutton::register(r, ctx);
        redstone::bigbutton_screen::register(r, ctx);
        redstone::target::register(r, ctx);
        redstone::village_highlighter::register(r, ctx);
        redstone::village_highlighter_draw::register(r, ctx);
        simple::heal::register(r, ctx);
        simple::ladder::register(r, ctx);
        simple::path::register(r, ctx);
        simple::ropeladder::register(r, ctx);
        simple::scaffolding::register(r, ctx);
        simple::sponge::register(r, ctx);
        simple::spongeonastick::register(r, ctx);
        sleep::sleeping_bag::register(r, ctx);
        sleep::sleeping_bag_render::register(r, ctx);
        sleep::sleeping_bag_return::register(r, ctx);
        transport::elevator::register(r, ctx);
        transport::elevator_rotating::register(r, ctx);
        transport::elevator_teleport::register(r, ctx);
        transport::fan::register(r, ctx);
        transport::fan_render::register(r, ctx);
        world::block_placer::register(r, ctx);
        world::block_placer_screen::register(r, ctx);
        world::blockbreaker::register(r, ctx);
        world::cannon::register(r, ctx);
        world::cannon_render::register(r, ctx);
        world::item_dropper::register(r, ctx);
        world::item_dropper_screen::register(r, ctx);
        world::projectile::register(r, ctx);
        xp::filledbucket::register(r, ctx);
        xp::tank::register(r, ctx);
        xp::tank_render::register(r, ctx);
        xp::xp_orb_no_fly::register(r, ctx);
        xp::xpdrain::register(r, ctx);
        xp::xpjuice::register(r, ctx);
        xp::xpshower::register(r, ctx);
        enchant::pranks::items::register(r, ctx);
        enchant::pranks::mobs::register(r, ctx);
        enchant::pranks::names::register(r, ctx);
        enchant::pranks::places::register(r, ctx);
        enchant::pranks::sounds::register(r, ctx);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        maps::data::server_tick(host);
        logging::write_down(host);
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        death::store::server_started(host);
        maps::data::server_started(host);
    }

    fn world_save_start(&self, host: &mut dyn ServerHost, _: &mut WorldSaveStartEvent) {
        maps::data::save(host);
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        maps::cartographer::attack_entity(host, event);
        crane::carried::attack_entity(host, event);
        enchant::luck::attack_entity(host, event);
        Flow::Continue
    }

    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        maps::cartographer::explosion_detonate(host, event);
        crane::carried::explosion_detonate(host, event);
    }

    fn vanilla_game_event(
        &self,
        host: &mut dyn ServerHost,
        event: &mut VanillaGameEventEvent<'_>,
    ) -> Flow {
        maps::cartographer::vanilla_game_event(host, event);
        crane::carried::vanilla_game_event(host, event);
        eye::golden_eye_entity::vanilla_game_event(host, event);
        Flow::Continue
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        death::drops::server_stopping(host);
        logging::write_down(host);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        death::command::register_commands(event);
        enchant::commands::register_commands(event);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if death::command::run(host, event.command) || enchant::commands::run(host, event.command) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        enchant::explosive::living_death(host, event);
        death::store::living_death(host, event);
        Flow::Continue
    }

    fn living_fall(&self, context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        enchant::explosive::living_fall(context, event)
    }

    fn living_incoming_damage(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        enchant::explosive::living_incoming_damage(level, event);
        Flow::Continue
    }

    fn living_damage_pre(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        enchant::last_stand::living_damage_pre(level, event);
    }

    fn living_damage_post(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        enchant::luck::living_damage_post(level, event);
    }

    fn player_clone(&self, _: &mut dyn ServerHost, event: &mut PlayerCloneEvent<'_>) {
        enchant::luck::player_clone(event);
    }

    fn player_container_open(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        enchant::pranks::items::menu_opened(event.player);
    }

    fn player_container_close(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        enchant::pranks::items::menu_closed(event.player);
    }

    fn living_jump_power(&self, context: &dyn LoopContext, event: &mut LivingJumpPowerEvent<'_>) {
        enchant::explosive::living_jump_power(context, event);
    }

    fn living_jump_velocity(
        &self,
        context: &dyn LoopContext,
        event: &mut LivingJumpVelocityEvent<'_>,
    ) {
        enchant::explosive::living_jump_velocity(context, event);
    }

    fn player_leaving(&self, host: &mut dyn ServerHost, event: &mut PlayerLeavingEvent<'_>) {
        crane::magnet::player_leaving(host, event.player);
        if let Some(player) = host.player(event.player) {
            enchant::last_stand::settle(host, player);
            enchant::explosive::left(player.entity().id());
            enchant::luck::left(player.entity().id());
        }
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        death::drops::player_died(host, event);
    }

    fn player_death_message(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerDeathMessageEvent<'_>,
    ) {
        death::drops::player_death_message(event);
    }

    fn server_stopped(&self, host: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        maps::data::server_stopped(host);
        crane::carried::server_stopped();
        crane::draw_carried::server_stopped();
        crane::magnet::server_stopped();
        death::drops::server_stopped();
        egg::golden_egg::server_stopped();
        egg::golden_egg_lift::server_stopped();
        death::store::server_stopped();
        enchant::explosive::server_stopped();
        enchant::last_stand::server_stopped();
        enchant::luck::server_stopped();
        enchant::pranks::items::server_stopped();
        enchant::pranks::mobs::server_stopped();
        simple::later::stopped();
        gadgets::cursor::stopped();
        imaginary::targeting::server_stopped();
        gadgets::devnull::stopped();
        glider::entity::server_stopped();
        guide::builder::server_stopped();
        machines::sprinkler::server_stopped();
        world::acts::stopped();
        world::cannon::server_stopped();
        world::projectile_look::server_stopped();
        xp::xp_orb_look::server_stopped();
        xp::tank::server_stopped();
        xp::xpdrain::server_stopped();
        paint::canvas::server_stopped();
        luggage::screen::server_stopped();
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        luggage::screen::menu_closed(event.uuid, event.window);
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            simple::later::level_tick(host, event.level);
            gadgets::devnull::level_tick(host, event.level);
            guide::builder::level_tick(host, event.level);
            world::acts::level_tick(host, event.level);
            world::projectile_look::level_tick(host, event.level);
            xp::xp_orb_look::level_tick(host, event.level);
            xp::tank::level_tick(host, event.level);
            paint::canvas::level_tick(host, event.level);
            death::drops::level_tick(host, event.level);
            luggage::screen::level_tick(host, event.level);
            machines::sprinkler::level_tick(host, event.level);
            crane::magnet::level_tick(host, event.level);
            crane::draw_carried::level_tick(host, event.level);
            enchant::pranks::mobs::level_tick(host, event.level);
            egg::golden_egg::level_tick(host, event.level);
            egg::golden_egg_lift::level_tick(host, event.level);
        }
    }

    fn player_start_tracking(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerStartTrackingEvent<'_>,
    ) {
        enchant::pranks::mobs::player_start_tracking(host, event);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        enchant::pranks::names::item_tooltip(host, event);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        crane::backpack::player_tick_post(host, event.player);
    }

    fn local_player_moved(&self, host: &mut dyn ClientHost, event: &mut LocalPlayerMovedEvent) {
        crane::backpack::local_player_moved(host, event.player);
    }

    fn entity_mount(&self, _: &mut dyn ServerHost, event: &mut EntityMountEvent<'_>) -> Flow {
        crane::magnet::entity_mount(event)
    }

    fn block_spread(&self, level: &dyn LevelHost, event: &mut BlockSpreadEvent<'_>) -> Flow {
        machines::sprinkler::block_spread(level, event)
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        simple::ropeladder::block_drops(level, event);
        decor::trophy::block_drops(level, event);
        paint::canvas::block_drops(level, event);
        paint::paintcan::block_drops(level, event);
        Flow::Continue
    }

    fn player_tick_pre(&self, mut host: HostSide, event: &mut PlayerTickPreEvent) {
        simple::ladder::player_tick_pre(&host);
        gadgets::cursor::player_tick_pre(&host, event.player);
        gadgets::pedometer::player_tick_pre(&host, event.player);
        glider::entity::player_tick_pre(&mut host, event.player);
        enchant::explosive::player_tick_pre(&mut host, event.player);
        if let HostSide::Server(host) = &mut host {
            enchant::last_stand::player_tick_pre(&mut **host, event.player);
            enchant::luck::player_tick_pre(&mut **host, event.player);
            imaginary::glasses::player_tick_pre(&mut **host, event.player);
            imaginary::targeting::player_tick_pre(&mut **host, event.player);
            sleep::sleeping_bag::player_tick_pre(&mut **host, event.player);
        }
        simple::ropeladder::player_tick_pre(host, event.player);
    }

    fn can_continue_sleeping(
        &self,
        host: &mut dyn ServerHost,
        event: &mut CanContinueSleepingEvent<'_>,
    ) -> Option<bool> {
        sleep::sleeping_bag::can_continue_sleeping(host, event)
    }

    fn chunk_sent(&self, _: &mut dyn ServerHost, event: &mut ChunkSentEvent) {
        imaginary::targeting::chunk_sent(event);
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        imaginary::targeting::left_click_block(host, event)
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        luggage::drop::entity_join_level(host, event);
        egg::golden_egg_lift::entity_join_level(host, event);
        base::blacklist::entity_join_level(host, event)
    }

    fn entity_struck_by_lightning(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityStruckByLightningEvent,
    ) -> Flow {
        luggage::lightning::entity_struck_by_lightning(host, event)
    }

    fn entity_invulnerability_check(
        &self,
        _: LevelSide<'_>,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        luggage::damage::entity_invulnerability_check(event);
    }

    fn client_pick(&self, host: &mut dyn ClientHost, event: &mut ClientPickEvent) -> Flow {
        luggage::interact::client_pick(host, event)
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        luggage::render::register_entity_renderers(event);
        egg::mini_me_skin::register_entity_renderers(event);
    }

    fn register_entity_render_state_modifiers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
    ) {
        luggage::render::register_entity_render_state_modifiers(event);
        egg::mini_me_skin::register_entity_render_state_modifiers(event);
        sleep::sleeping_bag_render::register_entity_render_state_modifiers(event);
        crane::draw_backpack::register_entity_render_state_modifiers(event);
    }

    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityLayersEvent<'_>,
    ) {
        sleep::sleeping_bag_render::register_entity_layers(event);
        crane::draw_backpack::register_entity_layers(event);
    }

    fn hears_projectile_impacts(&self, _: &dyn Host, event: &mut HearsProjectileImpactsEvent) {
        event.hears |= redstone::target::hears();
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        redstone::target::projectile_impact(host, event);
        Flow::Continue
    }

    fn entity_interact(
        &self,
        mut host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if let Some(done) = luggage::interact::entity_interact(&mut host, event) {
            return Some(done);
        }
        if let Some(done) = maps::cartographer::entity_interact(&mut host, event) {
            return Some(done);
        }
        if let Some(done) = egg::mini_me::entity_interact(&host, event) {
            return Some(done);
        }
        base::radio_villager::entity_interact(host, event);
        None
    }

    fn player_name_entity(&self, host: &mut dyn ServerHost, event: &mut PlayerNameEntityEvent<'_>) {
        egg::mini_me_skin::player_name_entity(host, event);
    }

    fn register_villager_professions(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterVillagerProfessionsEvent<'_>,
    ) {
        base::radio_villager::register_villager_professions(event);
    }

    fn movement_input(&self, host: &dyn ClientHost, event: &mut MovementInputEvent) {
        transport::elevator_teleport::movement_input(host, event);
    }

    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn Host,
        event: &mut EditCreativeModeTabContentsEvent<'_>,
    ) {
        base::search_tab::edit_creative_mode_tab_contents(host, event);
        xp::tank_item::edit_creative_mode_tab_contents(host, event);
    }

    fn block_highlight(&self, host: &dyn ClientHost, event: &mut BlockHighlightEvent) -> Flow {
        if let Flow::Cancel = guide::controls::block_highlight(host) {
            return Flow::Cancel;
        }
        decor::sky::block_highlight(host, event)
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        guide::builder_orbit::block_animate_tick(host, event);
        machines::autoenchantmenttable_draw::block_animate_tick(host, event);
    }

    fn register_particle_providers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        guide::builder_orbit::register_particle_providers(event);
    }

    fn register_particle_groups(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterParticleGroupsEvent<'_>,
    ) {
        guide::builder_orbit::register_particle_groups(event);
    }

    fn use_item_on_block(&self, host: HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        if let Flow::Cancel = base::click::use_item_on_block(&host, event) {
            return Flow::Cancel;
        }
        decor::flag::use_item_on_block(&host, event)
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        decor::flag::right_click_item(&host, event);
        Flow::Continue
    }

    fn modify_default_components(
        &self,
        _: &dyn DataLoadContext,
        event: &mut ModifyDefaultComponentsEvent<'_>,
    ) {
        transport::elevator::modify_default_components(event);
        decor::flag::modify_default_components(event);
        imaginary::item::modify_default_components(event);
        paint::stencil::modify_default_components(event);
        maps::items::modify_default_components(event);
    }

    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        transport::elevator::register_block_tint_sources(event);
        paint::canvas_draw::register_block_tint_sources(event);
        paint::paintcan::register_block_tint_sources(event);
    }

    fn register_face_sprite_pickers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterFaceSpritePickersEvent<'_>,
    ) {
        paint::canvas_draw::register_face_sprite_pickers(event);
    }

    fn add_section_geometry(
        &self,
        _: &RegistrationContext,
        event: &mut AddSectionGeometryEvent<'_>,
    ) {
        paint::canvas_draw::add_section_geometry(event);
    }

    fn register_item_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterItemTintSourcesEvent<'_>,
    ) {
        paint::paint_brush::register_item_tint_sources(event);
        decor::sky::register_item_tint_sources(event);
        imaginary::item::register_item_tint_sources(event);
    }

    fn render_fog(&self, _: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        decor::sky::render_fog(event);
    }

    fn item_tint_source(&self, _: &dyn ClientHost, event: &mut ItemTintSourceEvent<'_>) {
        paint::paint_brush::item_tint_source(event);
        decor::sky::item_tint_source(event);
        imaginary::item::item_tint_source(event);
    }

    fn register_special_model_renderer(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterSpecialModelRendererEvent<'_>,
    ) {
        xp::tank_render::register_special_model_renderer(event);
        gadgets::devnull_screen::register_special_model_renderer(event);
        luggage::render::register_special_model_renderer(event);
    }

    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        glider::pose::set_player_pose(event);
        sleep::sleeping_bag_render::set_player_pose(host, event);
    }

    fn render_player_post(&self, _: &dyn ClientHost, event: &mut RenderPlayerPostEvent<'_>) {
        glider::render::render_player_post(event);
    }

    fn render_player_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        crane::draw_line::render_player_pre(host, event);
        Flow::Continue
    }

    fn render_non_living_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        xp::xp_orb_look::render_non_living_pre(host, event)
    }

    fn consume_effect(&self, host: &mut dyn ServerHost, event: &mut ConsumeEffectEvent<'_>) {
        gadgets::tasty_clay::consume_effect(host, event);
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        gadgets::bricks::living_drops(host, event);
        enchant::explosive::living_drops(host, event);
        decor::trophy_drop::living_drops(host, event);
        death::drops::living_drops(host, event);
        Flow::Continue
    }

    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        gadgets::devnull::item_picked_up(host, event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        gadgets::brick_key::client_tick_post(host);
        gadgets::cursor::client_tick_post(host);
        gadgets::info_book_screen::close(host);
        gadgets::info_book_screen::client_tick_post(host);
        gadgets::sound_events::client_tick_post(host);
        glider::keys::client_tick_post(host);
        glider::audio::client_tick_post(host);
        glider::render::client_tick_post(host);
        guide::shape_draw::client_tick_post();
        maps::cartographer_draw::client_tick_post(host);
        eye::golden_eye_render::client_tick_post(host);
        maps::hologram::client_tick_post(host);
        maps::data::client_tick_post(host);
        crane::control::client_tick_post(host);
        crane::draw_line::client_tick_post(host);
        egg::golden_egg_draw::client_tick_post(host);
        egg::mini_me_skin::client_tick_post(host);
    }

    fn screen_opening(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        gadgets::brick_key::screen_opening(host, event)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        gadgets::brick_key::screen_key_pressed_pre(host, event);
        if paint::mixer_screen::screen_key_pressed_pre(host, event) == Flow::Cancel {
            return Flow::Cancel;
        }
        gadgets::info_book_screen::screen_key_pressed_pre(host, event)
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        paint::mixer_screen::screen_char_typed_pre(host, event)
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        paint::mixer_screen::screen_mouse_dragged_pre(host, event);
        machines::autoenchantmenttable_screen::screen_mouse_dragged_pre(host, event);
        machines::tabs::screen_mouse_dragged_pre(host, event);
        maps::projector_screen::screen_mouse_dragged_pre(host, event);
        Flow::Continue
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        maps::projector_screen::screen_mouse_scrolled_pre(host, event);
        Flow::Continue
    }

    fn screen_render_foreground(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenRenderForegroundEvent<'_>,
    ) {
        paint::drawing_table_screen::screen_render_foreground(host, event);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        gadgets::info_book_screen::screen_render_post(host, event);
        machines::tabs::screen_render_post(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        machines::tabs::screen_mouse_button_pressed_pre(host, event);
        maps::projector_screen::screen_mouse_button_pressed_pre(host, event);
        gadgets::info_book_screen::screen_mouse_button_pressed_pre(host, event)
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        gadgets::info_book_join::player_logged_in(host, event.player);
        glider::entity::player_logged_in(host, event.player);
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        glider::entity::player_logged_out(host, event.player);
    }

    fn block_interaction_range(&self, _: &dyn LoopContext, event: &mut BlockInteractionRangeEvent) {
        gadgets::cursor::block_interaction_range(event);
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if let Flow::Cancel = imaginary::targeting::right_click_block(&host, event) {
            return Flow::Cancel;
        }
        gadgets::cursor::right_click_block(host, event);
        Flow::Continue
    }

    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        gadgets::sound_events::register_render_pipelines(event);
        glider::render::register_render_pipelines(event);
        decor::sky_draw::register_render_pipelines(event);
        luggage::render::register_render_pipelines(event);
        maps::cartographer_draw::register_render_pipelines(event);
        eye::golden_eye_render::register_render_pipelines(event);
        maps::projector_draw::register_render_pipelines(event);
        guide::shape_draw::register_render_pipelines(event);
        crane::draw_backpack::register_render_pipelines(event);
        crane::draw_line::register_render_pipelines(event);
        egg::golden_egg_draw::register_render_pipelines(event);
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        gadgets::sound_events::resources_loaded(host);
        glider::render::resources_loaded(host);
        decor::sky_draw::resources_loaded(host);
        luggage::render::resources_loaded(host);
        maps::cartographer_draw::resources_loaded(host);
        eye::golden_eye_render::resources_loaded(host);
        maps::projector_draw::resources_loaded(host);
        guide::shape_draw::resources_loaded(host);
        crane::draw_backpack::resources_loaded(host);
        crane::draw_line::resources_loaded(host);
        egg::golden_egg_draw::resources_loaded(host);
        imaginary::draw::resources_loaded(host);
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        gadgets::sound_events::resources_loaded(host);
        glider::render::resources_loaded(host);
        decor::sky_draw::resources_loaded(host);
        luggage::render::resources_loaded(host);
        maps::cartographer_draw::resources_loaded(host);
        eye::golden_eye_render::resources_loaded(host);
        maps::projector_draw::resources_loaded(host);
        guide::shape_draw::resources_loaded(host);
        crane::draw_backpack::resources_loaded(host);
        crane::draw_line::resources_loaded(host);
        egg::golden_egg_draw::resources_loaded(host);
        imaginary::draw::resources_loaded(host);
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        gadgets::sound_events::play_sound(event);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        gadgets::sound_events::render_level_stage(host, event);
        decor::sky_draw::render_level_stage(event);
        luggage::render::render_level_stage(event);
        world::cannon_render::render_level_stage(event);
        glider::render::render_level_stage(host, event);
        guide::controls::draw_outline(host, event);
        guide::shape_draw::render_level_stage(event);
        maps::cartographer_draw::render_level_stage(host, event);
        eye::golden_eye_render::render_level_stage(host, event);
        maps::projector_draw::render_level_stage(host, event);
        crane::draw_backpack::render_level_stage(host, event);
        crane::draw_line::render_level_stage(host, event);
        egg::golden_egg_draw::render_level_stage(host, event);
    }

    fn loot_table_load(&self, _: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        gadgets::sonicglasses::loot_table_load(event);
        decor::donation_station::loot_table_load(event);
        imaginary::loot::loot_table_load(event);
        paint::paint_brush::loot_table_load(event);
        paint::stencil::loot_table_load(event);
    }

    fn client_player_clone(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerCloneEvent) {
        gadgets::pedometer_tracker::player_replaced();
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        gadgets::pedometer_tracker::player_replaced();
        gadgets::sound_events::left_the_world();
        glider::entity::left_the_world();
        glider::render::left_the_world();
        guide::shape_draw::left_the_world();
        imaginary::draw::left_the_world();
        paint::canvas_draw::left_the_world();
        luggage::render::left_the_world();
        maps::cartographer_draw::left_the_world();
        eye::golden_eye_render::left_the_world();
        maps::hologram::left_the_world(host);
        maps::projector_draw::left_the_world();
        maps::data::left_the_world();
        crane::backpack::left_the_world();
        crane::control::left_the_world();
        crane::draw_line::left_the_world();
        egg::golden_egg_draw::left_the_world();
        egg::mini_me_skin::left_the_world();
    }

    fn register_item_models(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterItemModelsEvent<'_>,
    ) {
        gadgets::pedometer::register_item_models(event);
        glider::hand::register_item_models(event);
        decor::trophy_draw::register_item_models(event);
        imaginary::item::register_item_models(event);
        crane::control::register_item_models(event);
    }

    fn item_model_update(&self, host: &dyn ClientHost, event: &mut ItemModelUpdateEvent<'_>) {
        gadgets::pedometer::item_model_update(host, event);
        glider::hand::item_model_update(event);
        decor::trophy_draw::item_model_update(event);
        imaginary::item::item_model_update(event);
        crane::control::item_model_update(event);
    }

    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        decor::trophy_draw::standalone_models(event);
        imaginary::draw::standalone_models(event);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            config::MOD_ID,
            ConfigKind::Common,
            &config::default_text(),
        ));
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        take_config(event.config, config::load);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        take_config(event.config, config::reload);
    }
}

/// Every mod hears every mod's files.
fn take_config(file: &ConfigFile, take: fn(&str) -> Vec<String>) {
    if file.mod_id == config::MOD_ID {
        for problem in take(&file.text) {
            log::warn!("{}: {problem}", file.file);
        }
    }
}
