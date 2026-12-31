use std::sync::{Mutex, PoisonError};

<<<<<<< HEAD
=======
use rustbm::contraption::{Spike, supported, touch};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Game, Stack};
use rustbm::contraption::{Spike, supported, touch};

<<<<<<< HEAD
const IDS: [&str; 3] = [
    "rustbm:spikes",
    "rustbm:poison_spikes",
    "rustbm:flammable_spikes",
];
=======
const IDS: [&str; 3] = ["rustbm:spikes", "rustbm:poison_spikes", "rustbm:flammable_spikes"];
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
const PISTONS: [&str; 3] = [
    "minecraft:piston_head",
    "minecraft:piston",
    "minecraft:sticky_piston",
];

const SIDES: [([i32; 3], BlockFace); 6] = [
    ([-1, 0, 0], BlockFace::East),
    ([1, 0, 0], BlockFace::West),
    ([0, 0, -1], BlockFace::South),
    ([0, 0, 1], BlockFace::North),
    ([0, 1, 0], BlockFace::Down),
    ([0, -1, 0], BlockFace::Up),
];

static DROPS: Mutex<Vec<(String, [i32; 3], &'static str)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let poison = r.effect_key("minecraft:poison");
    for spike in Spike::ALL {
        let block = r.block_key(IDS[usize::from(spike.meta())]);
        r.block_part(
            block,
            Spikes {
                spike,
                block,
                poison,
            },
        );
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let due: Vec<_> = {
        let mut drops = DROPS.lock().unwrap_or_else(PoisonError::into_inner);
        if drops.is_empty() {
            return;
        }
        let dimension = level.dimension_id();
        drops.extract_if(.., |(at, _, _)| at == dimension).collect()
    };
    let mut game = Game::at(host, level);
    for (_, pos, item) in due {
        game.pop_resource(
            pos,
            Stack {
                item: item.into(),
                count: 1,
                damage: 0,
                extra: None,
            },
        );
    }
}

struct Spikes {
    spike: Spike,
    block: BlockKey,
    poison: EffectKey,
}

#[mod_api::horizon_part]
impl BlockPart for Spikes {
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        let _ = level.schedule_block_tick([x, y, z], self.block, 1);
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        let mut solid = [false; 6];
        let mut piston = [false; 6];
        for (i, (d, face)) in SIDES.into_iter().enumerate() {
            let beside = at(pos, d);
            let Some(state) = level.block_state(beside) else {
                return Flow::Continue;
            };
            let Some(id) = level.state_block(state) else {
                return Flow::Continue;
            };
            piston[i] = PISTONS.contains(&id);
            solid[i] = level.face_sturdy(beside, face, SupportType::Full) == Some(true);
        }
        if supported(solid, piston) {
            return Flow::Continue;
        }
        let item = IDS[usize::from(self.spike.meta())];
        level.remove_block(pos, false);
        DROPS.lock().unwrap_or_else(PoisonError::into_inner).push((
            event.dimension.key().id().to_string(),
            pos,
            item,
        ));
        Flow::Cancel
    }

    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let hit = touch(self.spike);
        let anchor = InsideEffect::ClearFreeze;
        event.run_before(
            anchor,
            EntityWrite::Hurt {
                source: None,
                amount: hit.damage,
            },
        );
        if let Some(duration) = hit.poison {
            let write = EntityWrite::AddEffect {
                effect: self.poison,
                duration,
                amplifier: 0,
            };
            event.run_before(anchor, write);
        }
        if let Some(ticks) = hit.fire {
            event.run_before(anchor, EntityWrite::SetFireTicks(ticks));
        }
    }
}

fn at(pos: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]]
}
