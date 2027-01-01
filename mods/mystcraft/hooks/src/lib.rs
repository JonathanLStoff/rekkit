mod ages;
mod blocks;
mod book_screen;
mod commands;
mod entities;
mod holder_items;
mod holders;
mod instability;
mod items;
mod link_particle;
mod loot;
mod machines;
mod page_art;
mod portal;
mod sky;
mod travel;
mod villager;
mod volcano;
mod weather;
mod worldgen;

use mod_api::*;
use rekkit_hooks::{clicks, logging};
use std::sync::Mutex;

const MOD_ID: &str = "mystcraft";

static CONFIG: Mutex<Option<ex::config::Config>> = Mutex::new(None);

pub fn config() -> ex::config::Config {
    CONFIG
        .lock()
        .ok()
        .and_then(|config| config.clone())
        .unwrap_or_default()
}

struct Toggle(&'static str);

impl LoadCondition for Toggle {
    fn test(&self, _args: &serde_json::Value) -> Result<bool, ConditionError> {
        Ok(ex::recipes::enabled(&config(), self.0))
    }
}

fn read_config(file: &ConfigFile) {
    if file.mod_id != MOD_ID {
        return;
    }
    let parsed = ex::config::Config::parse(&file.text);
    commands::set_instability(parsed.instability);
    if let Ok(mut config) = CONFIG.lock() {
        *config = Some(parsed);
    }
}

#[derive(Default)]
pub struct MystcraftHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for MystcraftHooks {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        logging::register();
        ages::register(r);
        entities::meteor::register(r);
        entities::linkbook_entity::register(r);
        blocks::register(r);
        book_screen::register(r);
        holders::register(r);
        items::register(r);
        link_particle::register(r);
        machines::register(r);
        page_art::register(r);
        portal::register(r);
        sky::register(r);
        volcano::register(r);
        worldgen::register(r);
    }

    fn register_particle_providers(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        link_particle::register_providers(event);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        let text = ex::config::default_text();
        event
            .configs
            .push(mod_api::Config::new(MOD_ID, ConfigKind::Common, &text));
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        read_config(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        read_config(event.config);
    }

    fn item_tooltip(&self, _host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        items::tooltip(event);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        machines::client_tick(host);
        book_screen::client_tick(host);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if book_screen::click(host, event)
            || machines::press(host, on_window(event.screen), event.button)
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        match machines::title::key(host, event.key, event.modifiers) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        match machines::title::typed(host, event.c) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if book_screen::wheel(host, event.scroll[1]) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn sky_environment(&self, _host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
        sky::sky_environment(event);
    }

    fn compute_cloud_color(&self, _host: &dyn ClientHost, event: &mut ComputeCloudColorEvent<'_>) {
        sky::compute_cloud_color(event);
    }

    fn compute_fog_color(&self, _host: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        sky::compute_fog_color(event);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        sky::render_level_stage(host, event);
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        clicks::menu_opened(host, event);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        items::notebook_menu::clicked(host, event.uuid, event.window);
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        items::notebook_menu::closed(host, event.uuid, event.window);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        clicks::block_goes_first(host, event)
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        machines::broken(host, event.pos);
        Flow::Continue
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            sky::send(host, player, ages::spec(0).as_deref());
        }
        travel::rejoin(host, event.player);
    }

    fn level_tick_pre(&self, host: HostSide, event: &mut LevelTickPreEvent) {
        if let HostSide::Server(host) = host {
            travel::land(host, event.level);
        }
    }

    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        let spec = ages::slot_of(event.to).and_then(ages::spec);
        if let Some(player) = host.player(event.player) {
            sky::send(host, player, spec.as_deref());
        }
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        commands::register_commands(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if commands::run_command(host, event.command) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn register_load_conditions(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterLoadConditionsEvent<'_>,
    ) {
        for name in ex::recipes::TOGGLED {
            let id = Identifier::parse(&format!("mystcraft:{name}_recipe")).unwrap();
            let _ = event.conditions.register(id, Toggle(name));
        }
    }

    fn loot_table_load(&self, _: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        loot::loot_table_load(event);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        portal::step(host, event);
        Flow::Continue
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        entities::meteor::client_tick(host);
        entities::linkbook_entity::client_tick(host);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        entities::meteor::register_renderers(event);
        entities::linkbook_entity::register_renderers(event);
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind == entities::linkbook_entity::KIND {
            return entities::linkbook_entity::interact(host, event);
        }
        if let HostSide::Server(host) = host {
            villager::interact(host, event);
        }
        None
    }

    fn register_villager_professions(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterVillagerProfessionsEvent<'_>,
    ) {
        villager::professions(&mut *event.professions);
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        ages::load(host);
        commands::load(host);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
        instability::tick(host);
        weather::tick(host);
        blocks::sample_flowing(host);
        volcano::drain(host);
        items::notebook_menu::tick(host);
        travel::settle(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        ages::stopped();
        travel::stopped();
        instability::stopped();
        volcano::stopped();
    }
}

fn on_window(screen: &ScreenView<'_>) -> [f32; 2] {
    let [left, top, ..] = screen.rect;
    [screen.mouse[0] - left, screen.mouse[1] - top]
}
