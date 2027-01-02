use mod_api::*;

const PUNJI: &str = "tconstruct:punji";
const STAKE_FACTORS: [f64; 3] = [0.5, 0.5, 0.5];
const STAKE_DAMAGE: f32 = 1.0;

pub struct Punji;

#[mod_api::horizon_part]
impl BlockPart for Punji {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.run_before(InsideEffect::Freeze, EntityWrite::StuckIn(STAKE_FACTORS));
        event.run_before(
            InsideEffect::Freeze,
            EntityWrite::Hurt {
                source: None,
                amount: STAKE_DAMAGE,
            },
        );
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key(PUNJI);
    registrar.block_part(block, Punji);
}
