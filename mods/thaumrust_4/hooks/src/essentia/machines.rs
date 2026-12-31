use super::{UP, add, offer, seed, take};
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::{find, is_primal};
use tc::trees::Dice;

pub const CENTRIFUGE: &str = "thaumrust_4:alchemical_centrifuge";
const KEY: &str = "Centrifuge";
const TIMER: i32 = 39;
const DOWN: usize = 0;

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    input: Option<String>,
    output: Option<String>,
    timer: i32,
}

struct CentrifugePart;

#[mod_api::horizon_part]
impl BlockPart for CentrifugePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CentrifugePart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(game) = Game::new(host) else {
            return;
        };
        if game.native_neighbor_signal(pos) > 0 {
            return;
        }
        let time = game.game_time();
        let below = [pos[0], pos[1] - 1, pos[2]];
        let above = [pos[0], pos[1] + 1, pos[2]];
        let mut saved: Saved = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        if let Some(out) = saved.output.clone() {
            if add(&mut *game.host, above, DOWN, &out, 1) == 0 {
                saved.output = None;
            }
        } else if let Some(aspect) = saved.input.clone() {
            if saved.timer > 0 {
                saved.timer -= 1;
            } else if let Some((a, b)) = find(&aspect).and_then(|x| x.parts) {
                saved.output = Some(if seed(pos, time).below(2) == 0 { a } else { b }.to_owned());
                saved.input = None;
            }
        } else if time % 5 == 0
            && let Some(offer) = offer(&mut *game.host, below, UP)
            && let Some(aspect) = offer.aspect.clone()
            && offer.output
            && !is_primal(&aspect)
            && take(&mut *game.host, below, UP, &aspect, 1) == 1
        {
            saved.input = Some(aspect);
            saved.timer = TIMER;
        }
        machine::put(&mut event.entity.nbt, KEY, &saved);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("alchemical_centrifuge")
        .blocks(&["alchemical_centrifuge"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, CentrifugePart) {
        log::error!("{CENTRIFUGE}: {error:?}");
    }
}
