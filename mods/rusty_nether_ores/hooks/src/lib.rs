//! Rusty Nether Ores on the engine, run by the `nether` crate's rules.
//!
//! Each hook only forwards to the module that owns it; the behaviour goes there.

mod armed_ore;
mod drops;
mod hazards;
mod hellfish;
mod settings;
mod worldgen;

use mod_api::*;

#[derive(Default)]
pub struct NetherOres;

#[mod_api::horizon_mod]
impl mod_api::Hooks for NetherOres {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        // Settings first: the other modules read them.
        settings::register(r, ctx);
        drops::register(r, ctx);
        hazards::register(r, ctx);
        armed_ore::register(r, ctx);
        hellfish::register(r, ctx);
        worldgen::register(r, ctx);
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        drops::block_drops(level, event)
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        hazards::player_destroyed_block(host, event);
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        hazards::block_changed(level, event);
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            hazards::level_tick(host, event.level);
        }
    }

    fn level_unload(&self, _: &mut dyn ServerHost, event: &mut LevelUnloadEvent<'_>) {
        hazards::level_unload(event);
    }

    fn server_tick(&self, _: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        hazards::server_tick(event);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        hazards::server_stopped();
    }

    fn entity_invulnerability_check(
        &self,
        level: LevelSide<'_>,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        hellfish::entity_invulnerability_check(level, event);
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        hellfish::entity_join_level(host, event)
    }

    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn Host,
        event: &mut EditCreativeModeTabContentsEvent<'_>,
    ) {
        hellfish::edit_creative_mode_tab_contents(host, event);
    }

    fn register_entity_renderers(
        &self,
        ctx: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        armed_ore::register_entity_renderers(ctx, event);
        hellfish::register_entity_renderers(ctx, event);
    }
}
