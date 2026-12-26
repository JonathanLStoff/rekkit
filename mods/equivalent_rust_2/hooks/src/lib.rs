//! Equivalent Rust 2 on the engine: it reads the world, lets the `ee2` crate decide and writes it back.

mod glue;

use mod_api::*;

#[derive(Default)]
pub struct EquivalentExchange;

#[mod_api::horizon_mod]
impl mod_api::Hooks for EquivalentExchange {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        glue::register(r);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::charged::stopped();
        glue::tablet::stopped();
        glue::mercurial::stopped();
        glue::bags::stopped();
        glue::tools::stopped();
        glue::projectile::stopped();
        glue::smite::stopped();
        glue::nova::stopped();
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::charged::sweep();
            glue::projectile::tick(host, event);
            glue::smite::tick(host, event);
            glue::nova::tick(host, event);
        }
    }

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        glue::condenser::lid(host, event);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let (slot, button, mode) = (event.slot, event.button, event.mode);
        glue::tablet::clicked(host, event.uuid, event.window, slot, button, mode);
        glue::mercurial::clicked(host, event.uuid, event.window, slot, button, mode);
        glue::bags::clicked(host, event.uuid, event.window, slot, button, mode);
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        glue::tablet::closed(host, event.uuid, event.window);
        glue::mercurial::closed(host, event.uuid, event.window);
        glue::bags::closed(event.uuid, event.window);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::charged::tick(host, event.player);
            glue::passive::talisman_tick(host, event.player);
            glue::rings::player_tick(host, event.player);
            glue::armour::player_tick(host, event.player);
            glue::bags::player_tick(host, event.player);
        }
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        glue::nova::left_click(host, event);
        Flow::Continue
    }

    /// Without this the engine tells no entity's tick.
    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        glue::nova::burn(host, event);
        Flow::Continue
    }

    fn hears_projectile_impacts(&self, _: &dyn Host, event: &mut HearsProjectileImpactsEvent) {
        event.hears |= glue::projectile::hears();
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        glue::projectile::impact(host, event);
        Flow::Continue
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        glue::tools::break_speed(host, event);
        Flow::Continue
    }

    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        glue::tools::block_drops(event);
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        glue::tools::broke(host, event);
        Flow::Continue
    }

    fn prepare_item_craft_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        glue::crafting::result(host, event);
    }

    fn prepare_block_craft(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareBlockCraftEvent<'_>,
    ) {
        glue::crafting::block_result(host, event);
    }

    fn living_jump_power(&self, _: &dyn LoopContext, event: &mut LivingJumpPowerEvent<'_>) {
        event.power += glue::armour::jump_boost(event.entity);
    }

    fn entity_invulnerability_check(
        &self,
        _: LevelSide<'_>,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        glue::armour::fireproof(event);
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        glue::tools::strike(event);
        glue::armour::hurt(event);
        Flow::Continue
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        glue::charged::keys(host);
    }
}
