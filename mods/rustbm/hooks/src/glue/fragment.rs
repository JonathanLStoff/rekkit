<<<<<<< HEAD
=======
use rustbm::blasts::{Act, Body, Class, Pos};
use rustbm::fragment::{Block, Fate, Fragment, Hit, Scene};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::blasts::{Act, Body, Class, Pos};
use rustbm::fragment::{Block, Fate, Fragment, Hit, Scene};

use super::blast;
use super::movers::{self, Look, Mover, MoverData};

const ARROW: &str = "minecraft:arrow";

const ANVIL: &str = "minecraft:anvil";

const BEAM_BLOCK: &str = "minecraft:tinted_glass";

const HALF: f64 = 0.25;

const STEPS: u32 = 1 << 24;

pub fn register(_r: &mut dyn Registrar) {}

pub(super) struct Engine<'a, 'b, 'c> {
    game: &'a mut Game<'b>,
    bodies: &'c [Body],
}

impl<'a, 'b, 'c> Engine<'a, 'b, 'c> {
    pub(super) fn new(game: &'a mut Game<'b>, bodies: &'c [Body]) -> Self {
        Self { game, bodies }
    }

    pub(super) fn host(&self) -> &dyn ServerHost {
        &*self.game.host
    }

    pub(super) fn loaded(&self, pos: [f64; 3]) -> bool {
        let (low, _) = self.game.native_world_height();
        let host: &dyn ServerHost = &*self.game.host;
        pos[1] >= f64::from(low)
            && self
                .game
                .level
                .block_state(host, blast::cell_of(pos))
                .is_some()
    }

    fn touching(&self, pos: [f64; 3]) -> bool {
        let (min, max) = (pos.map(|c| c - HALF), pos.map(|c| c + HALF));
        self.bodies
            .iter()
            .any(|body| body.class != Class::Item && overlaps(body, min, max))
    }
}

impl Scene for Engine<'_, '_, '_> {
    fn block(&self, pos: Pos) -> Option<Block> {
        let host: &dyn ServerHost = &*self.game.host;
        let state = self.game.level.block_state(host, pos)?;
        if host.block_states().is_air(state).unwrap_or(true) {
            return None;
        }
        Some(Block {
            id: state.block().id(host).to_string(),
            meta: u32::from(state.ordinal()),
        })
    }

    fn inside(&self, pos: Pos, point: [f64; 3]) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        let Some(state) = self.game.level.block_state(host, pos) else {
            return false;
        };

        let inside_box = |b: &[f64; 6]| {
            (0..3).all(|i| {
                let low = f64::from(pos[i]) + b[i];
                let high = f64::from(pos[i]) + b[i + 3];
                point[i] >= low && point[i] <= high
            })
        };
        match host.block_states().collision(state) {
            Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes)) => {
                boxes.iter().any(&inside_box)
            }

            Some(StateCollision::Positional) => inside_box(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),

            _ => false,
        }
    }

    fn ray(&self, from: [f64; 3], to: [f64; 3]) -> Option<Hit> {
        let host: &dyn ServerHost = &*self.game.host;
        let hit = self
            .game
            .level
            .clip(host, from, to, ClipBlock::Collider, ClipFluid::None)?;
        if hit.miss {
            return None;
        }
        let block = self.block(hit.block)?;
        Some(Hit {
            pos: hit.block,
            point: hit.location,
            block,
        })
    }

    fn in_water(&self, at: [f64; 3]) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        self.game
            .level
            .fluid_state(host, blast::cell_of(at))
            .is_some_and(|fluid| !fluid.is_empty() && fluid.fluid.id(host).ends_with("water"))
    }

    fn bodies(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body> {
        self.bodies
            .iter()
            .filter(|body| overlaps(body, min, max))
            .cloned()
            .collect()
    }

    fn random(&mut self) -> f64 {
        f64::from(blast::roll(self.game, STEPS)) / f64::from(STEPS)
    }
}

pub(super) fn step(fragment: &mut Fragment, scene: &mut Engine, acts: &mut Vec<Act>) -> Fate {
    if scene.touching(fragment.pos) && fragment.touch(acts) == Fate::Gone {
        return Fate::Gone;
    }
    fragment.tick(scene, acts)
}

pub(super) fn throw(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    motion: [f64; 3],
    anvil: bool,
    burning: bool,
    explosive: bool,
) {
    let fragment = Fragment::new(at, motion, anvil, burning, explosive);
    let look = Look::Item(if anvil { ANVIL } else { ARROW }.into());
    let rot = [fragment.yaw as f32, fragment.pitch as f32];
    let mover = Mover::new(look, at, motion, rot, MoverData::Fragment(fragment));
    movers::spawn(host, level, mover);
}

pub(super) fn beam(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    color: Option<[f32; 3]>,
) {
    match color {
        Some(_) => {
            let look = Look::Block(BEAM_BLOCK.into());
            let mover = Mover::new(look, at, [0.0; 3], [0.0; 2], MoverData::Beam(0));
            movers::spawn(host, level, mover);
        }
        None => movers::remove_beams(host, level, at),
    }
}

fn overlaps(body: &Body, min: [f64; 3], max: [f64; 3]) -> bool {
    (0..3).all(|i| {
        let low = if i == 1 {
            body.pos[i]
        } else {
            body.pos[i] - body.size[i] / 2.0
        };
        low <= max[i] && low + body.size[i] >= min[i]
    })
}
