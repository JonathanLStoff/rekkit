//! Humus wears out under roots and bog earth ripens into peat near water (`BlockSoil`).

use fo::farm::{BOG, HUMUS};
use mod_api::*;

/// What 1.7.10 counts as rooted besides logs, saplings and crops: its other `IGrowable`s.
const GROWING: [&str; 12] = [
    "minecraft:grass_block",
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:sunflower",
    "minecraft:lilac",
    "minecraft:rose_bush",
    "minecraft:peony",
    "minecraft:cocoa",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
];

pub fn register(r: &mut dyn Registrar) {
    let dirt = r.block_key("minecraft:dirt");
    let humus = r.block_key(HUMUS);
    r.block_part(humus, Humus { dirt });
    let bog = r.block_key(BOG);
    r.block_part(bog, BogEarth);
}

fn tagged(level: &dyn LevelHost, state: BlockState, tags: &[&str]) -> bool {
    let block = state.block();
    tags.iter()
        .any(|tag| level.block_in_tag(block, tag) == Some(true))
}

fn rooting(level: &dyn LevelHost, at: [i32; 3]) -> bool {
    let Some(state) = level.block_state(at) else {
        return false;
    };
    let tags = ["minecraft:logs", "minecraft:saplings", "minecraft:crops"];
    let id = level.state_block(state);
    tagged(level, state, &tags) || id.is_some_and(|id| GROWING.contains(&id))
}

/// `isEnrooted`: the first rooted thing on the 3x3 above counts, unless it is the one straight up.
fn enrooted(level: &dyn LevelHost, pos: BlockPos) -> bool {
    let cells = (-1..=1).flat_map(|x| (-1..=1).map(move |z| [x, z]));
    let first = cells
        .into_iter()
        .find(|&[x, z]| rooting(level, [pos.x + x, pos.y + 1, pos.z + z]));
    first.is_some_and(|cell| cell != [0, 0])
}

fn moistened(level: &dyn LevelHost, pos: BlockPos) -> bool {
    let water = |at| {
        let state = level.block_state(at);
        state.and_then(|state| level.state_block(state)) == Some("minecraft:water")
    };
    (-2..=2).any(|x| (-2..=2).any(|z| water([pos.x + x, pos.y, pos.z + z])))
}

fn one_in(level: &mut dyn LevelWriteHost, odds: i32) -> bool {
    let Some(mut random) = level.random() else {
        return false;
    };
    let roll = random.next_int_bound(odds).unwrap_or(1);
    level.set_random(random);
    roll == 0
}

fn stage(level: &dyn LevelHost, state: BlockState, key: &str) -> u32 {
    let value = level.state_property(state, key);
    value.and_then(|value| value.parse().ok()).unwrap_or(0)
}

fn place(level: &mut dyn LevelWriteHost, pos: BlockPos, state: BlockState) {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    level.set_block([pos.x, pos.y, pos.z], state, flags);
}

struct Humus {
    dirt: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Humus {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if !enrooted(level, event.pos) || !one_in(level, 140) {
            return Flow::Cancel;
        }
        let grade = stage(level, event.state, "grade") + 1;
        let states = level.block_states();
        let worn = if grade >= 3 {
            BlockState::of(&states, self.dirt, &[]).ok()
        } else {
            event.state.with(&states, "grade", &grade.to_string()).ok()
        };
        if let Some(worn) = worn {
            place(level, event.pos, worn);
        }
        Flow::Cancel
    }

    /// Crops and plains plants stand on it (`canSustainPlant`).
    fn can_sustain_plant(
        &self,
        level: &dyn LevelHost,
        event: &mut CanSustainPlantEvent,
    ) -> Option<bool> {
        let tags = [
            "minecraft:saplings",
            "minecraft:crops",
            "minecraft:small_flowers",
        ];
        let id = level.state_block(event.state);
        let grass = id.is_some_and(|id| GROWING[1..9].contains(&id));
        (grass || tagged(level, event.state, &tags)).then_some(true)
    }
}

struct BogEarth;

#[mod_api::horizon_part]
impl BlockPart for BogEarth {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let maturity = stage(level, event.state, "maturity");
        if maturity >= 3 || !moistened(level, event.pos) || !one_in(level, 13) {
            return Flow::Cancel;
        }
        let states = level.block_states();
        let riper = event
            .state
            .with(&states, "maturity", &(maturity + 1).to_string());
        if let Ok(riper) = riper {
            place(level, event.pos, riper);
        }
        Flow::Cancel
    }
}
