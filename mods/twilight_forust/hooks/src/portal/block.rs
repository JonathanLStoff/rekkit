use super::cells::{self, POOL};
use mod_api::*;
use twilight_forust::portal::{self as rules};

pub struct Frame;

#[mod_api::horizon_part]
impl BlockPart for Frame {
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if frame_holds(level, pos) {
            return;
        }
        let Some(water) = level.block_state_id("minecraft:water") else {
            return;
        };
        let _ = level.set_block(
            pos,
            water,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

fn frame_holds(level: &dyn LevelHost, pos: [i32; 3]) -> bool {
    let read = |at: [i32; 3]| {
        let name = level
            .block_state(at)
            .and_then(|state| level.state_block(state));
        cells::classify(name)
    };
    POOL.iter().any(|[dx, dz]| {
        let (pool, under, ring, above) = cells::read_frame(&read, pos[0] - dx, pos[2] - dz, pos[1]);
        rules::forms(&pool, &under, &ring, &above)
    })
}
