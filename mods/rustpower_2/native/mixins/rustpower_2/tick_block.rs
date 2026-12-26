fn tick_block(level: &GameLevel<'_>, pos: BlockPos, state: BlockStateId, handled: &mut bool) {
    let _ = pos;
    let Some(block_name) = level.registry.state(state).map(|s| &*s.name) else {
        return;
    };
    if !block_name.starts_with("rustpower_2:") {
        return;
    }
    // Gates and dispenser-template machines are driven by their block entities: vanilla's
    // repeater must not act on them, nor vanilla's dispenser spit out their contents.
    if rekkit_rustpower_2::rp2::logic::kind(block_name).is_some()
        || matches!(
            block_name,
            "rustpower_2:block_breaker"
                | "rustpower_2:deployer"
                | "rustpower_2:ejector"
                | "rustpower_2:filter"
                | "rustpower_2:igniter"
                | "rustpower_2:item_detector"
                | "rustpower_2:relay"
                | "rustpower_2:retriever"
                | "rustpower_2:sortron"
                | "rustpower_2:transposer"
                | "rustpower_2:assembler"
                | "rustpower_2:manager"
                | "rustpower_2:regulator"
                | "rustpower_2:sorting_machine"
        )
    {
        *handled = true;
    }
}
