use mod_api::*;

const LAUNCH: f64 = 0.25;
const LIFT: f64 = 0.5;

pub struct SlimePad;

#[mod_api::horizon_part]
impl BlockPart for SlimePad {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if level.try_has_neighbor_signal([event.pos.x, event.pos.y, event.pos.z]) == Some(true) {
            return;
        }
        let states = level.block_states();
        let facing = event
            .state
            .property(&states, "facing")
            .ok()
            .flatten()
            .unwrap_or("north");
        let (dx, dz) = match facing {
            "south" => (0.0, LAUNCH),
            "west" => (-LAUNCH, 0.0),
            "east" => (LAUNCH, 0.0),
            _ => (0.0, -LAUNCH),
        };
        let anchor = InsideEffect::ClearFreeze;
        event.run_before(anchor, EntityWrite::SetMovement([dx, LIFT, dz]));
        event.run_before(anchor, EntityWrite::ResetFallDistance);
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key("tconstruct:slime_pad");
    registrar.block_part(block, SlimePad);
}
