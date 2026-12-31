pub mod entities;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct BalkonsWeaponmod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for BalkonsWeaponmod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        entities::register(r);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        entities::register_entity_renderers(event);
    }

    fn register_entity_render_state_modifiers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
    ) {
        entities::projectile::register_render_state(event);
        entities::cannon::register_render_state(event);
    }

    fn submit_custom_geometry(
        &self,
        _: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        entities::shots::draw_tracers(event);
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind == entities::dummy::DUMMY {
            return entities::dummy::interact(host, event);
        }
        entities::cannon::interact(host, event)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        entities::cannon::attack_entity(host, event);
        Flow::Continue
    }

    fn lightning_strike(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LightningStrikeEvent<'_>,
    ) -> Flow {
        entities::cannon::lightning_strike(host, event);
        Flow::Continue
    }

    fn explosion_prime(&self, _: &mut dyn ServerHost, event: &mut ExplosionPrimeEvent) {
        entities::cannon::explosion_prime(event);
    }

    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        entities::cannon::explosion_detonate(host, event);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        entities::projectile::server_stopped();
    }
}
