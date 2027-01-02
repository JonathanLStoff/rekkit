mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct ChargingBench;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ChargingBench {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        logging::register();
        let ic2 = ctx.mods().ids().any(|id| id == "inrustrialcraft_2");
        glue::register(r, ic2);
    }

    fn right_click_block(&self, side: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        glue::right_click_block(side, event);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
