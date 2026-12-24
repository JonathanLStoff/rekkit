fn block_entity_tick(pos: [i32; 3], entity: &mut ModBlockEntity, game: &mut Game<'_>) {
    if !entity.id.starts_with("redpower_2:") || !game.native_on("redpower_2") {
        return;
    }

    match entity.id.as_str() {
        "redpower_2:alloy_furnace" => rekkit_redpower_2::power::alloy_furnace(game, pos, entity),
        "redpower_2:wire_blutricity"
        | "redpower_2:wire_blutricity_insulated"
        | "redpower_2:wire_jacketed_blutricity"
        | "redpower_2:solar_panel"
        | "redpower_2:thermopile"
        | "redpower_2:wind_turbine"
        | "redpower_2:battery_box"
        | "redpower_2:blulectric_furnace"
        | "redpower_2:blulectric_alloy_furnace"
        | "redpower_2:pump"
        | "redpower_2:blulectric_engine"
        | "redpower_2:charging_bench"
        | "redpower_2:transformer" => rekkit_redpower_2::power::tick(game, pos, entity),
        "redpower_2:not_gate"
        | "redpower_2:and_gate"
        | "redpower_2:logic_gate"
        | "redpower_2:or_gate"
        | "redpower_2:nand_gate"
        | "redpower_2:nor_gate"
        | "redpower_2:xor_gate"
        | "redpower_2:xnor_gate"
        | "redpower_2:buffer_gate"
        | "redpower_2:multiplexer"
        | "redpower_2:repeater"
        | "redpower_2:timer"
        | "redpower_2:counter"
        | "redpower_2:sequencer"
        | "redpower_2:pulse_former"
        | "redpower_2:toggle_latch"
        | "redpower_2:rs_latch"
        | "redpower_2:transparent_latch"
        | "redpower_2:state_cell"
        | "redpower_2:synchronizer"
        | "redpower_2:light_sensor"
        | "redpower_2:randomizer"
        | "redpower_2:null_cell"
        | "redpower_2:invert_cell"
        | "redpower_2:non_invert_cell"
        | "redpower_2:bus_transceiver" => rekkit_redpower_2::gates::tick(game, pos, entity),
        "redpower_2:block_breaker" => rekkit_redpower_2::world::breaker(game, pos, entity),
        "redpower_2:igniter" => rekkit_redpower_2::world::igniter(game, pos, entity),
        "redpower_2:deployer" => rekkit_redpower_2::world::deployer(game, pos, entity),
        "redpower_2:ejector" => rekkit_redpower_2::movers::ejector(game, pos, entity),
        "redpower_2:relay" => rekkit_redpower_2::movers::relay(game, pos, entity),
        "redpower_2:filter" => rekkit_redpower_2::movers::filter(game, pos, entity),
        "redpower_2:transposer" => rekkit_redpower_2::movers::transposer(game, pos, entity),
        "redpower_2:item_detector" => rekkit_redpower_2::movers::detector(game, pos, entity),
        "redpower_2:sorting_machine" => {
            rekkit_redpower_2::logistics::sorting_machine(game, pos, entity)
        }
        "redpower_2:retriever" => rekkit_redpower_2::logistics::retriever(game, pos, entity),
        "redpower_2:regulator" => rekkit_redpower_2::logistics::regulator(game, pos, entity),
        "redpower_2:frame_motor" => rekkit_redpower_2::frames::motor(game, pos, entity),
        "redpower_2:manager" => rekkit_redpower_2::machines::manager(game, pos, entity),
        "redpower_2:assembler" => rekkit_redpower_2::machines::assembler(game, pos, entity),
        "redpower_2:accelerator" => rekkit_redpower_2::machines::accelerator(game, pos, entity),
        "redpower_2:grate" => rekkit_redpower_2::liquids::grate(game, pos, entity),
        "redpower_2:pipe" => rekkit_redpower_2::pipes::pipe(game, pos, entity),
        "redpower_2:sortron" => rekkit_redpower_2::machines::sortron(game, pos, entity),
        "redpower_2:wire"
        | "redpower_2:wire_red_alloy"
        | "redpower_2:wire_insulated"
        | "redpower_2:wire_bundled"
        | "redpower_2:wire_jacketed" => rekkit_redpower_2::wires::tick(game, pos),
        "redpower_2:redstone_tube" | "redpower_2:frame_redstone_tube" => {
            rekkit_redpower_2::wires::tick(game, pos);
            rekkit_redpower_2::tubes::tick(game, pos, entity, None);
        }
        "redpower_2:pneumatic_tube"
        | "redpower_2:restrictor_tube"
        | "redpower_2:magtube"
        | "redpower_2:frame_tube" => rekkit_redpower_2::tubes::tick(game, pos, entity, None),
        "redpower_2:lamp_lit"
        | "redpower_2:lamp_inverted"
        | "redpower_2:inverted_lamp"
        | "redpower_2:lamp_inverted_lit"
        | "redpower_2:lumar_fixture"
        | "redpower_2:lumar_fixture_lit"
        | "redpower_2:lumar_fixture_inverted"
        | "redpower_2:lumar_fixture_inverted_lit"
        | "redpower_2:cage_lamp"
        | "redpower_2:cage_lamp_lit"
        | "redpower_2:cage_lamp_inverted"
        | "redpower_2:cage_lamp_inverted_lit" => rekkit_redpower_2::world::lamp(game, pos),
        "redpower_2:project_table" => rekkit_redpower_2::table::tick(game, pos, entity),
        "redpower_2:cpu" => rekkit_redpower_2::computer::cpu(game, pos, entity),
        "redpower_2:display"
        | "redpower_2:monitor"
        | "redpower_2:disk_drive"
        | "redpower_2:io_expander" => rekkit_redpower_2::computer::device(game, pos, entity),
        "redpower_2:flax_crop" => rekkit_redpower_2::flora::flax(game, pos, entity),
        "redpower_2:rubber_sapling" => rekkit_redpower_2::flora::sapling(game, pos, entity),
        _ => {}
    }
    rekkit_redpower_2::screens::sync(entity);
}
