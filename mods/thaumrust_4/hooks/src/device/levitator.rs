use mod_api::*;
use rekkit_hooks::game::Game;

pub const BLOCK: &str = "thaumrust_4:arcane_levitator";
const RANGE: i32 = 8;
const RISE: f64 = 0.25;
const SINK: f64 = -0.1;

pub struct LevitatorPart;

#[mod_api::horizon_part]
impl BlockPart for LevitatorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for LevitatorPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_neighbor_signal(pos) > 0 {
            return;
        }
        lift(&mut game, pos);
    }
}

fn lift(game: &mut Game<'_>, pos: [i32; 3]) {
    let x = f64::from(pos[0]);
    let z = f64::from(pos[2]);
    let top = f64::from(pos[1] + RANGE);
    let lo = [x, f64::from(pos[1] + 1), z];
    let hi = [x + 1.0, top, z + 1.0];
    let found = game
        .level
        .entities_in(&*game.host, lo, hi)
        .unwrap_or_default();
    for entity in found {
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        let Some(at) = entity.position(&*game.host) else {
            continue;
        };
        let sneak = living
            .player(&*game.host)
            .and_then(|p| p.is_secondary_use_active(&*game.host))
            == Some(true);
        let vy = if sneak {
            SINK
        } else if at[1] < top {
            RISE
        } else {
            continue;
        };
        entity.set_velocity(&mut *game.host, [0.0, vy, 0.0]);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("arcane_levitator")
        .blocks(&["arcane_levitator"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, LevitatorPart) {
        log::error!("{BLOCK}: {error:?}");
    }
}
