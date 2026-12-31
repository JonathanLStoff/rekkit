mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct BloodMagic;

#[mod_api::horizon_mod]
impl mod_api::Hooks for BloodMagic {
    fn register_entity_renderers(
        &self,
        _context: &mod_api::RegistrationContext,
        event: &mut mod_api::RegisterEntityRenderersEvent<'_>,
    ) {
        glue::demon_render::register(event);
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        rekkit_hooks::clicks::menu_opened(host, event);
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        glue::register(r);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        glue::config::register(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        glue::config::read(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        glue::config::read(event.config);
    }

    fn anvil_update(&self, host: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
        if let HostSide::Server(server) = host {
            glue::bound::anvil(&*server, event);
        }
        Flow::Continue
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        glue::reagent::drops(level, event);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        glue::meteor::stopping(host);
        logging::write_down(host);
    }

    fn server_stopped(&self, host: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::projectile::stopped(host);
        glue::network::stopped(host);
        glue::altar::stopped();
        glue::bound::stopped();
        glue::ritual::stopped();
        glue::effects::stopped();
        glue::demon::forget();
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Server(server) = host {
            glue::tool::right_click_item(HostSide::Server(&mut *server), event);
            return rekkit_hooks::clicks::block_goes_first(HostSide::Server(server), event);
        }
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        glue::tool::break_block(host, event);
        glue::bound_tools::broke(host, event);
        Flow::Continue
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        match &host {
            HostSide::Server(server) => glue::bound_tools::break_speed(&**server, event),
            HostSide::Client(client) => glue::bound_tools::break_speed(&**client, event),
        }
        glue::tool::break_speed(host, event);
        Flow::Continue
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        glue::bound_tools::attack_entity(host, event)
    }

    fn player_harvest_check(&self, host: HostSide, event: &mut PlayerHarvestCheckEvent) {
        glue::tool::harvest_check(host, event);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        glue::effects::entity_tick_pre(host, event);
        glue::demon::tick(host, event);
        Flow::Continue
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        glue::demon::interact(host, event)
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        glue::flask::finish(host, event);
    }

    fn living_change_target(
        &self,
        host: &dyn Host,
        event: &mut LivingChangeTargetEvent<'_>,
    ) -> Flow {
        glue::demon::change_target(host, event)
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::projectile::tick(host, event.level);
            glue::meteor::tick(host, event.level);
            glue::network::tick(host, event.level);
            glue::altar::tick(host, event.level);
            glue::mimic::tick(host, event.level);
        }
    }

    fn living_incoming_damage(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if matches!(glue::effects::hit(event, level), Flow::Cancel) {
            return Flow::Cancel;
        }
        glue::bound::hit(event);
        glue::demon::hit(event, level);
        Flow::Continue
    }

    fn armor_hurt(&self, host: &mut dyn ServerHost, event: &mut ArmorHurtEvent<'_>) -> Flow {
        glue::bound::armor_hurt(host, event);
        Flow::Continue
    }

    fn living_jump_power(&self, _: &dyn LoopContext, event: &mut LivingJumpPowerEvent<'_>) {
        glue::effects::jump_power(event);
    }

    fn living_speed(&self, _: &dyn LoopContext, event: &mut LivingSpeedEvent<'_>) {
        glue::effects::speed(event);
    }

    fn ender_entity_teleport(
        &self,
        _: &dyn LoopContext,
        event: &mut EnderEntityTeleportEvent<'_>,
    ) -> Flow {
        glue::effects::ender_teleport(event)
    }

    fn ender_pearl_teleport(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EnderPearlTeleportEvent<'_>,
    ) -> Flow {
        glue::effects::pearl_teleport(&*host, event)
    }

    fn living_conversion_pre(
        &self,
        _: &mut dyn ServerHost,
        event: &mut LivingConversionPreEvent<'_>,
    ) -> Flow {
        if event.kind.starts_with("blood_rust:") {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        glue::demon::join(host, event);
        Flow::Continue
    }

    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        glue::demon::experience(host, event);
        Flow::Continue
    }

    fn play_level_sound_at_position(
        &self,
        host: HostSide,
        event: &mut PlayLevelSoundAtPositionEvent<'_>,
    ) -> Flow {
        match host {
            HostSide::Server(host) => glue::demon::voice(host, event),
            HostSide::Client(_) => Flow::Continue,
        }
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        glue::demon_placer::drops(host, event);
        glue::shard::drops(host, event);
        Flow::Continue
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::bound::tick(host, event.player);
            glue::pack::tick(host, event.player);
        }
    }

    fn mob_spawn_placement_check(
        &self,
        host: &dyn Host,
        event: &mut MobSpawnPlacementCheckEvent<'_>,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let at = [x, y, z].map(|c| f64::from(c) + 0.5);
        glue::ritual::spawn_check(
            host,
            event.level,
            event.kind,
            event.reason,
            at,
            event.result,
        );
    }

    fn mob_spawn_position_check(
        &self,
        host: &dyn Host,
        event: &mut MobSpawnPositionCheckEvent<'_>,
    ) {
        glue::ritual::spawn_check(
            host,
            event.level,
            event.kind,
            event.reason,
            event.pos,
            event.result,
        );
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        glue::blood_light::animate_tick(host, event);
        glue::incense::animate_tick(host, event);
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        glue::sigil_holding::scroll(host, event);
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        glue::network::tooltip(host, event);
        glue::sigil::tooltip(host, event);
        glue::bound_tools::tooltip(host, event);
        glue::flask::tooltip(host, event);
        glue::ritual_items::tooltip(host, event);
        glue::ritual_tools::tooltip(host, event);
        glue::altar::tooltip(host, event);
        glue::incense::tooltip(host, event);
        glue::reagent::tooltip(host, event);
        glue::demon_placer::tooltip(host, event);
        glue::teleposer::tooltip(host, event);
    }

    fn register_item_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterItemTintSourcesEvent<'_>,
    ) {
        event.sources.push(glue::reagent::TINT.into());
    }

    fn item_tint_source(&self, _: &dyn ClientHost, event: &mut ItemTintSourceEvent<'_>) {
        glue::reagent::tint(event);
    }

    fn item_model_property(&self, _: &dyn ClientHost, event: &mut ItemModelPropertyEvent<'_>) {
        glue::reagent::model_property(event);
    }

    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn Host,
        event: &mut EditCreativeModeTabContentsEvent<'_>,
    ) {
        glue::reagent::creative(host, event);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        glue::command::register_commands(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if glue::command::run_command(host, event.command) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn loot_table_load(&self, _: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        glue::loot::loot_table_load(event);
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        glue::player_respawned(host, event);
    }
}
