fn block_signal(
    level: &GameLevel<'_>,
    state: BlockStateId,
    face: Direction,
    direct: bool,
    signal: &mut i32,
) {
    let Some(block) = level.registry.state(state) else {
        return;
    };
    if !block.name.starts_with("redpower_2:") {
        return;
    }
    // Wires only power what is beside them: strong power would come back to them through a block.
    if direct && rekkit_redpower_2::rp2::logic::is_wire(&block.name) {
        return;
    }
    let prop = |key: &str| block.properties.get(key).cloned();
    if rekkit_redpower_2::world::signal(&block.name, prop, face) {
        *signal = 15;
    }
}
