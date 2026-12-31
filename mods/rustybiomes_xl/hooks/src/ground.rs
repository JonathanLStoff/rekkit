use mod_api::*;

pub const QUICKSAND: &str = "rustybiomes_xl:quicksand";
pub const CRACKED_SAND: &str = "rustybiomes_xl:cracked_sand";
pub const RED_ROCK: &str = "rustybiomes_xl:red_rock";
const STUCK_FACTORS: [f64; 3] = [0.25, 0.05, 0.25];
const SINK: [f64; 3] = [0.0, -0.1, 0.0];

pub struct Quicksand;

#[mod_api::horizon_part]
impl BlockPart for Quicksand {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.run_before(InsideEffect::Freeze, EntityWrite::Push(SINK));
        event.run_before(InsideEffect::Freeze, EntityWrite::StuckIn(STUCK_FACTORS));
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key(QUICKSAND);
    registrar.block_part(block, Quicksand);
}
