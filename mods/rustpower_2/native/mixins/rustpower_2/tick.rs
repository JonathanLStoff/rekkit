fn block_entity_tick(pos: [i32; 3], entity: &mut ModBlockEntity, game: &mut Game<'_>) {
    if !entity.id.starts_with("rustpower_2:") || !game.native_on("rustpower_2") {
        return;
    }

    match entity.id.as_str() {
        "rustpower_2:alloy_furnace" => rekkit_rustpower_2::power::alloy_furnace(game, pos, entity),
        "rustpower_2:wire_blutricity"
        | "rustpower_2:wire_blutricity_insulated"
        | "rustpower_2:wire_jacketed_blutricity"
        | "rustpower_2:solar_panel"
        | "rustpower_2:thermopile"
        | "rustpower_2:wind_turbine"
        | "rustpower_2:battery_box"
        | "rustpower_2:blulectric_furnace"
        | "rustpower_2:blulectric_alloy_furnace"
        | "rustpower_2:pump"
        | "rustpower_2:blulectric_engine"
        | "rustpower_2:charging_bench"
        | "rustpower_2:transformer" => rekkit_rustpower_2::power::tick(game, pos, entity),
        "rustpower_2:not_gate"
        | "rustpower_2:and_gate"
        | "rustpower_2:logic_gate"
        | "rustpower_2:or_gate"
        | "rustpower_2:nand_gate"
        | "rustpower_2:nor_gate"
        | "rustpower_2:xor_gate"
        | "rustpower_2:xnor_gate"
        | "rustpower_2:buffer_gate"
        | "rustpower_2:multiplexer"
        | "rustpower_2:repeater"
        | "rustpower_2:timer"
        | "rustpower_2:counter"
        | "rustpower_2:sequencer"
        | "rustpower_2:pulse_former"
        | "rustpower_2:toggle_latch"
        | "rustpower_2:rs_latch"
        | "rustpower_2:transparent_latch"
        | "rustpower_2:state_cell"
        | "rustpower_2:synchronizer"
        | "rustpower_2:light_sensor"
        | "rustpower_2:randomizer"
        | "rustpower_2:null_cell"
        | "rustpower_2:invert_cell"
        | "rustpower_2:non_invert_cell"
        | "rustpower_2:bus_transceiver" => rekkit_rustpower_2::gates::tick(game, pos, entity),
        "rustpower_2:block_breaker" => rekkit_rustpower_2::world::breaker(game, pos, entity),
        "rustpower_2:igniter" => rekkit_rustpower_2::world::igniter(game, pos, entity),
        "rustpower_2:deployer" => rekkit_rustpower_2::world::deployer(game, pos, entity),
        "rustpower_2:ejector" => rekkit_rustpower_2::movers::ejector(game, pos, entity),
        "rustpower_2:relay" => rekkit_rustpower_2::movers::relay(game, pos, entity),
        "rustpower_2:filter" => rekkit_rustpower_2::movers::filter(game, pos, entity),
        "rustpower_2:transposer" => rekkit_rustpower_2::movers::transposer(game, pos, entity),
        "rustpower_2:item_detector" => rekkit_rustpower_2::movers::detector(game, pos, entity),
        "rustpower_2:sorting_machine" => {
            rekkit_rustpower_2::logistics::sorting_machine(game, pos, entity)
        }
        "rustpower_2:retriever" => rekkit_rustpower_2::logistics::retriever(game, pos, entity),
        "rustpower_2:regulator" => rekkit_rustpower_2::logistics::regulator(game, pos, entity),
        "rustpower_2:frame_motor" => rekkit_rustpower_2::frames::motor(game, pos, entity),
        "rustpower_2:manager" => rekkit_rustpower_2::machines::manager(game, pos, entity),
        "rustpower_2:assembler" => rekkit_rustpower_2::machines::assembler(game, pos, entity),
        "rustpower_2:accelerator" => rekkit_rustpower_2::machines::accelerator(game, pos, entity),
        "rustpower_2:grate" => rekkit_rustpower_2::liquids::grate(game, pos, entity),
        "rustpower_2:pipe" => rekkit_rustpower_2::pipes::pipe(game, pos, entity),
        "rustpower_2:sortron" => rekkit_rustpower_2::machines::sortron(game, pos, entity),
        "rustpower_2:wire"
        | "rustpower_2:wire_red_alloy"
        | "rustpower_2:wire_insulated"
        | "rustpower_2:wire_bundled"
        | "rustpower_2:wire_jacketed" => rekkit_rustpower_2::wires::tick(game, pos),
        "rustpower_2:redstone_tube" | "rustpower_2:frame_redstone_tube" => {
            rekkit_rustpower_2::wires::tick(game, pos);
            rekkit_rustpower_2::tubes::tick(game, pos, entity, None);
        }
        "rustpower_2:pneumatic_tube"
        | "rustpower_2:restrictor_tube"
        | "rustpower_2:magtube"
        | "rustpower_2:frame_tube" => rekkit_rustpower_2::tubes::tick(game, pos, entity, None),
        "rustpower_2:lamp_lit"
        | "rustpower_2:lamp_inverted"
        | "rustpower_2:inverted_lamp"
        | "rustpower_2:lamp_inverted_lit"
        | "rustpower_2:lumar_fixture"
        | "rustpower_2:lumar_fixture_lit"
        | "rustpower_2:lumar_fixture_inverted"
        | "rustpower_2:lumar_fixture_inverted_lit"
        | "rustpower_2:cage_lamp"
        | "rustpower_2:cage_lamp_lit"
        | "rustpower_2:cage_lamp_inverted"
        | "rustpower_2:cage_lamp_inverted_lit" => rekkit_rustpower_2::world::lamp(game, pos),
        "rustpower_2:project_table" => rekkit_rustpower_2::table::tick(game, pos, entity),
        "rustpower_2:cpu" => rekkit_rustpower_2::computer::cpu(game, pos, entity),
        "rustpower_2:display"
        | "rustpower_2:monitor"
        | "rustpower_2:disk_drive"
        | "rustpower_2:io_expander" => rekkit_rustpower_2::computer::device(game, pos, entity),
        "rustpower_2:flax_crop" => rekkit_rustpower_2::flora::flax(game, pos, entity),
        "rustpower_2:rubber_sapling" => rekkit_rustpower_2::flora::sapling(game, pos, entity),
        _ => {}
    }
    rekkit_rustpower_2::screens::sync(entity);
}
