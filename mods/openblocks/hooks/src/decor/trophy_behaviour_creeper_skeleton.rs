//! The creeper explodes and the skeleton shoots.

use mod_api::*;
use ox::decor::trophy_behaviour_creeper_skeleton::{DAMAGE, LEANS, POWER, arrow, pitch};
use ox::decor::trophy_kinds::Trophy;
use rekkit_hooks::game::Game;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn act(game: &mut Game, kind: Trophy, pos: [i32; 3], player: PlayerRef) {
    match kind {
        Trophy::Creeper => explode(game, pos, player),
        Trophy::Skeleton => shoot(game, pos, player),
        _ => {}
    }
}

/// From the block's corner, as in the original. The player is its source, whom it spares.
fn explode(game: &mut Game, pos: [i32; 3], player: PlayerRef) {
    let level = game.level;
    let blast = level.explode(
        game.host,
        Some(player.entity()),
        pos.map(f64::from),
        POWER,
        false,
        ExplosionInteraction::None,
        ExplosionSettings::default(),
    );
    if let Err(error) = blast {
        log::error!("a creeper trophy did not explode: {error:?}");
    }
}

fn shoot(game: &mut Game, [x, y, z]: [i32; 3], player: PlayerRef) {
    let level = game.level;
    let drawn = level.with_random(game.host, |random| {
        let leans = [(); 2].map(|()| random.next_int_bound(LEANS).unwrap_or(LEANS / 2));
        let wobble = [(); 3].map(|()| random.next_gaussian());
        (arrow(leans, wobble), pitch(random.next_float()))
    });
    let Some((motion, pitch)) = drawn else {
        return;
    };
    let mut nbt = Compound::default();
    nbt.insert("Motion".into(), super::doubles(motion));
    nbt.insert("damage".into(), Tag::Double(DAMAGE.to_bits()));
    let from = [f64::from(x) + 0.5, f64::from(y) + 1.0, f64::from(z) + 0.5];
    let dimension = level.dimension_id();
    let arrow = game.host.summon(dimension, "minecraft:arrow", from, nbt);
    if arrow.is_none() {
        log::error!("a skeleton trophy shot no arrow");
    }
    if let Some(at) = player.entity().position(&*game.host) {
        super::play_to_others(game, player, "minecraft:entity.arrow.shoot", at, pitch);
    }
}
