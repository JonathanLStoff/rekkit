//! Rules of augment: which item installs which effect, by item id without the namespace.
//! Augments no block of this kind takes (the extruder boost) are not in the tables.

use crate::dynamo::{DynamoAugment, DynamoEffect};
use crate::machine::{Augment, Effect};

const MACHINE: &[(&str, Effect, u8)] = &[
    ("augment_general_auto_output", Effect::AutoOutput, 1),
    ("augment_general_auto_input", Effect::AutoInput, 1),
    ("augment_general_reconfig_sides", Effect::ReconfigSides, 1),
    (
        "augment_general_redstone_control",
        Effect::RedstoneControl,
        1,
    ),
    ("augment_machine_speed_1", Effect::MachineSpeed, 1),
    ("augment_machine_speed_2", Effect::MachineSpeed, 2),
    ("augment_machine_speed_3", Effect::MachineSpeed, 3),
    ("augment_machine_secondary_1", Effect::MachineSecondary, 1),
    ("augment_machine_secondary_2", Effect::MachineSecondary, 2),
    ("augment_machine_secondary_3", Effect::MachineSecondary, 3),
    ("augment_machine_null", Effect::MachineNull, 1),
    ("augment_machine_furnace_food", Effect::FurnaceFood, 1),
];

const DYNAMO: &[(&str, DynamoEffect, u8)] = &[
    ("augment_dynamo_efficiency_1", DynamoEffect::Efficiency, 1),
    ("augment_dynamo_efficiency_2", DynamoEffect::Efficiency, 2),
    ("augment_dynamo_efficiency_3", DynamoEffect::Efficiency, 3),
    ("augment_dynamo_output_1", DynamoEffect::Output, 1),
    ("augment_dynamo_output_2", DynamoEffect::Output, 2),
    ("augment_dynamo_output_3", DynamoEffect::Output, 3),
    ("augment_dynamo_coil_duct", DynamoEffect::CoilDuct, 1),
    ("augment_dynamo_throttle", DynamoEffect::Throttle, 1),
    (
        "augment_general_redstone_control",
        DynamoEffect::RedstoneControl,
        1,
    ),
];

/// The machine augment an item installs, or None when no machine effect is in its table.
pub fn machine_augment(item: &str) -> Option<Augment> {
    let (_, effect, level) = MACHINE.iter().find(|(id, ..)| *id == item)?;
    Some(Augment {
        effects: vec![(*effect, *level)],
    })
}

/// The dynamo augment an item installs, or None when no dynamo effect is in its table.
pub fn dynamo_augment(item: &str) -> Option<DynamoAugment> {
    let (_, effect, level) = DYNAMO.iter().find(|(id, ..)| *id == item)?;
    Some(DynamoAugment {
        effects: vec![(*effect, *level)],
    })
}

/// The augments a new machine, accumulator or insolator starts with (`BlockMachine#initialize`, all
/// three config defaults on).
const MACHINE_DEFAULTS: &[&str] = &[
    "augment_general_auto_output",
    "augment_general_redstone_control",
    "augment_general_reconfig_sides",
];

/// The augment a new dynamo starts with (`BlockDynamo#initialize`, redstone control in slot 0).
const DYNAMO_DEFAULTS: &[&str] = &["augment_general_redstone_control"];

pub fn machine_defaults() -> Vec<Augment> {
    MACHINE_DEFAULTS
        .iter()
        .filter_map(|id| machine_augment(id))
        .collect()
}

pub fn dynamo_defaults() -> Vec<DynamoAugment> {
    DYNAMO_DEFAULTS
        .iter()
        .filter_map(|id| dynamo_augment(id))
        .collect()
}

/// Every augment item, by its name without the namespace.
pub fn item_ids() -> impl Iterator<Item = &'static str> {
    let machine = MACHINE.iter().map(|(id, ..)| *id);
    machine.chain(DYNAMO.iter().map(|(id, ..)| *id))
}

/// The item an installed machine augment drops as on break. A default is not dropped: a new
/// machine starts with it again, so a broken and replaced machine does not multiply it.
pub fn machine_drop(augment: &Augment) -> Option<&'static str> {
    machine_item(augment).filter(|id| !MACHINE_DEFAULTS.contains(id))
}

/// The item an installed dynamo augment drops as on break; a default is not dropped.
pub fn dynamo_drop(augment: &DynamoAugment) -> Option<&'static str> {
    dynamo_item(augment).filter(|id| !DYNAMO_DEFAULTS.contains(id))
}

/// The item an installed machine augment came from, for dropping it on break.
pub fn machine_item(augment: &Augment) -> Option<&'static str> {
    MACHINE
        .iter()
        .find(|(_, e, l)| augment.effects == [(*e, *l)])
        .map(|(id, ..)| *id)
}

/// The item an installed dynamo augment came from, for dropping it on break.
pub fn dynamo_item(augment: &DynamoAugment) -> Option<&'static str> {
    DYNAMO
        .iter()
        .find(|(_, e, l)| augment.effects == [(*e, *l)])
        .map(|(id, ..)| *id)
}
