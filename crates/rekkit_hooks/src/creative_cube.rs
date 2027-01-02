use crate::energies::{BLUTRICITY, EMC, LIFE_ESSENCE};
use crate::eu::{EU, EuTile};
use crate::rf::{RfReceiver, RfStore};
use crate::{Game, eu, game, rf};
use mod_api::*;
use rekkit_core::side::Direction as Side;

const NAME: &str = "creative_energy_cube";
const EU_PACKET: i32 = 32;
const EU_PACKETS: usize = 64;
const EMC_STEPS: [i32; 7] = [1_000_000, 100_000, 10_000, 1_000, 100, 10, 1];
const LP_PER_TICK: i32 = 10_000;
const FULL: u64 = 1_000_000_000;

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, Cube) {
        log::error!("{NAME}: {error:?}");
    }
    crate::rf::offer(r, &entity, |_, _| Some(Box::new(Source)));
    r.block_entity_capability(&EU, &entity, |_, _| Some(Box::new(Source)));
}

struct Source;

impl RfReceiver for Source {
    fn store(&self, _: &mut dyn ServerHost) -> RfStore {
        RfStore {
            stored: FULL,
            capacity: FULL,
            max_receive: 0,
            max_extract: FULL,
        }
    }

    fn receive_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, rf: u64, _: bool) -> u64 {
        rf.min(FULL)
    }
}

impl EuTile for Source {
    fn takes(&self, _: &mut dyn ServerHost) -> bool {
        false
    }

    fn demand(&self, _: &mut dyn ServerHost) -> i32 {
        0
    }

    fn inject(&self, _: &mut dyn ServerHost, packet: i32) -> i32 {
        packet
    }
}

struct Cube;

#[mod_api::horizon_part]
impl BlockPart for Cube {}

#[mod_api::horizon_part]
impl BlockEntityPart for Cube {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        for side in Side::ALL {
            feed(&mut game, event.pos, side);
        }
    }
}

fn feed(game: &mut Game, pos: [i32; 3], side: Side) {
    let step = side.offset();
    let there = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
    let face = Some(game::face(side.opposite()));

    if let Some(sink) = eu::tile(game, there, side.opposite()) {
        for _ in 0..EU_PACKETS {
            let packet = sink.demand(game.host).min(EU_PACKET);
            if packet <= 0 || !sink.takes(game.host) || sink.inject(game.host, packet) > 0 {
                break;
            }
        }
    }
    if let Some(sink) = rf::receiver(game, pos, side) {
        let most = sink.store(game.host).max_receive;
        sink.receive_rf(game.host, most, false);
    }
    if let Some(node) = game.level.capability(game.host, &EMC, there, face) {
        let from = side.opposite() as u8;
        let most = EMC_STEPS
            .into_iter()
            .find(|&emc| node.receive(game.host, emc, from, true));
        if let Some(emc) = most {
            node.receive(game.host, emc, from, false);
        }
    }
    if let Some(node) = game.level.capability(game.host, &BLUTRICITY, there, face) {
        node.fill(game.host);
    }
    if let Some(altar) = game.level.capability(game.host, &LIFE_ESSENCE, there, face) {
        altar.fill(game.host, LP_PER_TICK);
    }
}
