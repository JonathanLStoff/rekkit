//! InrustrialCraft 2 on the engine: it reads the world, lets the `ic2` crate decide and writes it back.

mod glue;

use mod_api::*;
use rekkit_hooks::Game;

#[derive(Default)]
pub struct IndustrialCraft;

#[mod_api::horizon_mod]
impl mod_api::Hooks for IndustrialCraft {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        glue::register(r);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::net::stopped();
        glue::generators::stopped();
        glue::shield::forget();
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        glue::items::lines(host, event);
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        event.cancelled |= glue::tools::strip(host, event.pos);
        glue::crops::left_click(host, event.pos);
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
        glue::explosives::fly(host, event);
        glue::blast::irradiate(host, event.entity);
        Flow::Continue
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => glue::explosives::defuse(host, event)
                .or_else(|| glue::tools::paint_sheep(host, event)),
            HostSide::Client(_) => None,
        }
    }

    fn level_tick_post(&self, host: HostSide, _: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::explosives::tick(host);
            glue::scaffold::tick(host);
            glue::tree::tick(host);
            glue::sheets::tick(host);
            glue::foam::tick(host);
        }
    }

    fn container_opening(
        &self,
        _: &mut dyn ServerHost,
        event: &mut ContainerOpeningEvent<'_>,
    ) -> Flow {
        glue::personal::opening(event.player);
        Flow::Continue
    }

    fn container_click(&self, _: &mut dyn ServerHost, event: &mut ContainerClickEvent<'_>) -> Flow {
        event.cancelled |= glue::personal::refuses(event);
        Flow::Continue
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        if let HostSide::Server(host) = host {
            glue::consumables::finished(host, event.stack);
        }
    }

    fn prepare_item_craft_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        glue::keeps::result(host, event);
    }

    fn living_fall(&self, context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if context.side() == LoopSide::Server {
            glue::shield::fall(event);
        }
        Flow::Continue
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        glue::gear::strike(event);
        glue::shield::hit(event);
        Flow::Continue
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        match host {
            HostSide::Server(host) => {
                glue::gear::hold(host, event.player);
                glue::shield::tick(host, &event.player);
                glue::armour::tick(host, &event.player);
                glue::fence::tick(host, event.player);
            }
            HostSide::Client(host) => glue::motion::client(host, event.player),
        }
    }

    fn player_input(&self, _: &mut dyn ServerHost, event: &mut PlayerInputEvent<'_>) {
        glue::motion::pressed(event.player, event.flags);
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        glue::gear::break_speed(host, event);
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let player = host.acting_player().map(|player| player.uuid());
        if let (Some(player), Some(mut game)) = (player, Game::new(host))
            && !glue::personal::may_take(&mut game, event.pos, player)
        {
            event.cancelled = true;
            return Flow::Continue;
        }
        glue::gear::break_block(host, event);
        Flow::Continue
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        glue::kit::hush(host);
        glue::scaffold::keys(host);
        glue::sheets::keys(host);
        glue::fence::boots(host);
        glue::gear::saw(host);
    }
}
