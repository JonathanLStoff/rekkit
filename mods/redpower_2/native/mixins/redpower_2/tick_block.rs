fn tick_block(level: &GameLevel<'_>, pos: BlockPos, state: BlockStateId, handled: &mut bool) {
    let _ = pos;
    let Some(block_name) = level.registry.state(state).map(|s| &*s.name) else {
        return;
    };
    if !block_name.starts_with("redpower_2:") {
        return;
    }
    // Gates and dispenser-template machines are driven by their block entities: vanilla's
    // repeater must not act on them, nor vanilla's dispenser spit out their contents.
    if rekkit_redpower_2::rp2::logic::kind(block_name).is_some()
        || matches!(
            block_name,
            "redpower_2:block_breaker"
                | "redpower_2:deployer"
                | "redpower_2:ejector"
                | "redpower_2:filter"
                | "redpower_2:igniter"
                | "redpower_2:item_detector"
                | "redpower_2:relay"
                | "redpower_2:retriever"
                | "redpower_2:sortron"
                | "redpower_2:transposer"
                | "redpower_2:assembler"
                | "redpower_2:manager"
                | "redpower_2:regulator"
                | "redpower_2:sorting_machine"
        )
    {
        *handled = true;
    }
}
