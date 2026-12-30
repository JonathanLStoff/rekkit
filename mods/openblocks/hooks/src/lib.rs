//! OpenBlocks on the engine, run by the group modules' rules.
//!
//! Each hook only forwards to the group that owns it; the behaviour goes there.

mod base;
mod simple;
mod transport;
mod redstone;
mod decor;
mod gadgets;
mod xp;
mod world;
mod paint;
mod imaginary;
mod guide;
mod glider;
mod luggage;
mod death;
mod sleep;
mod machines;
mod maps;
mod crane;
mod enchant;
mod eye;
mod egg;

use mod_api::*;
use ox::base::config;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct OpenBlocks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for OpenBlocks {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        // Without this and `write_down`, no `log::` line of the mod reaches the game's log.
        logging::register();
        base::blacklist::register(r, ctx);
        base::game_rules::register(r, ctx);
        base::pointer::register(r, ctx);
        base::radio_villager::register(r, ctx);
        crane::backpack::register(r, ctx);
        crane::carried::register(r, ctx);
        crane::control::register(r, ctx);
        crane::draw_backpack::register(r, ctx);
        crane::draw_carried::register(r, ctx);
        crane::draw_line::register(r, ctx);
        crane::ends::register(r, ctx);
        crane::magnet::register(r, ctx);
        death::command::register(r, ctx);
        death::draw::register(r, ctx);
        death::drops::register(r, ctx);
        death::grave::register(r, ctx);
        death::store::register(r, ctx);
        decor::donation_station::register(r, ctx);
        decor::donation_station_screen::register(r, ctx);
        decor::flag::register(r, ctx);
        decor::sky::register(r, ctx);
        decor::sky_draw::register(r, ctx);
        decor::trophy::register(r, ctx);
        decor::trophy_behaviour_creeper_skeleton::register(r, ctx);
        decor::trophy_behaviour_drop::register(r, ctx);
        decor::trophy_behaviour_enderman::register(r, ctx);
        decor::trophy_behaviour_fire_potions::register(r, ctx);
        decor::trophy_behaviour_world_placement::register(r, ctx);
        decor::trophy_draw::register(r, ctx);
        decor::trophy_drop::register(r, ctx);
        egg::golden_egg::register(r, ctx);
        egg::golden_egg_draw::register(r, ctx);
        egg::golden_egg_lift::register(r, ctx);
        egg::mini_me::register(r, ctx);
        egg::mini_me_ai::register(r, ctx);
        egg::mini_me_skin::register(r, ctx);
        enchant::commands::register(r, ctx);
        enchant::explosive::register(r, ctx);
        enchant::last_stand::register(r, ctx);
        enchant::luck::register(r, ctx);
        enchant::registry::register(r, ctx);
        eye::golden_eye::register(r, ctx);
        eye::golden_eye_entity::register(r, ctx);
        eye::golden_eye_render::register(r, ctx);
        eye::recharge::register(r, ctx);
        gadgets::brick_key::register(r, ctx);
        gadgets::bricks::register(r, ctx);
        gadgets::cursor::register(r, ctx);
        gadgets::devnull::register(r, ctx);
        gadgets::devnull_screen::register(r, ctx);
        gadgets::info_book::register(r, ctx);
        gadgets::info_book_join::register(r, ctx);
        gadgets::info_book_screen::register(r, ctx);
        gadgets::pedometer::register(r, ctx);
        gadgets::pedometer_tracker::register(r, ctx);
        gadgets::slimalyzer::register(r, ctx);
        gadgets::sonicglasses::register(r, ctx);
        gadgets::sound_events::register(r, ctx);
        gadgets::tasty_clay::register(r, ctx);
        gadgets::wrench::register(r, ctx);
        glider::audio::register(r, ctx);
        glider::entity::register(r, ctx);
        glider::hand::register(r, ctx);
        glider::item::register(r, ctx);
        glider::keys::register(r, ctx);
        glider::pose::register(r, ctx);
        glider::render::register(r, ctx);
        guide::block_entity::register(r, ctx);
        guide::block_model::register(r, ctx);
        guide::builder::register(r, ctx);
        guide::builder_orbit::register(r, ctx);
        guide::controls::register(r, ctx);
        guide::item::register(r, ctx);
        guide::shape_draw::register(r, ctx);
        imaginary::block_entity::register(r, ctx);
        imaginary::draw::register(r, ctx);
        imaginary::eraser::register(r, ctx);
        imaginary::glasses::register(r, ctx);
        imaginary::item::register(r, ctx);
        imaginary::loot::register(r, ctx);
        imaginary::recipes::register(r, ctx);
        imaginary::targeting::register(r, ctx);
        imaginary::walk::register(r, ctx);
        luggage::damage::register(r, ctx);
        luggage::drop::register(r, ctx);
        luggage::footstep::register(r, ctx);
        luggage::interact::register(r, ctx);
        luggage::lightning::register(r, ctx);
        machines::autoanvil::register(r, ctx);
        machines::autoenchantmenttable::register(r, ctx);
        machines::sprinkler::register(r, ctx);
        machines::vacuumhopper::register(r, ctx);
        machines::xpbottler::register(r, ctx);
        maps::builder::register(r, ctx);
        maps::cartographer::register(r, ctx);
        maps::cartographer_draw::register(r, ctx);
        maps::data::register(r, ctx);
        maps::hologram::register(r, ctx);
        maps::items::register(r, ctx);
        maps::mapping::register(r, ctx);
        maps::projector::register(r, ctx);
        maps::projector_draw::register(r, ctx);
        maps::projector_screen::register(r, ctx);
        maps::recipes::register(r, ctx);
        paint::canvas_draw::register(r, ctx);
        paint::drawing_table_screen::register(r, ctx);
        paint::mixer::register(r, ctx);
        paint::mixer_screen::register(r, ctx);
        redstone::bear_trap::register(r, ctx);
        redstone::bigbutton::register(r, ctx);
        redstone::bigbutton_screen::register(r, ctx);
        redstone::target::register(r, ctx);
        redstone::village_highlighter::register(r, ctx);
        redstone::village_highlighter_draw::register(r, ctx);
        simple::heal::register(r, ctx);
        simple::ladder::register(r, ctx);
        simple::path::register(r, ctx);
        simple::ropeladder::register(r, ctx);
        simple::scaffolding::register(r, ctx);
        simple::sponge::register(r, ctx);
        simple::spongeonastick::register(r, ctx);
        sleep::sleeping_bag::register(r, ctx);
        sleep::sleeping_bag_render::register(r, ctx);
        sleep::sleeping_bag_return::register(r, ctx);
        transport::elevator_rotating::register(r, ctx);
        transport::elevator_teleport::register(r, ctx);
        transport::fan::register(r, ctx);
        transport::fan_render::register(r, ctx);
        world::block_placer::register(r, ctx);
        world::block_placer_screen::register(r, ctx);
        world::blockbreaker::register(r, ctx);
        world::cannon::register(r, ctx);
        world::cannon_render::register(r, ctx);
        world::item_dropper::register(r, ctx);
        world::item_dropper_screen::register(r, ctx);
        world::projectile::register(r, ctx);
        xp::filledbucket::register(r, ctx);
        xp::tank::register(r, ctx);
        xp::tank_render::register(r, ctx);
        xp::xp_orb_no_fly::register(r, ctx);
        xp::xpdrain::register(r, ctx);
        xp::xpjuice::register(r, ctx);
        xp::xpshower::register(r, ctx);
        enchant::pranks::items::register(r, ctx);
        enchant::pranks::mobs::register(r, ctx);
        enchant::pranks::names::register(r, ctx);
        enchant::pranks::places::register(r, ctx);
        enchant::pranks::sounds::register(r, ctx);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        base::blacklist::entity_join_level(host, event)
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        base::radio_villager::entity_interact(host, event);
        None
    }

    fn register_villager_professions(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterVillagerProfessionsEvent<'_>,
    ) {
        base::radio_villager::register_villager_professions(event);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            config::MOD_ID,
            ConfigKind::Common,
            &config::default_text(),
        ));
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        take_config(event.config, config::load);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        take_config(event.config, config::reload);
    }
}

/// Every mod hears every mod's files.
fn take_config(file: &ConfigFile, take: fn(&str) -> Vec<String>) {
    if file.mod_id == config::MOD_ID {
        for problem in take(&file.text) {
            log::warn!("{}: {problem}", file.file);
        }
    }
}
