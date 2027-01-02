use mod_api::*;

const PUSH: f64 = 0.01;

pub struct SlimeChannel;

#[mod_api::horizon_part]
impl BlockPart for SlimeChannel {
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
            "south" => (0.0, PUSH),
            "west" => (-PUSH, 0.0),
            "east" => (PUSH, 0.0),
            _ => (0.0, -PUSH),
        };
        event.run_before(InsideEffect::ClearFreeze, EntityWrite::Push([dx, 0.0, dz]));
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key("tconstruct:slime_channel");
    registrar.block_part(block, SlimeChannel);
}
