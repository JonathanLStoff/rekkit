mod book;
mod creature;
mod crucible;
mod device;
mod effects;
mod eldritch;
mod essentia;
mod flux;
mod focus;
mod gear;
mod golem;
mod ground;
mod grow;
mod hud;
mod index;
mod infusion;
mod knowledge;
mod node;
mod node_gen;
mod paving;
mod placing;
mod plants;
mod recipes;
mod research_screen;
mod research_table;
mod stack;
mod tags;
mod taint;
mod thaumometer;
mod treasure;
mod wand;
mod warp;
mod worktable;
mod worktable_screen;
mod worldgen;
use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct ThaumcraftHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ThaumcraftHooks {
    fn register_entity_renderers(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        creature::register_renderers(event);
        golem::register_renderers(event);
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        rekkit_hooks::clicks::menu_opened(host, event);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        rekkit_hooks::clicks::block_goes_first(host, event)
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        logging::register();
        worldgen::register(r);
        grow::register(r);
        plants::register(r);
        ground::register(r);
        placing::register(r);
        node::register(r);
        focus::register(r);
        crucible::register(r);
        flux::register(r);
        taint::register(r);
        device::register(r);
        knowledge::register(r);
        worktable::register(r);
        gear::register(r);
        research_table::register(r);
        essentia::register(r);
        infusion::register(r);
        book::register(r);
        creature::register(r);
        golem::register(r);
        treasure::register(r);
        effects::register(r);
        eldritch::register(r);
    }

    fn entity_interact(
        &self,
        mut host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        creature::interact(host.reborrow(), event).or_else(|| golem::interact(host, event))
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        golem::drops(host, event);
        creature::drops(host, event);
        gear::died(host, event);
        Flow::Continue
    }

    fn living_death_post(&self, host: &mut dyn ServerHost, event: &mut LivingDeathPostEvent<'_>) {
        creature::death(host, event);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        book::client_tick(host);
        gear::client_tick(host);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        gear::clicked(host, event.uuid, event.window);
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        gear::closed(event.uuid, event.window);
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        match book::key(host, event.key) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if gear::button_click(event) {
            return Flow::Cancel;
        }
        match book::press(host, event.screen.mouse) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        match book::drag(host, event.screen.mouse) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        _: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        book::release(host);
        Flow::Continue
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        book::draw(host, event.draw, event.screen.mouse);
        gear::button_draw(event);
        hud::container_tags(host, event);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        hud::draw(host, event);
    }

    fn right_click_block(&self, mut host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        thaumometer::right_click_block(host.reborrow(), event);
        wand::right_click_block(host.reborrow(), event);
        essentia::right_click_block(host.reborrow(), event);
        infusion::right_click_block(host.reborrow(), event);
        device::right_click_block(host.reborrow(), event);
        node::right_click_block(host.reborrow(), event);
        eldritch::right_click_block(host.reborrow(), event);
        crucible::right_click_block(host, event);
        Flow::Continue
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        gear::logged_in(host, event.player);
        knowledge::logged_in(host, event.player);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        knowledge::register_commands(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if knowledge::run_command(host, event.command) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        ground::animate(host, event);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        paving::listened(event);
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        paving::ticked(host, event);
        crucible::dropped(host, event);
        device::infernal_furnace::dropped(host, event);
        essentia::advanced_furnace::dropped(host, event);
        device::grate::dropped(host, event);
        device::hungry_chest::dropped(host, event);
        effects::dropped(host, event);
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        eldritch::portal_step(host, event);
        creature::tick(host, event);
        golem::tick(host, event);
        Flow::Continue
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        gear::effects::hurt(event);
        gear::runic::hurt(event);
        creature::hit(event);
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        creature::join(host, event);
        golem::join(host, event);
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        wand::tooltip(host, event);
        focus::tooltip(event);
        essentia::tooltip(event);
        gear::runic::tooltip(host, event);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            wand::tick(host, event.player.uuid());
            thaumometer::tick(host, event.player.uuid());
            gear::effects::tick(host, event.player);
            gear::runic::tick(host, event.player);
            warp::tick(host, event.player);
            effects::tick(host, event.player);
        }
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        effects::finish(host, event);
    }

    fn player_stop_using_item(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerStopUsingItemEvent<'_>,
    ) {
        focus::stop(event.player);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        device::ear::tick(host);
        eldritch::tick(host);
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        creature::forget();
        golem::forget();
        device::ear::forget();
        device::relay::forget();
        logging::write_down(host);
    }

    fn menu_slot_take(&self, host: &mut dyn ServerHost, event: &mut MenuSlotTakeEvent<'_>) {
        worktable::taken(host, event);
    }

    fn player_container_close(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        worktable::closed(event);
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if node::broken(host, event.pos) {
            return Flow::Cancel;
        }
        worktable::broken(host, event.pos);
        crucible::broken(host, event.pos);
        device::mirror::broken(host, event.pos);
        device::lamp::broken(host, event.pos);
        device::infernal_furnace::broken(host, event.pos);
        essentia::broken(host, event.pos);
        device::deconstruction::broken(host, event.pos);
        device::hungry_chest::broken(host, event.pos);
        device::manipulator::broken(host, event.pos);
        device::bore::broken(host, event.pos);
        if device::brain_jar::broken(host, event.pos) {
            return Flow::Cancel;
        }
        device::spa::broken(host, event.pos);
        infusion::broken(host, event.pos);
        research_table::broken(host, event.pos);
        Flow::Continue
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        if let HostSide::Server(host) = host {
            device::ward::break_speed(host, event);
            node::break_speed(host, event);
        }
        Flow::Continue
    }

    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        device::ward::explosion_detonate(host, event);
        node::explosion_detonate(host, event);
    }

    fn note_block_play(
        &self,
        _: &dyn mod_api::LevelHost,
        event: &mut NoteBlockPlayEvent<'_>,
    ) -> Flow {
        device::ear::note_block_play(event);
        Flow::Continue
    }
}
