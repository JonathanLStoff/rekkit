fn random_tick(level: &GameLevel<'_>, pos: BlockPos, state: BlockStateId, handled: &mut bool) {
    let _ = pos;
    let Some(block_name) = level.registry.state(state).map(|s| &*s.name) else {
        return;
    };
    if !block_name.starts_with("rustpower_2:") {
        return;
    }
    // The sapling and flax grow from their block entities, not as vanilla's oak and wheat.
    if matches!(
        block_name,
        "rustpower_2:rubber_sapling" | "rustpower_2:flax_crop"
    ) {
        *handled = true;
    }
}
