mod accessories;
mod armour;
mod blocks;
mod book;
mod fluids;
mod mobs;
mod ranged;
mod smeltery;
mod tables;
mod tool_data;
mod tools;
mod worldgen;

use mod_api::*;

#[derive(Default)]
pub struct TconstructHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for TconstructHooks {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        rekkit_hooks::logging::register();
        tools::register(r);
        tools::weapons::register(r);
        tables::register(r);
        smeltery::register(r);
        fluids::register(r);
        worldgen::register(r);
        mobs::register(r);
        blocks::register(r);
        blocks::thin::register(r);
        ranged::register(r);
        accessories::register(r);
        armour::register(r);
        book::register(r);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        fluids::entity_tick(host, event.entity);
        blocks::landmine::entity_tick(host, event.entity);
        blocks::rail::entity_tick(host, event.entity);
        mobs::tick(host, event);
        Flow::Continue
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        tools::effects::beheading(host, event);
        accessories::died(host, event);
        accessories::hostile_drops(host, event);
        Flow::Continue
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        rekkit_hooks::clicks::menu_opened(host, event);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Server(server) = host {
            if matches!(accessories::use_item(&mut *server, event), Flow::Cancel) {
                return Flow::Cancel;
            }
            return rekkit_hooks::clicks::block_goes_first(HostSide::Server(server), event);
        }
        rekkit_hooks::clicks::block_goes_first(host, event)
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        mobs::join(host, event);
        Flow::Continue
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        mobs::died(host, event);
        tools::weapons::slain(host, event);
        Flow::Continue
    }

    fn living_incoming_damage(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        tools::weapons::incoming(event);
        armour::dodge(event, level)
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        armour::break_speed(host, event);
        Flow::Continue
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        match host {
            HostSide::Server(host) => {
                armour::tick(host, event.player);
            }
            HostSide::Client(host) => {
                armour::client(host, event.player);
                blocks::speed::client(host, event.player);
            }
        }
    }

    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        mobs::experience_drop(host, event);
        Flow::Continue
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        accessories::clicked(host, event.uuid, event.window, event.slot, event.mode);
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        accessories::closed(event.uuid, event.window);
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        armour::finish_use(host, event);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        accessories::logged_in(host, event.player);
        armour::forget(event.player);
    }

    fn player_respawned(&self, _: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        armour::forget(event.player);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        fluids::sample_sources(host);
        blocks::slime_tnt::drain(host);
        rekkit_hooks::logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        rekkit_hooks::logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        blocks::slime_tnt::stopped();
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        tools::tooltip::item_tooltip(host, event);
        ranged::ammo::tooltip(event);
    }

    fn item_durability_cancel(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ItemDurabilityCancelEvent<'_>,
    ) -> Flow {
        tools::wear::durability(host, event);
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if matches!(blocks::barricade::break_block(host, event), Flow::Cancel) {
            return Flow::Cancel;
        }
        tools::dig::break_block(host, event);
        tables::broken(host, event.pos);
        blocks::landmine::broken(host, event.pos);
        worldgen::bushes::broken(host, event.pos);
        smeltery::broken(host, event.pos);
        Flow::Continue
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        blocks::slime_tnt::projectile_impact(host, event);
        Flow::Continue
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        tools::effects::auto_smelt(host, event);
    }

    fn menu_slot_take(&self, host: &mut dyn ServerHost, event: &mut MenuSlotTakeEvent<'_>) {
        tables::taken(host, event);
    }

    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<Zoom> {
        [armour::zoom(host), ranged::bow::zoom(host)]
            .into_iter()
            .flatten()
            .max_by(|a, b| a.factor.total_cmp(&b.factor))
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        accessories::client_tick(host);
        tools::launcher::flush(host);
        tables::flush(host);
        smeltery::client_tick(host);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        ranged::shot_render::client_tick(host);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        ranged::shot_render::register_renderers(event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if book::click(host, event) {
            return Flow::Cancel;
        }
        let [x, y] = event.screen.mouse;
        let [left, top, ..] = event.screen.rect;
        if tables::press(host, [x - left, y - top], event.button) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        match tables::name_field::key(host, event.key, event.modifiers) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        match tables::name_field::typed(host, event.c) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }
}
