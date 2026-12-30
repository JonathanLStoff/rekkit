mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct AdvancedMachines;

#[mod_api::horizon_mod]
impl mod_api::Hooks for AdvancedMachines {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        glue::register(r);
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        glue::machines::opened(host, event);
    }

    fn container_click(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ContainerClickEvent<'_>,
    ) -> Flow {
        glue::machines::clicked(host, event);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        glue::machines::server_stopped();
        logging::write_down(host);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(glue::effects::config());
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        glue::effects::configure(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        glue::effects::configure(event.config);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        glue::effects::hush(host);
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        glue::effects::smoke(host, event);
    }
}
