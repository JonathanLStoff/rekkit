//! The enderman throws a pearl, which takes the player to where it lands.

use mod_api::*;
use ox::decor::trophy_behaviour_enderman::pearl;
use rekkit_hooks::game::Game;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn act(game: &mut Game, pos: [i32; 3], player: PlayerRef) {
    let level = game.level;
    let sideways = level.with_random(game.host, |random| {
        [random.next_gaussian(), random.next_gaussian()]
    });
    let mut nbt = Compound::default();
    nbt.insert(
        "Motion".into(),
        super::doubles(pearl(sideways.unwrap_or_default())),
    );
    let [x, y, z] = pos.map(f64::from);
    // The original's pearl starts at half a block, where only its stand is in the way; here it would
    // hit the room the mob takes.
    let from = [x + 0.5, y + 0.9, z + 0.5];
    let dimension = level.dimension_id();
    let thrown = game
        .host
        .summon(dimension, "minecraft:ender_pearl", from, nbt)
        .and_then(|id| game.host.entity(id))
        .and_then(|pearl| game.host.projectile(pearl))
        .is_some_and(|pearl| pearl.set_owner(game.host, Some(player.entity())));
    if !thrown {
        log::error!("an enderman trophy threw no pearl of its player's");
    }
}
