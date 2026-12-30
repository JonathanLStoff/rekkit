//! The squid pours water over the player; the mooshroom and the snow golem cover the ground.

use mod_api::*;
use ox::decor::trophy_behaviour_world_placement::{
    LAYERS, MUSHROOM, MUSHROOMS_LIKE, SNOW, WATER, around, head, mushroom_bears,
};
use ox::decor::trophy_kinds::Trophy;
use rekkit_hooks::game::Game;

const EVAPORATES: &str = "minecraft:gameplay/water_evaporates";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn act(game: &mut Game, kind: Trophy, pos: [i32; 3], player: PlayerRef) {
    match kind {
        Trophy::Squid => pour(game, player),
        Trophy::MushroomCow => {
            for cell in around(pos) {
                if bears_a_mushroom(game, cell) {
                    put(game, cell, MUSHROOM, None);
                }
            }
        }
        Trophy::SnowMan => {
            let level = game.level;
            for cell in around(pos) {
                let more = level.with_random(game.host, |random| random.next_int_bound(LAYERS));
                let layers = more.and_then(Result::ok).unwrap_or(0) + 1;
                put(game, cell, SNOW, Some(layers));
            }
        }
        _ => {}
    }
}

fn pour(game: &mut Game, player: PlayerRef) {
    let Some(feet) = player.entity().position(&*game.host) else {
        return;
    };
    let cell = head(feet);
    let at = cell.map(f64::from);
    let hot = game.level.environment_value(&*game.host, EVAPORATES, at);
    if hot == Some(EnvironmentValue::Bool(true)) {
        game.play_sound("minecraft:block.fire.extinguish", at, 0.5, 2.6);
    } else {
        put(game, cell, WATER, None);
    }
}

fn bears_a_mushroom(game: &Game, [x, y, z]: [i32; 3]) -> bool {
    let level = game.level;
    let light = [LightLayer::Sky, LightLayer::Block]
        .map(|layer| level.brightness(&*game.host, layer, [x, y, z]));
    let light = light.into_iter().flatten().max().unwrap_or(0);
    let ground = level.block(&*game.host, [x, y - 1, z]);
    let liked = ground.and_then(|block| game.host.block_in_tag(block, MUSHROOMS_LIKE));
    mushroom_bears(light, liked == Some(true))
}

/// Where there is air and the block can stay.
fn put(game: &mut Game, cell: [i32; 3], block: &str, layers: Option<i32>) -> Option<()> {
    let level = game.level;
    let states = game.host.block_states();
    if !states.is_air(level.block_state(&*game.host, cell)?)? {
        return None;
    }
    let mut state = BlockState::of(&states, game.host.block_key(block)?, &[]).ok()?;
    if let Some(layers) = layers {
        state = state.with(&states, "layers", &layers.to_string()).ok()?;
    }
    if level.can_survive(&*game.host, cell, state) == Ok(true) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(game.host, cell, state, flags);
    }
    None
}
