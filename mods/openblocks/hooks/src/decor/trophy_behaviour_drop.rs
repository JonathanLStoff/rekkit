//! The chicken, the cow, the zombie pigman and the pig give the player something.

use mod_api::*;
use ox::decor::trophy_behaviour_drop::{DELAY, gift};
use ox::decor::trophy_kinds::Trophy;
use rekkit_hooks::game::Game;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn act(game: &mut Game, kind: Trophy, player: PlayerRef) {
    let feet = player.entity().position(&*game.host);
    let (Some(gift), Some([x, y, z])) = (gift(kind), feet) else {
        return;
    };
    let level = game.level;
    if let Some(sound) = gift.sound {
        let rolls = level.with_random(game.host, |random| {
            [random.next_float(), random.next_float()]
        });
        let pitch = kind.pitch(rolls.unwrap_or_default());
        super::play_to_others(game, player, sound, [x, y, z], pitch);
    }
    let Some(item) = game.key(gift.item) else {
        return;
    };
    let dropped = level.spawn_item(game.host, x, y, z, ItemStack::of(item), DELAY);
    if let Err(error) = dropped {
        log::error!("a {} trophy gave nothing: {error:?}", kind.name());
    }
}
