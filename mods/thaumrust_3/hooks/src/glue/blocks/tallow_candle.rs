use std::sync::OnceLock;

use mod_api::*;
use tc::bellows::PART;
use tc::tallow_candle::{BLOCKS, calls_itself_solid, falls, flame, support};

struct Burning {
    blocks: [BlockKey; 16],
    particles: [ParticleKey; 2],
}

static BURNING: OnceLock<Burning> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let blocks = BLOCKS.map(|block| r.block_key(block));
    for block in blocks {
        r.block_part(block, Candle);
    }
    let particles = ["minecraft:smoke", "minecraft:flame"].map(|id| r.particle_key(id));
    let _ = BURNING.set(Burning { blocks, particles });
}

pub fn animate(host: &mut dyn ClientHost, event: &BlockAnimateTickEvent<'_>) {
    let Some(burning) = BURNING.get() else {
        return;
    };
    if !burning.blocks.contains(&event.state.block()) {
        return;
    }
    let at = flame(event.pos);
    for particle in &burning.particles {
        host.add_particle(&ParticleOptions::simple(*particle), at, [0.0; 3]);
    }
}

fn solid_top(level: &(impl LevelHost + ?Sized), pos: BlockPos) -> Option<bool> {
    let BlockPos { x, y, z } = pos;
    let below = support([x, y, z]);
    let state = level.block_state(below)?;
    let part = level.state_property(state, PART);
    if level
        .state_block(state)
        .is_some_and(|block| calls_itself_solid(block, part))
    {
        return Some(true);
    }
    if !level.face_sturdy(below, BlockFace::Up, SupportType::Full)? {
        return Some(false);
    }
    let conducts = level.block_states().is_redstone_conductor(state)?;
    Some(conducts || is_upper_half(|name| level.state_property(state, name)))
}

fn is_upper_half<'a>(property: impl Fn(&str) -> Option<&'a str>) -> bool {
    property("type") == Some("top")
        || (property("half") == Some("top") && property("shape").is_some())
}

struct Candle;

#[mod_api::horizon_part]
impl BlockPart for Candle {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        solid_top(level, event.pos)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;

        let placed = level.block_state([x, y, z])?;
        if placed.block() != event.state.block() || !falls(solid_top(level, event.pos)) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upper(state: &[(&str, &'static str)]) -> bool {
        is_upper_half(|name| {
            let mut state = state.iter();
            state.find(|(key, _)| *key == name).map(|(_, value)| *value)
        })
    }

    #[test]
    fn upper_slabs_and_upside_down_stairs_hold_a_candle_but_trapdoors_do_not() {
        assert!(upper(&[("type", "top")]));
        assert!(!upper(&[("type", "bottom")]));
        assert!(upper(&[("half", "top"), ("shape", "straight")]));
        assert!(!upper(&[("half", "bottom"), ("shape", "straight")]));
        assert!(!upper(&[("half", "top"), ("open", "false")]));
        assert!(!upper(&[]));
    }
}
