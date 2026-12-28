//! Oxidized Shards on the engine, run by the `souls` crate's rules.

mod cage;
mod cage_look;
mod collection;
mod crystal;
mod forge;
mod forge_glyphs;
mod forge_screen;
mod settings;
mod shard;
mod spawned_mobs;

use mod_api::*;

#[derive(Default)]
pub struct SoulShards;

#[mod_api::horizon_mod]
impl mod_api::Hooks for SoulShards {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        cage::register(r);
        cage_look::register(r);
        collection::register(r);
        crystal::register(r);
        forge::register(r);
        forge_glyphs::register(r);
        forge_screen::register(r);
        settings::register(r);
        shard::register(r);
        spawned_mobs::register(r);
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        cage::block_changed(level, event);
    }

    fn chunk_unload(&self, _: &mut dyn ServerHost, event: &mut ChunkUnloadEvent<'_>) {
        cage::chunk_unload(event);
    }

    fn level_unload(&self, _: &mut dyn ServerHost, event: &mut LevelUnloadEvent<'_>) {
        cage::level_unload(event);
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        collection::living_death(host, event)
    }

    fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        spawned_mobs::finalize_spawn(host, event)
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        forge_glyphs::block_animate_tick(host, event);
    }

    fn register_special_model_renderer(
        &self,
        context: &RegistrationContext,
        event: &mut RegisterSpecialModelRendererEvent<'_>,
    ) {
        crystal::register_special_model_renderer(context, event);
    }

    fn tags_updated(&self, host: HostSide, event: &mut TagsUpdatedEvent) {
        forge::tags_updated(host, event);
    }

    fn register_configs(&self, host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        settings::register_configs(host, event);
    }

    fn config_loading(&self, host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        settings::config_loading(host, event);
    }

    fn config_reloading(&self, host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        settings::config_reloading(host, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::part_tests::install_parts_fixture;
    use mod_api::testing::with_mods;

    /// One refusal at registration stops the game.
    #[test]
    fn nothing_the_mod_registers_is_refused() {
        let mods = || vec![ModEntry::new("oxidized_shards", Box::new(SoulShards))];
        let installed = with_mods(mods().into(), || install_parts_fixture(&mods()));
        assert_eq!(installed, Ok(()));
    }
}
