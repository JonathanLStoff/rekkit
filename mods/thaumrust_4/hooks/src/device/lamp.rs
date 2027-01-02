use crate::essentia;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::trees::Dice;

const ARCANE: &str = "thaumrust_4:arcane_lamp";
const GROWTH: &str = "thaumrust_4:lamp_of_growth";
const FERTILITY: &str = "thaumrust_4:lamp_of_fertility";
const GLIMMER: &str = "thaumrust_4:glimmer_of_light";
const AIR: &str = "minecraft:air";
const KEY: &str = "lamp";
const SIDES: [(&str, [i32; 3]); 6] = [
    ("down", [0, -1, 0]),
    ("up", [0, 1, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("west", [-1, 0, 0]),
    ("east", [1, 0, 0]),
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Lamp {
    charge: i32,
    glimmers: Vec<[i32; 3]>,
}

pub struct LampPart;

#[mod_api::horizon_part]
impl BlockPart for LampPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for LampPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == ARCANE || event.block == GROWTH || event.block == FERTILITY {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let block = game.native_block(pos);
        if block == ARCANE {
            arcane(&mut game, pos);
        } else if block == GROWTH {
            growth(&mut game, pos);
        } else if block == FERTILITY {
            fertility(&mut game, pos);
        }
    }
}

fn edit<R>(game: &mut Game<'_>, pos: [i32; 3], f: impl FnOnce(&mut Lamp) -> R) -> Option<R> {
    game.native_with_mod_block_entity(pos, |other| {
        let mut lamp: Lamp = machine::get(&other.nbt, KEY).unwrap_or_default();
        let out = f(&mut lamp);
        machine::put(&mut other.nbt, KEY, &lamp);
        out
    })
}

fn facing(game: &Game<'_>, pos: [i32; 3]) -> Option<usize> {
    let name = game.native_block_property(pos, "facing")?;
    SIDES.iter().position(|(side, _)| *side == name)
}

fn draw(game: &mut Game<'_>, pos: [i32; 3], side: usize, aspect: &str) -> bool {
    let [dx, dy, dz] = SIDES[side].1;
    let src = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    essentia::take(&mut *game.host, src, side ^ 1, aspect, 1) > 0
}

fn arcane(game: &mut Game<'_>, pos: [i32; 3]) {
    let t = game.game_time();
    if t % 4 != 0 {
        return;
    }
    let mut mix = essentia::seed(pos, t);
    let mut p = pos;
    for axis in &mut p {
        *axis += mix.below(33) as i32 - 16;
    }
    if game.native_block(p) != AIR || game.native_light(p).1 >= 9 {
        return;
    }
    if game.set_block(p, GLIMMER) {
        edit(game, pos, |l| l.glimmers.push(p));
    }
}

fn growth(game: &mut Game<'_>, pos: [i32; 3]) {
    let Some(side) = facing(game, pos) else {
        return;
    };
    let t = game.game_time();
    let mut charge = edit(game, pos, |l| l.charge).unwrap_or(0);
    if charge <= 0 && t % 5 == 0 && draw(game, pos, side, "herba") {
        charge = 100;
    }
    if charge > 0 {
        let mut mix = essentia::seed(pos, t);
        let d = [0; 3].map(|_| mix.below(13) as i32 - 6);
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= 36 {
            let q = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
            let age = game
                .native_block_property(q, "age")
                .and_then(|a| a.parse::<i32>().ok());
            if let Some(age) = age.filter(|age| *age < 7) {
                game.native_set_block_property(q, "age", &(age + 1).to_string());
                charge -= 1;
            }
        }
    }
    edit(game, pos, |l| l.charge = charge);
    game.native_set_block_property(pos, "charged", if charge > 0 { "true" } else { "false" });
}

fn fertility(game: &mut Game<'_>, pos: [i32; 3]) {
    let Some(side) = facing(game, pos) else {
        return;
    };
    let t = game.game_time();
    let mut charge = edit(game, pos, |l| l.charge).unwrap_or(0);
    if charge < 4 && t % 5 == 0 && draw(game, pos, side, "victus") {
        charge += 1;
    }
    edit(game, pos, |l| l.charge = charge);
    game.native_set_block_property(pos, "charged", if charge > 0 { "true" } else { "false" });
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let glimmers = edit(&mut game, pos, |l| std::mem::take(&mut l.glimmers)).unwrap_or_default();
    for g in glimmers {
        if game.native_block(g) == GLIMMER {
            game.set_block(g, AIR);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("lamp")
        .blocks(&["arcane_lamp", "lamp_of_growth", "lamp_of_fertility"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, LampPart) {
        log::error!("thaumrust_4 lamps: {error:?}");
    }
}
