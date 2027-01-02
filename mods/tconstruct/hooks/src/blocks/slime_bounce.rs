use mod_api::*;

const BOUNCE: f64 = 1.2;

pub struct CongealedSlime;

#[mod_api::horizon_part]
impl BlockPart for CongealedSlime {
    fn fall_on(&self, _level: &mut dyn LevelRandomHost, event: &mut FallOnEvent<'_>) {
        event.damage = 0.0;
    }

    fn bounce_on(&self, _level: &mut dyn LevelRandomHost, event: &mut BounceOnEvent<'_>) {
        if event.movement[1] > 0.0 {
            event.movement[1] *= BOUNCE;
        }
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key("tconstruct:congealed_slime");
    registrar.block_part(block, CongealedSlime);
}
