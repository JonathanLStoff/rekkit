use crate::essentia;
use crate::flux::GOO;
use crate::node::seed;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::trees::Dice;

const BLOCK: &str = "thaumrust_4:flux_scrubber";
const KEY: &str = "scrubber";
const AIR: &str = "minecraft:air";
const AER: &str = "aer";
const VACUOS: &str = "vacuos";
const DRAIN: i32 = 10;
const CAP: i32 = 5;
const RANGE: i32 = 16;
const CHECKS: usize = 16;
const COST: i32 = 5;
const CHARGES: i32 = 4;
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Scrubber {
    charges: i32,
    power: i32,
    essentia: i32,
}

fn outward(facing: &str) -> ([i32; 3], usize) {
    let face = essentia::face_of(facing);
    let step = match face {
        0 => [0, -1, 0],
        1 => [0, 1, 0],
        2 => [0, 0, -1],
        3 => [0, 0, 1],
        4 => [-1, 0, 0],
        _ => [1, 0, 0],
    };
    (step, face)
}

fn scan(host: &mut dyn ServerHost, pos: [i32; 3], s: &mut Scrubber) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut dice = seed(pos, game.game_time());
    for _ in 0..CHECKS {
        let d = [0; 3].map(|_| dice.below((2 * RANGE + 1) as u32) as i32 - RANGE);
        if d.iter().map(|v| v * v).sum::<i32>() > RANGE * RANGE {
            continue;
        }
        let at = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
        if game.native_block(at) != GOO {
            continue;
        }
        let level: i32 = game
            .native_block_property(at, "level")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if level <= 0 {
            game.set_block(at, AIR);
        } else {
            let next = (level - 1).to_string();
            game.set_block_with(at, GOO, &[("level", next.as_str())]);
        }
        s.power -= COST;
        s.charges += 1;
        if let Some(ty) = rekkit_hooks::game::DUST.get() {
            let mut dust = ParticleOptions::simple(*ty);
            dust.color = WHITE;
            let centre = at.map(|v| f64::from(v) + 0.5);
            game.level
                .send_particles(game.host, &dust, None, centre, [0.2; 3], 0.0, 4);
        }
        if s.charges >= CHARGES {
            s.charges -= CHARGES;
            if dice.below(4) == 0 && s.essentia < CHARGES {
                s.essentia += 1;
            }
        }
        return;
    }
}

fn spill(host: &mut dyn ServerHost, pos: [i32; 3], s: &mut Scrubber) {
    if s.essentia <= 0 {
        return;
    }
    let facing = Game::new(host)
        .and_then(|game| game.native_block_property(pos, "facing"))
        .unwrap_or_default();
    let (step, face) = outward(&facing);
    let at = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
    if essentia::add(host, at, face ^ 1, VACUOS, 1) == 0 {
        s.essentia -= 1;
    }
}

pub struct ScrubberPart;

#[mod_api::horizon_part]
impl BlockPart for ScrubberPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ScrubberPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut s: Scrubber = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        if s.power < CAP {
            s.power += crate::device::relay::draw(host, pos, AER, DRAIN);
        }
        if s.power >= CAP {
            scan(host, pos, &mut s);
        }
        spill(host, pos, &mut s);
        machine::put(&mut event.entity.nbt, KEY, &s);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("flux_scrubber")
        .blocks(&["flux_scrubber"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ScrubberPart) {
        log::error!("{BLOCK}: {error:?}");
    }
}
