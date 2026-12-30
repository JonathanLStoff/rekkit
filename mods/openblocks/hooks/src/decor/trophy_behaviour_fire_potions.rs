//! The blaze sets the player on fire, the cave spider poisons and the witch blinds them.

use mod_api::*;
use ox::decor::trophy_behaviour_fire_potions::{BURNS, potion};
use ox::decor::trophy_kinds::Trophy;
use rekkit_hooks::game::Game;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn act(game: &mut Game, kind: Trophy, player: PlayerRef) {
    let entity = player.entity();
    let Some(potion) = potion(kind) else {
        if entity
            .fire_ticks(&*game.host)
            .is_some_and(|ticks| ticks < BURNS)
        {
            let _ = entity.set_remaining_fire_ticks(game.host, BURNS);
        }
        return;
    };
    let key = game.host.effect_key(potion.effect);
    if let (Some(key), Some(living)) = (key, game.host.living(entity)) {
        let effect = ActiveEffect::new(key, potion.ticks, potion.amplifier, false, true, true);
        living.add_effect(game.host, &effect);
    }
    if let Some(line) = potion.says {
        let _ = player.tell(game.host, Text::translate(line, vec![]));
    }
}
