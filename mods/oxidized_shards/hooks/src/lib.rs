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
mod told;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct SoulShards;

#[mod_api::horizon_mod]
impl mod_api::Hooks for SoulShards {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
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

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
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

    /// Registers `ours`, or nothing, then the recipe serializer `name` once more.
    struct Again {
        ours: Option<SoulShards>,
        name: String,
    }

    impl mod_api::Hooks for Again {
        fn subscribed(&self) -> &'static [Option<mod_api::HookId>] {
            SoulShards.subscribed()
        }

        fn register(&self, r: &mut dyn Registrar, context: &RegistrationContext) {
            if let Some(ours) = &self.ours {
                ours.register(r, context);
            } else {
                r.register_recipe_type(&self.name);
            }
            r.register_raw_recipe_serializer(&self.name, &self.name);
        }
    }

    fn install_again(ours: Option<SoulShards>, name: &str) -> Result<(), String> {
        let name = name.to_string();
        let again = Box::new(Again { ours, name });
        let mods = vec![ModEntry::new("oxidized_shards", again)];
        install_parts_fixture(&mods).map_err(|error| format!("{error:?}"))
    }

    /// The game skips a recipe file whose serializer is not registered. The engine does not list
    /// the registered ones, but refuses a second one of the same name.
    #[test]
    fn every_recipe_type_of_the_content_is_registered() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/data/oxidized_shards/recipe"
        );
        let mut types = std::collections::BTreeSet::new();
        for file in std::fs::read_dir(folder).unwrap() {
            let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
            let json: serde_json::Value = serde_json::from_str(&text).unwrap();
            let name = json["type"].as_str().unwrap();
            if name.starts_with("oxidized_shards:") {
                types.insert(name.to_string());
            }
        }
        assert!(types.contains(forge::ID));
        for name in types {
            assert_eq!(install_again(None, &name), Ok(()), "{name} alone");
            let twice = install_again(Some(SoulShards), &name).expect_err(&name);
            let refusal = format!("registered recipe serializer {name} twice");
            assert!(twice.contains(&refusal), "{name}: {twice}");
        }
    }
}
