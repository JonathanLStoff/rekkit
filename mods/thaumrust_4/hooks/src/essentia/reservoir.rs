use super::{OFFSETS, face_of, to_list, to_pairs, tube};
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::AspectList;
use tc::essentia::Offer;

pub const CAP: i32 = 256;
const SUCTION: i32 = 24;
const STEP: i64 = 5;
const KEY: &str = "Reservoir";
const DOWN: &str = "down";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    aspects: Vec<(String, i32)>,
}

pub struct Store {
    aspects: AspectList,
}

impl Store {
    pub fn total(&self) -> i32 {
        self.aspects.visible_size()
    }

    pub fn offer(&self) -> Offer {
        let top = self.aspects.highest();
        Offer {
            suction_aspect: None,
            suction: SUCTION,
            minimum: 0,
            aspect: top.map(|(tag, _)| tag.to_owned()),
            amount: top.map_or(0, |(_, n)| n),
            output: true,
        }
    }

    pub fn take(&mut self, aspect: &str, n: i32) -> i32 {
        let taken = self.aspects.amount(aspect).min(n.max(0));
        if taken > 0 {
            self.aspects.remove(aspect, taken);
        }
        taken
    }

    pub fn add(&mut self, aspect: &str, n: i32) -> i32 {
        let room = (CAP - self.total()).max(0);
        let moved = n.max(0).min(room);
        if moved > 0 {
            self.aspects.add(aspect, moved);
        }
        n.max(0) - moved
    }
}

pub fn load(nbt: &Compound) -> Store {
    let saved: Saved = machine::get(nbt, KEY).unwrap_or_default();
    Store {
        aspects: to_list(&saved.aspects),
    }
}

pub fn save(nbt: &mut Compound, store: &Store) {
    let saved = Saved {
        aspects: to_pairs(&store.aspects),
    };
    machine::put(nbt, KEY, &saved);
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(game) = Game::new(host) else {
        return;
    };
    if game.game_time() % STEP != 0 || game.native_neighbor_signal(pos) > 0 {
        return;
    }
    let face = face_of(
        &game
            .native_block_property(pos, "facing")
            .unwrap_or_else(|| DOWN.to_owned()),
    );
    let [dx, dy, dz] = OFFSETS[face];
    let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    let view = &mut *event.entity;
    let mut store = load(&view.nbt);
    if store.total() < CAP
        && let Some(aspect) = tube::pull(&mut *game.host, at, SUCTION)
    {
        store.add(&aspect, 1);
    }
    if let Some(aspect) = store.aspects.highest().map(|(tag, _)| tag.to_owned())
        && tube::push(&mut *game.host, at, SUCTION, &aspect)
    {
        store.take(&aspect, 1);
    }
    save(&mut view.nbt, &store);
}

struct ReservoirPart;

#[mod_api::horizon_part]
impl BlockPart for ReservoirPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ReservoirPart {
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
        .block_entity_type("essentia_reservoir")
        .blocks(&["essentia_reservoir"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ReservoirPart) {
        log::error!("{}: {error:?}", super::RESERVOIR);
    }
}
