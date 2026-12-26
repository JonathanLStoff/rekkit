fn is_signal_source(level: &GameLevel<'_>, state: BlockStateId, source: &mut bool) {
    let Some(block_name) = level.registry.state(state).map(|s| &*s.name) else {
        return;
    };
    if !block_name.starts_with("rustpower_2:") {
        return;
    }
    if matches!(
        block_name,
        "rustpower_2:wire"
            | "rustpower_2:redstone_tube"
            | "rustpower_2:frame_redstone_tube"
            | "rustpower_2:wire_red_alloy"
            | "rustpower_2:wire_insulated"
            | "rustpower_2:wire_bundled"
            | "rustpower_2:wire_jacketed"
            | "rustpower_2:timer"
            | "rustpower_2:sequencer"
            | "rustpower_2:state_cell"
            | "rustpower_2:rs_latch"
            | "rustpower_2:nor_gate"
            | "rustpower_2:or_gate"
            | "rustpower_2:nand_gate"
            | "rustpower_2:and_gate"
            | "rustpower_2:logic_gate"
            | "rustpower_2:xnor_gate"
            | "rustpower_2:xor_gate"
            | "rustpower_2:pulse_former"
            | "rustpower_2:toggle_latch"
            | "rustpower_2:not_gate"
            | "rustpower_2:buffer_gate"
            | "rustpower_2:multiplexer"
            | "rustpower_2:repeater"
            | "rustpower_2:synchronizer"
            | "rustpower_2:randomizer"
            | "rustpower_2:transparent_latch"
            | "rustpower_2:light_sensor"
            | "rustpower_2:counter"
            | "rustpower_2:null_cell"
            | "rustpower_2:invert_cell"
            | "rustpower_2:non_invert_cell"
            | "rustpower_2:item_detector"
            | "rustpower_2:manager"
            | "rustpower_2:regulator"
    ) {
        *source = true;
    }
}
