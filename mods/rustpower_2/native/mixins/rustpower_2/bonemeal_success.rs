fn bonemeal_success(level: &GameLevel<'_>, state: BlockStateId, success: &mut bool) {
    if level.registry.state(state).map(|s| &*s.name)
        == Some(rekkit_rustpower_2::rp2::flora::FLAX_CROP_ID)
    {
        *success = true;
    }
}
