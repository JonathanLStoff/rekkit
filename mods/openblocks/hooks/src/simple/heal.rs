//! The healer in the world: its block entity finds the players over it and gives them the effects.

use mod_api::*;
use ox::simple::heal::{DOSES, heals, reach, works_at};
use rekkit_hooks::game::Game;

const HEAL: &str = "openblocks:heal";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r.block_entity_type("heal").blocks(&["heal"]).build();
    if let Err(error) = r.block_entity_part(&entity, Healer) {
        log::error!("{HEAL}: {error:?}");
    }
}

struct Healer;

#[mod_api::horizon_part]
impl BlockPart for Healer {}

#[mod_api::horizon_part]
impl BlockEntityPart for Healer {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // It saves nothing, so no tick may mark its chunk as changed.
        *event.reply = BlockEntityTickReply::Unchanged;
        if let Some(mut game) = Game::new(host)
            && works_at(game.game_time())
        {
            heal(&mut game, event.pos);
        }
    }
}

fn heal(game: &mut Game, pos: [i32; 3]) {
    let (low, high) = reach(pos);
    let level = game.level;
    let inside = level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default();
    if inside.is_empty() {
        return;
    }
    let players = level.online_players(&*game.host).unwrap_or_default();
    for player in players {
        if !inside.contains(&player.entity())
            || !heals(player.is_creative(&*game.host) == Some(true))
        {
            continue;
        }
        let Some(living) = game.host.living(player.entity()) else {
            continue;
        };
        for dose in DOSES {
            if let Some(key) = game.host.effect_key(dose.effect) {
                let effect = ActiveEffect::new(key, dose.ticks, dose.amplifier, false, true, true);
                living.add_effect(game.host, &effect);
            }
        }
    }
}
