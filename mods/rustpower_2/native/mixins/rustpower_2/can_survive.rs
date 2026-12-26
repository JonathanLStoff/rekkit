fn can_survive(
    level: &GameLevel<'_>,
    pos: BlockPos,
    state: BlockStateId,
    survives: &mut Option<bool>,
) {
    let own = level.registry.state(state).map(|s| &*s.name);
    if survives.is_some() || own != Some(rekkit_rustpower_2::rp2::flora::FLAX_CROP_ID) {
        return;
    }
    if let Some(stage) = rekkit_rustpower_2::flora::plant_state(level, state).stage {
        let (below, above) = (
            rekkit_rustpower_2::flora::plant_at(level, pos, -1),
            rekkit_rustpower_2::flora::plant_at(level, pos, 1),
        );
        *survives = Some(rekkit_rustpower_2::rp2::flora::flax_stands(
            stage, &below, &above,
        ));
    }
}
