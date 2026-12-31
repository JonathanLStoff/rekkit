//! Our blocks in a structure that is placed turned or mirrored (`ox::base::turning`).

use mod_api::*;
use ox::base::turning::{BLOCKS, Change, turned};

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    for name in BLOCKS {
        let block = r.block_key(&format!("openblocks:{name}"));
        r.block_part(block, Turns);
    }
}

struct Turns;

#[mod_api::horizon_part]
impl BlockPart for Turns {
    fn rotate(&self, host: &dyn WorldgenHost, event: &mut RotateEvent<'_>) {
        let change = match event.rotation {
            StructureRotation::Clockwise90 => Change::Clockwise90,
            StructureRotation::Clockwise180 => Change::Clockwise180,
            StructureRotation::Counterclockwise90 => Change::Counterclockwise90,
            _ => return,
        };
        *event.rotated = placed(host, event.state, change);
    }

    fn mirror(&self, host: &dyn WorldgenHost, event: &mut MirrorEvent<'_>) {
        let change = match event.mirror {
            StructureMirror::LeftRight => Change::LeftRight,
            StructureMirror::FrontBack => Change::FrontBack,
            _ => return,
        };
        *event.mirrored = placed(host, event.state, change);
    }
}

fn placed(host: &dyn WorldgenHost, state: BlockState, change: Change) -> BlockState {
    let properties = turned(|key| host.state_property(state, key), change);
    properties.into_iter().fold(state, |state, (key, value)| {
        let with = host.state_with_property(state, key, value);
        with.unwrap_or(state)
    })
}
