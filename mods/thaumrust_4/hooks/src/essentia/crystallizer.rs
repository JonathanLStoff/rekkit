use super::{OFFSETS, UP, face_of, load_jar, offer, place, save_jar, take};
use crate::{device::relay, stack};
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::essentia::{CRYSTAL_PULL_MAX, CRYSTAL_TIME};

const KEY: &str = "Crystallizer";
const EARTH: &str = "terra";
const STEP: i64 = 5;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    progress: i32,
}

fn crystal(game: &Game<'_>, aspect: &str) -> Option<Stack> {
    let key = game.key("thaumrust_4:crystallized_essence")?;
    let mut item = ItemStack::new(key, 1)?;
    stack::write(&mut item, "aspects", &vec![(aspect.to_owned(), 1)]);
    Some(game.stack(&item))
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_neighbor_signal(pos) > 0 || game.game_time() % STEP != 0 {
        return;
    }
    let face = face_of(
        &game
            .native_block_property(pos, "facing")
            .unwrap_or_default(),
    );
    let [dx, dy, dz] = OFFSETS[face ^ 1];
    let out = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    let below = [pos[0], pos[1] - 1, pos[2]];
    let view = &mut *event.entity;
    let mut jar = load_jar(&view.nbt);
    let mut saved: Saved = machine::get(&view.nbt, KEY).unwrap_or_default();
    match jar.aspect.clone() {
        None => {
            saved.progress = 0;
            let source = offer(&mut *game.host, below, UP)
                .filter(|o| o.output)
                .and_then(|o| o.aspect);
            if let Some(aspect) = source.filter(|a| take(&mut *game.host, below, UP, a, 1) == 1) {
                jar.add(&aspect, 1);
            }
        }
        Some(aspect) => {
            let pull = ((CRYSTAL_TIME - saved.progress) / 2).clamp(1, CRYSTAL_PULL_MAX);
            let drawn = relay::draw(&mut *game.host, pos, EARTH, pull);
            saved.progress += 1 + 2 * drawn;
            if saved.progress >= CRYSTAL_TIME
                && let Some(item) = crystal(&game, &aspect)
            {
                if !place(&mut game, out, item.clone()) {
                    game.pop_resource(out, item);
                }
                jar.take(&aspect, 1);
                saved.progress = 0;
            }
        }
    }
    save_jar(&mut view.nbt, &jar);
    machine::put(&mut view.nbt, KEY, &saved);
}

struct CrystallizerPart;

#[mod_api::horizon_part]
impl BlockPart for CrystallizerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CrystallizerPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("essentia_crystallizer")
        .blocks(&["essentia_crystallizer"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, CrystallizerPart) {
        log::error!("{}: {error:?}", super::CRYSTALLIZER);
    }
}
