use mod_api::*;

pub fn spawn(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], block: &str) {
    let Some(state) = host.block_state_id(block) else {
        return;
    };
    let _ = host.spawn_falling_block(
        level.dimension_id(),
        state,
        at,
        [0.0; 3],
        Falling::default(),
    );
}
