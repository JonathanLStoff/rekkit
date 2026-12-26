fn block_entity_container(block: &str, container: &mut Option<ModContainer>) {
    if container.is_some() || !block.starts_with("rustpower_2:") {
        return;
    }
    match block {
        "rustpower_2:alloy_furnace" => {
            let matrix: Vec<usize> = (0..9).collect();
            let fuel = vec![9];
            let result = vec![10];
            let inputs: Vec<usize> = (0..10).collect();
            *container = Some(ModContainer {
                slots: 27,
                menu: Some("minecraft:generic_9x3".into()),
                inputs,
                outputs: result.clone(),
                // Face order: Down, Up, North, South, West, East
                faces: [
                    result,
                    matrix,
                    fuel.clone(),
                    fuel.clone(),
                    fuel.clone(),
                    fuel,
                ],
            });
        }
        "rustpower_2:blulectric_alloy_furnace" => {
            let matrix: Vec<usize> = (0..9).collect();
            let result = vec![9];
            *container = Some(ModContainer {
                slots: 27,
                menu: Some("minecraft:generic_9x3".into()),
                inputs: matrix.clone(),
                outputs: result.clone(),
                faces: [
                    result,
                    matrix.clone(),
                    matrix.clone(),
                    matrix.clone(),
                    matrix.clone(),
                    matrix,
                ],
            });
        }
        "rustpower_2:blulectric_furnace" => {
            let input = vec![0];
            let result = vec![2];
            *container = Some(ModContainer {
                slots: 3,
                menu: Some("minecraft:furnace".into()),
                inputs: input.clone(),
                outputs: result.clone(),
                faces: [
                    result,
                    input.clone(),
                    input.clone(),
                    input.clone(),
                    input.clone(),
                    input,
                ],
            });
        }
        "rustpower_2:project_table" => {
            let storage: Vec<usize> = (11..29).collect();
            *container = Some(ModContainer {
                slots: 36,
                menu: Some("minecraft:generic_9x4".into()),
                inputs: storage.clone(),
                outputs: storage.clone(),
                faces: std::array::from_fn(|_| storage.clone()),
            });
        }
        "rustpower_2:buffer_chest" | "rustpower_2:buffer" => {
            let slots: Vec<usize> = (0..20).collect();
            *container = Some(ModContainer {
                slots: 27,
                menu: Some("minecraft:generic_9x3".into()),
                inputs: slots.clone(),
                outputs: slots.clone(),
                faces: std::array::from_fn(|_| slots.clone()),
            });
        }
        "rustpower_2:manager" => {
            let slots: Vec<usize> = Vec::new();
            *container = Some(ModContainer {
                slots: 27,
                menu: Some("minecraft:generic_9x3".into()),
                inputs: slots.clone(),
                outputs: slots.clone(),
                faces: std::array::from_fn(|_| slots.clone()),
            });
        }
        "rustpower_2:regulator" => {
            let buffer: Vec<usize> = (9..18).collect();
            let all: Vec<usize> = (0..27).collect();
            *container = Some(ModContainer {
                slots: 27,
                menu: Some("minecraft:generic_9x3".into()),
                inputs: buffer.clone(),
                outputs: buffer.clone(),
                faces: std::array::from_fn(|_| all.clone()),
            });
        }
        "rustpower_2:charging_bench" => {
            let slots: Vec<usize> = (0..16).collect();
            *container = Some(ModContainer {
                slots: 18,
                menu: Some("minecraft:generic_9x2".into()),
                inputs: slots.clone(),
                outputs: slots.clone(),
                faces: std::array::from_fn(|_| slots.clone()),
            });
        }
        "rustpower_2:assembler" => {
            let inventory: Vec<usize> = (16..34).collect();
            *container = Some(ModContainer {
                slots: 36,
                menu: Some("minecraft:generic_9x4".into()),
                inputs: inventory.clone(),
                outputs: inventory.clone(),
                faces: std::array::from_fn(|_| inventory.clone()),
            });
        }
        "rustpower_2:sorting_machine" => {
            let slots: Vec<usize> = (0..40).collect();
            *container = Some(ModContainer {
                slots: 45,
                menu: Some("minecraft:generic_9x5".into()),
                inputs: slots.clone(),
                outputs: slots.clone(),
                faces: std::array::from_fn(|_| slots.clone()),
            });
        }
        "rustpower_2:battery_box" => {
            let charge = vec![0];
            let discharge = vec![1];
            *container = Some(ModContainer {
                slots: 9,
                menu: Some("minecraft:generic_3x3".into()),
                inputs: charge.clone(),
                outputs: discharge.clone(),
                faces: [
                    discharge,
                    charge.clone(),
                    charge.clone(),
                    charge.clone(),
                    charge.clone(),
                    charge,
                ],
            });
        }
        "rustpower_2:wind_turbine" => {
            let slot = vec![0];
            *container = Some(ModContainer {
                slots: 9,
                menu: Some("minecraft:generic_3x3".into()),
                inputs: slot.clone(),
                outputs: slot.clone(),
                faces: std::array::from_fn(|_| slot.clone()),
            });
        }
        "rustpower_2:deployer"
        | "rustpower_2:ejector"
        | "rustpower_2:filter"
        | "rustpower_2:item_detector"
        | "rustpower_2:relay"
        | "rustpower_2:retriever" => {
            let slots: Vec<usize> = (0..9).collect();
            *container = Some(ModContainer {
                slots: 9,
                menu: Some("minecraft:generic_3x3".into()),
                inputs: slots.clone(),
                outputs: slots.clone(),
                faces: std::array::from_fn(|_| slots.clone()),
            });
        }
        // Screens without slots: the menu only carries their data and buttons. The disk drive's
        // first slot holds its disk, which only a click on the block moves.
        "rustpower_2:counter"
        | "rustpower_2:cpu"
        | "rustpower_2:disk_drive"
        | "rustpower_2:display"
        | "rustpower_2:io_expander"
        | "rustpower_2:monitor"
        | "rustpower_2:sequencer"
        | "rustpower_2:sortron"
        | "rustpower_2:state_cell"
        | "rustpower_2:timer" => {
            *container = Some(ModContainer {
                slots: 9,
                menu: Some("minecraft:generic_9x1".into()),
                inputs: vec![],
                outputs: vec![],
                faces: std::array::from_fn(|_| vec![]),
            });
        }
        _ => {}
    }
}
