use super::pipes::{At, next};
use ap::Direction;
use mod_api::Compound;
use rekkit_core::fluid::FluidStack;
use rekkit_core::pipe::liquid::{Action, Around, CAPACITY_MB, LiquidPipe, Setup};
use rekkit_hooks::{Entity, Game, game, machine};
use std::cell::RefCell;

pub const LIQUID: &str = "liquid";

struct Beside<'a, 'g> {
    game: RefCell<&'a mut Game<'g>>,
    at: &'a At,
}

impl Around for Beside<'_, '_> {
    fn joined(&self, side: Direction) -> bool {
        self.at.joins(side)
    }

    fn open(&self, side: Direction) -> bool {
        self.at.joins(side)
    }

    fn room(&self, side: Direction, fluid: &str, mb: u32) -> u32 {
        let (to, face) = (next(self.at.pos, side), game::face(side.opposite()));
        self.game
            .borrow_mut()
            .fill_fluid(to, face, fluid, mb, false)
    }

    fn stock(&self, _: Direction, _: u32) -> Option<FluidStack> {
        None
    }
}

fn setup(at: &At) -> Setup {
    Setup {
        material: at.kind.acts_as().material,
        facing: None,
    }
}

pub fn pour(game: &mut Game, at: &At, from: Direction, fluid: &str, mb: u32) -> u32 {
    let setup = setup(at);
    let taken = game.native_with_mod_block_entity(at.pos, |entity| {
        let state = machine::get(&entity.nbt, LIQUID);
        let mut state = state.unwrap_or_else(|| LiquidPipe::new(setup.material));
        let taken = state.fill(setup, from, fluid, mb);
        machine::put(&mut entity.nbt, LIQUID, &state);
        taken
    });
    taken.unwrap_or(0)
}

pub fn tick(game: &mut Game, at: &At, entity: &mut Entity) {
    let setup = setup(at);
    let state = machine::get(&entity.nbt, LIQUID);
    let mut state = state.unwrap_or_else(|| LiquidPipe::new(setup.material));
    let now = game.game_time();
    let around = Beside {
        game: RefCell::new(&mut *game),
        at,
    };
    for action in state.tick(now, setup, &around) {
        if let Action::Push { side, fluid, mb } = action {
            let (to, face) = (next(at.pos, side), game::face(side.opposite()));
            game.fill_fluid(to, face, &fluid, mb, true);
        }
    }
    if state.is_idle() {
        entity.nbt.remove(&LIQUID.into());
    } else {
        machine::put(&mut entity.nbt, LIQUID, &state);
    }
}

pub fn full(nbt: &Compound) -> bool {
    let state = machine::get::<LiquidPipe>(nbt, LIQUID);
    state.is_some_and(|state| state.centre.tank.amount_mb() >= CAPACITY_MB)
}
