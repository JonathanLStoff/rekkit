fn bonemeal_target(
    level: &GameLevel<'_>,
    pos: BlockPos,
    state: BlockStateId,
    valid: &mut Option<bool>,
) {
    let own = level.registry.state(state).map(|s| &*s.name);
    if valid.is_some() || !own.is_some_and(|name| name.starts_with("redpower_2:")) {
        return;
    }
    let plant = rekkit_redpower_2::flora::plant_state(level, state);
    let (below, above) = (
        rekkit_redpower_2::flora::plant_at(level, pos, -1),
        rekkit_redpower_2::flora::plant_at(level, pos, 1),
    );
    let takes = rekkit_redpower_2::rp2::flora::takes_bonemeal(&plant, &below, &above);
    if takes.is_some() {
        *valid = takes;
    }
}
