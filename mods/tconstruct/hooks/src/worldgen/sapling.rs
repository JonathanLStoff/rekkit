use ex::worldgen;
use mod_api::*;

const GROW_ODDS: i32 = 10;
const LIGHT_LIMIT: i32 = 9;

pub struct Sapling {
    pub trunk: BlockKey,
    pub leaf: BlockKey,
}

fn name_at(level: &dyn LevelWriteHost, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(pos)?;
    level.state_block(state).map(str::to_string)
}

fn one_in(level: &mut dyn LevelWriteHost, odds: i32) -> bool {
    let Some(mut random) = level.random() else {
        return false;
    };
    let roll = random.next_int_bound(odds).unwrap_or(1);
    level.set_random(random);
    roll == 0
}

fn grow(level: &mut dyn LevelWriteHost, pos: [i32; 3], trunk: BlockKey, leaf: BlockKey) -> bool {
    let height = {
        let Some(mut random) = level.random() else {
            return false;
        };
        let height = worldgen::TREE_MIN
            + random
                .next_int_bound(worldgen::TREE_SPAN as i32)
                .unwrap_or(0);
        level.set_random(random);
        height
    };
    let ground = name_at(level, [pos[0], pos[1] - 1, pos[2]]);
    if !matches!(
        ground.as_deref(),
        Some("tconstruct:crafted_soil")
            | Some("tconstruct:slime_grass")
            | Some("tconstruct:slime_dirt")
    ) {
        return false;
    }
    let cells = worldgen::tree_cells(height);
    for ([dx, dy, dz], _) in &cells {
        let target = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let free = matches!(
            name_at(level, target).as_deref(),
            Some("minecraft:air")
                | Some("minecraft:cave_air")
                | Some("tconstruct:slime_leaves")
                | Some("tconstruct:slime_sapling")
        );
        if !free {
            return false;
        }
    }
    let Some(trunk_state) = level.block_state_default(trunk) else {
        return false;
    };
    let Some(leaf_state) = level.block_state_default(leaf) else {
        return false;
    };
    for ([dx, dy, dz], is_leaf) in cells {
        let state = if is_leaf { leaf_state } else { trunk_state };
        let target = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        level.set_block(
            target,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
    true
}

fn stage(level: &dyn LevelWriteHost, pos: [i32; 3]) -> i32 {
    level
        .block_state(pos)
        .and_then(|state| level.state_property(state, "stage"))
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0)
}

fn set_stage(level: &mut dyn LevelWriteHost, pos: [i32; 3], value: i32) {
    let Some(state) = level.block_state(pos) else {
        return;
    };
    let states = level.block_states();
    if let Ok(next) = state.with(&states, "stage", &value.to_string()) {
        level.set_block(
            pos,
            next,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

fn step(level: &mut dyn LevelWriteHost, pos: [i32; 3], trunk: BlockKey, leaf: BlockKey) {
    if stage(level, pos) == 0 {
        set_stage(level, pos, 1);
    } else {
        grow(level, pos, trunk, leaf);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let above = [pos[0], pos[1] + 1, pos[2]];
        if level.raw_brightness(above, 0) < LIGHT_LIMIT || !one_in(level, GROW_ODDS) {
            return Flow::Cancel;
        }
        step(level, pos, self.trunk, self.leaf);
        Flow::Cancel
    }

    fn is_valid_bonemeal_target(
        &self,
        _: LevelSide,
        _: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(true)
    }

    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent) {
        event.success = true;
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        grow(level, pos, self.trunk, self.leaf);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let trunk = r.block_key("tconstruct:congealed_slime");
    let leaf = r.block_key("tconstruct:slime_leaves");
    let sapling = r.block_key("tconstruct:slime_sapling");
    r.block_part(sapling, Sapling { trunk, leaf });
}
