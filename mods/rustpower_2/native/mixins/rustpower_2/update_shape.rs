fn update_shape(
    level: &GameLevel<'_>,
    pos: BlockPos,
    state: BlockStateId,
    direction: Direction,
    neighbour: BlockStateId,
    new: &mut Option<BlockStateId>,
) {
    let _ = pos;
    let (Some(tube), Some(other)) = (level.registry.state(state), level.registry.state(neighbour))
    else {
        return;
    };
    if new.is_some() || !tube.name.starts_with("rustpower_2:") {
        return;
    }
    // Tubes and wires: the engine joins them to anything in their tag; paints, colours and a
    // machine's closed sides are the mod's.
    let own = |key: &str| tube.properties.get(key).map(|v| v.to_string());
    let theirs = |key: &str| other.properties.get(key).map(|v| v.to_string());
    let answer = if rekkit_rustpower_2::tubes::weight(&tube.name).is_some() {
        rekkit_rustpower_2::tubes::shape(&tube.name, own, direction, &other.name, theirs)
    } else if tube.name == "rustpower_2:pipe" {
        rekkit_rustpower_2::pipes::shape(direction, &other.name, theirs)
    } else {
        rekkit_rustpower_2::tubes::toward(direction).and_then(|to| {
            rekkit_rustpower_2::wires::shape(&tube.name, own, to, &other.name, theirs)
        })
    };
    if let Some((side, joined)) = answer {
        *new = with_property(level.registry, state, side, joined);
    }
}
