fn perform_bonemeal(
    level: &mut GameLevel<'_>,
    ticks: &mut Ticks,
    pos: BlockPos,
    state: BlockStateId,
) {
    if level.registry.state(state).map(|s| &*s.name)
        == Some(rekkit_rustpower_2::rp2::flora::FLAX_CROP_ID)
    {
        // Ripe at once; its block entity puts out the top.
        level.native_set_block_property(ticks, [pos.x, pos.y, pos.z], "age", "7", 3);
    }
}
